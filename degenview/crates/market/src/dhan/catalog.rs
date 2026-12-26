//! Dhan's list of markets: the public scrip master every Indian broker publishes from the same
//! file, and the search over it by trading symbol and company name. The master writes an
//! exchange, a segment letter and an instrument name; the id kept here is what Dhan's APIs take
//! (`<exchangeSegment>:<securityId>`), worked out by
//! [`api_segment`][degenview_market_core::market::dhan::api_segment]. Rows of exchanges or
//! segments the data APIs do not serve here are dropped as the list is read. The headline
//! indices are carried here as well, so they are found before the list has downloaded.

use super::{Dhan, SCRIP_MASTER_URL};
use crate::catalog::search::HITS;
use crate::error::ProviderError;
use crate::ports::http::Request;
use crate::venue::search::{
    Cut, Found, NAME_SEPARATOR, NamedAssets, SearchResult, StockListing, SymbolSearch,
};
use degenview_market_core::DataSource;
use degenview_market_core::market::dhan::api_segment;
use degenview_market_core::market::grammar;
use degenview_market_core::market::search_text::normalize;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// One listed market: all the search and the instrument resolution need of it.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct Instrument {
    /// The id the venue's APIs take (`NSE_EQ:1333`).
    pub id: String,
    /// The trading symbol, as its exchange writes it (`RELIANCE`).
    pub ticker: String,
    /// The company, for a share; empty elsewhere.
    pub name: String,
    /// The `instrument` kind the chart APIs take beside the id (`OPTSTK`).
    pub instrument: String,
}

impl Instrument {
    fn new(id: String, ticker: String, name: String, instrument: String) -> Self {
        Self {
            id,
            ticker,
            name,
            instrument,
        }
    }

    fn hit(&self) -> SearchResult {
        let symbol = if self.name.is_empty() || self.name == self.ticker {
            self.ticker.clone()
        } else {
            format!("{}{NAME_SEPARATOR}{}", self.ticker, self.name)
        };
        SearchResult::new(DataSource::Dhan, symbol, &self.id)
    }

    /// Whether `needle` (as [`needle`] writes a query) is inside the ticker or the name, both
    /// normalized as the query is, so a query in any case finds the row.
    fn matches(&self, needle: &str) -> bool {
        normalize(&self.ticker).contains(needle) || normalize(&self.name).contains(needle)
    }
}

/// A query as [`Instrument::matches`] compares it: normalized, in the venue's spelling.
fn needle(query: &str) -> String {
    grammar::of(DataSource::Dhan).listed_as(&normalize(query))
}

/// The headline indices, with the security ids Dhan gives them: found without the list.
fn indices() -> Vec<Instrument> {
    [
        ("IDX_I:13", "NIFTY", "Nifty 50"),
        ("IDX_I:25", "BANKNIFTY", "Nifty Bank"),
    ]
    .into_iter()
    .map(|(id, ticker, name)| {
        Instrument::new(id.to_owned(), ticker.to_owned(), name.to_owned(), "INDEX".to_owned())
    })
    .collect()
}

/// [`indices`] without what `listed` already carries, so a market is found once (the list's own
/// row, when it has one, names the same market).
fn missing_from(listed: &[Instrument]) -> Vec<Instrument> {
    let seen: HashSet<String> = listed.iter().map(|i| i.ticker.to_uppercase()).collect();
    indices()
        .into_iter()
        .filter(|instrument| !seen.contains(&instrument.ticker.to_uppercase()))
        .collect()
}

impl SymbolSearch for Dhan {
    fn search_tickers(&self, query: &str) -> Result<Found, ProviderError> {
        let needle = needle(query);
        if needle.is_empty() {
            return Ok(Found::none());
        }
        let listed = self.catalog.get(|| self.download_instruments())?;
        let unlisted = missing_from(&listed);
        let hits = listed
            .iter()
            .chain(&unlisted)
            .filter(|instrument| instrument.matches(&needle))
            .map(Instrument::hit)
            .collect();
        Ok(Found::ranked(hits, needle, Cut::First(HITS)))
    }

    fn known_tickers(&self, query: &str) -> Found {
        let needle = needle(query);
        if needle.is_empty() {
            return Found::none();
        }
        let hits = indices()
            .iter()
            .filter(|instrument| instrument.matches(&needle))
            .map(Instrument::hit)
            .collect();
        Found::ranked(hits, needle, Cut::First(HITS))
    }
}

