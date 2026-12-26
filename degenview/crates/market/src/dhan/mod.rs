//! Dhan: NSE and BSE equities, indices and derivatives and MCX commodities, live from the user's
//! own Data API login (Settings ▸ Market Data ▸ Dhan: client id + access token). Candles come
//! from the chart APIs (`klines`: intraday windows of at most 90 days, daily history from
//! inception), search from the public scrip master (`catalog`), watchlist prices from the market
//! quote endpoint (`quotes`, one batched request per segment), and option chains from the
//! option-chain endpoints (`options`, throttled to one request every three seconds).
//!
//! A market's id is `<exchangeSegment>:<securityId>` (`NSE_EQ:1333`); the instrument the chart
//! APIs want beside it (`EQUITY`, `OPTSTK`, …) is read from the scrip master for the segments
//! that carry more than one kind. Without a saved login the scrip master still searches, and
//! every answer that needs prices says [`ErrorKind::MissingKey`] instead of guessing.
//!
//! Buckets are cut on the Kolkata clock from the 09:15 open (`Grid::Zoned` with
//! [`INDIA_ZONE`][degenview_market_core::market::bucket::INDIA_ZONE]), so a folded timeframe's
//! High and Low are the true range of the trades inside it.

mod catalog;
mod klines;
mod options;
mod quotes;
#[cfg(test)]
mod tests;
mod wire;

use self::catalog::Instrument;
use super::catalog::Catalog;
use super::ports::clock::Clock;
use super::ports::context::MarketContext;
use super::ports::credentials::Credentials;
use super::ports::http::Http;
use super::venue::Venue;
use super::venue::candles::Candles;
use super::venue::info::{Caching, VenueInfo};
use super::venue::options::OptionChains;
use super::venue::quotes::QuoteSource;
use super::venue::search::{NamedAssets, SymbolSearch};
use crate::error::{ErrorKind, ProviderError};
use degenview_market_core::DataSource;
use degenview_market_core::Listing;
use degenview_market_core::market::dhan::DhanCredentials;
use degenview_market_core::market::grammar;
use std::sync::Arc;
use std::time::Duration;

pub(super) const BASE_URL: &str = "https://api.dhan.co/v2";
/// The public instrument list every Indian broker publishes from the same file.
pub(super) const SCRIP_MASTER_URL: &str = "https://images.dhan.co/api-data/api-scrip-master.csv";

pub struct Dhan {
    http: Arc<dyn Http>,
    clock: Arc<dyn Clock>,
    credentials: Arc<dyn Credentials>,
    catalog: Catalog<Instrument>,
}

/// One market as Dhan's chart APIs take it: the segment, the security id, and the instrument
/// kind beside them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Resolved {
    pub segment: String,
    pub security_id: String,
    pub instrument: String,
}

impl Dhan {
    pub fn new(context: &MarketContext) -> Self {
        Self {
            http: context.http.clone(),
            clock: context.clock.clone(),
            credentials: context.credentials.clone(),
            catalog: Catalog::new(Listing::spot(DataSource::Dhan), "catalog_dhan", context),
        }
    }

    /// The saved Dhan login (else the environment's), asked once per answer. Without one there
    /// is nothing honest to answer with: Dhan's data APIs are signed.
    pub(super) fn login(&self) -> Result<DhanCredentials, ProviderError> {
        self.credentials
            .dhan()
            .filter(|login| login.is_configured())
            .ok_or_else(|| ProviderError::new(DataSource::Dhan, ErrorKind::MissingKey))
    }

    /// The segment and security id of `id`, and the instrument kind its chart calls take. An
    /// equity or an index says its kind in its segment; a derivatives or currency row carries
    /// more than one kind, so it is read from the scrip master the search already keeps. An id
    /// in a trading symbol's spelling (`RELIANCE`, a contract's own name) resolves through the
    /// same master to its row.
    pub(super) fn resolve(&self, id: &str) -> Result<Resolved, ProviderError> {
        let unknown = || ProviderError::new(DataSource::Dhan, ErrorKind::UnknownSymbol);
        let (segment, security_id, known) = match grammar::dhan::parse(id) {
            Some((segment, security_id)) => (segment.to_ascii_uppercase(), security_id.to_owned(), None),
            None => {
                let row = self.by_ticker(id)?.ok_or_else(unknown)?;
                let (segment, security_id) =
                    grammar::dhan::parse(&row.id).ok_or_else(unknown)?;
                (
                    segment.to_ascii_uppercase(),
                    security_id.to_owned(),
                    Some(row.instrument),
                )
            }
        };
        let instrument = match known {
            Some(instrument) => instrument,
            None => match segment.as_str() {
                "NSE_EQ" | "BSE_EQ" => "EQUITY".to_owned(),
                "IDX_I" | "BSE_IDX" => "INDEX".to_owned(),
                _ => {
                    let listed = self.catalog.get(|| self.download_instruments())?;
                    listed
                        .iter()
                        .find(|row| row.id == format!("{segment}:{security_id}"))
                        .map(|row| row.instrument.clone())
                        .ok_or_else(unknown)?
                }
            },
        };
        Ok(Resolved {
            segment,
            security_id,
            instrument,
        })
    }

    /// Settings ▸ Market Data ▸ Dhan ▸ Test Connection, with the login typed on the page: the
    /// option-chain expiry list of NIFTY, the cheapest signed question Dhan answers.
    pub fn test_connection(&self, login: &DhanCredentials) -> Result<(), ProviderError> {
        let login = login.trimmed();
        if !login.is_configured() {
            return Err(ProviderError::new(DataSource::Dhan, ErrorKind::MissingKey));
        }
        let body = serde_json::json!({
            "under_security_id": "13",
            "under_exchange_segment": "IDX_I",
        })
        .to_string();
        let text = wire::post(
            self.http.as_ref(),
            &login,
            &format!("{BASE_URL}/optionchain/expirylist"),
            &body,
            None,
        )?;
        wire::parse_expiries(&text)?;
        Ok(())
    }
}

static INFO: VenueInfo = VenueInfo {
    id: DataSource::Dhan,
    caching: Caching::Always(Duration::ZERO),
    pace: None,
};

impl Venue for Dhan {
    fn info(&self) -> &'static VenueInfo {
        &INFO
    }

    fn candles(&self) -> Candles<'_> {
        Candles::Ranged(self)
    }

    fn search(&self) -> &dyn SymbolSearch {
        self
    }

    fn asset_names(&self) -> Option<&dyn NamedAssets> {
        Some(self)
    }

    fn quotes(&self) -> Option<&dyn QuoteSource> {
        Some(self)
    }

    fn option_chains(&self) -> Option<&dyn OptionChains> {
        Some(self)
    }
}