impl NamedAssets for Dhan {
    fn fetch_asset_names(&self) -> Vec<(String, String)> {
        self.catalog
            .get(|| self.download_instruments())
            .map(|listed| {
                listed
                    .iter()
                    .filter(|instrument| !instrument.name.is_empty())
                    .map(|instrument| (instrument.ticker.to_uppercase(), instrument.name.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }
}

impl Dhan {
    /// The scrip master as the search and the instrument resolution read it. The file is large
    /// (every listed contract on every served exchange); the catalog keeps the filtered rows.
    pub(super) fn download_instruments(&self) -> Result<Vec<Instrument>, ProviderError> {
        let request = Request::get(SCRIP_MASTER_URL).max_body_bytes(512 * 1024 * 1024);
        let body = self.http.fetch(DataSource::Dhan, &request)?;
        parse_scrip_master(&body)
    }

    /// The row that carries `ticker` as its trading symbol: an index's own name first (found
    /// without the list), then the scrip master's exact row. A chain's contracts and a picker
    /// hit typed by name arrive in this spelling, where an id arrives as `SEG:securityId`.
    pub(super) fn by_ticker(&self, ticker: &str) -> Result<Option<Instrument>, ProviderError> {
        let ticker = ticker.trim();
        if let Some(index) = indices()
            .into_iter()
            .find(|index| index.ticker.eq_ignore_ascii_case(ticker))
        {
            return Ok(Some(index));
        }
        let listed = self.catalog.get(|| self.download_instruments())?;
        Ok(listed
            .iter()
            .find(|row| row.ticker.eq_ignore_ascii_case(ticker))
            .cloned())
    }

    /// The trading symbol of one contract by its security id, for an option chain's rows: the
    /// chain answer carries ids, the chart wants the contract's own name when it can be had.
    pub(super) fn trading_symbol(&self, segment: &str, security_id: &str) -> Option<String> {
        let id = format!("{}:{}", segment.to_ascii_uppercase(), security_id.trim());
        let listed = self.catalog.get(|| self.download_instruments()).ok()?;
        listed
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.ticker.clone())
    }
}

/// The columns of the scrip master the list is read by.
struct Columns {
    exchange: usize,
    segment: usize,
    security_id: usize,
    instrument: usize,
    trading_symbol: usize,
    company: usize,
}

impl Columns {
    fn find(header: &[String], name: &str) -> Option<usize> {
        header.iter().position(|column| column.eq_ignore_ascii_case(name))
    }

    fn read(header: &[String]) -> Option<Self> {
        Some(Self {
            exchange: Self::find(header, "SEM_EXM_EXCH_ID")?,
            segment: Self::find(header, "SEM_SEGMENT")?,
            security_id: Self::find(header, "SEM_SMST_SECURITY_ID")?,
            instrument: Self::find(header, "SEM_INSTRUMENT_NAME")?,
            trading_symbol: Self::find(header, "SEM_TRADING_SYMBOL")?,
            company: Self::find(header, "SM_SYMBOL_NAME")?,
        })
    }
}

/// The scrip master (`SEM_EXM_EXCH_ID`, …): one row per listed instrument. A row is kept when
/// its exchange and segment are ones the data APIs serve and it carries a trading symbol; the
/// first row of a market wins, so a market is listed once.
pub(super) fn parse_scrip_master(body: &str) -> Result<Vec<Instrument>, ProviderError> {
    let mut lines = body.lines();
    let header: Vec<String> = lines
        .next()
        .map(|line| csv_row(line))
        .ok_or_else(|| ProviderError::malformed(DataSource::Dhan, "expected a scrip master"))?;
    let columns = Columns::read(&header)
        .ok_or_else(|| ProviderError::malformed(DataSource::Dhan, "expected scrip master columns"))?;
    let field = |row: &[String], index: usize| -> &str {
        row.get(index).map(|value| value.trim()).unwrap_or("")
    };
    let mut seen = HashSet::new();
    let mut instruments = Vec::new();
    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let row = csv_row(line);
        let (Some(segment), security_id, ticker) = (
            api_segment(
                field(&row, columns.exchange),
                field(&row, columns.segment),
                field(&row, columns.instrument),
            ),
            field(&row, columns.security_id),
            field(&row, columns.trading_symbol),
        ) else {
            continue;
        };
        if security_id.is_empty() || ticker.is_empty() {
            continue;
        }
        let id = format!("{segment}:{security_id}");
        if !seen.insert(id.clone()) {
            continue;
        }
        instruments.push(Instrument::new(
            id,
            ticker.to_owned(),
            field(&row, columns.company).to_owned(),
            field(&row, columns.instrument).to_ascii_uppercase(),
        ));
    }
    Ok(instruments)
}

/// One CSV row: fields split on commas, a quoted field holding its commas and its doubled
/// quotes as the format writes them.
fn csv_row(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match (quoted, c) {
            (true, '"') if chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            (_, '"') => quoted = !quoted,
            (_, ',') if !quoted => {
                fields.push(std::mem::take(&mut field));
            }
            (_, other) => field.push(other),
        }
    }
    fields.push(field);
    fields
}

/// The headers a scrip-master download is asked with: the login headers ride along harmlessly
/// and spare a second shape of request. (Kept beside the download so a future signed variant
/// has one place to change.)
#[allow(dead_code)]
fn _headers_unused() {
    let _ = headers;
}
