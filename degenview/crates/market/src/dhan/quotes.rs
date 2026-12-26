//! Dhan's prices for a watchlist: the market-quote endpoint answers a thousand security ids a
//! request, grouped by segment, with the last price, the previous close and the day's volume
//! beside each. A market the answer does not carry is rejected by name; a request that could
//! not be made at all fails the round with its reason.

use super::wire::{parse_quotes, post};
use super::{BASE_URL, Dhan};
use crate::error::ProviderError;
use crate::ports::http::Http;
use crate::venue::quotes::{Fetched, Outcome, QuoteRequest, QuoteSource};
use degenview_market_core::DataSource;
use degenview_market_core::exchange::Market;
use degenview_market_core::market::grammar;
use degenview_market_core::market::quote::SourceQuote;
use degenview_market_core::market::dhan::DhanCredentials;
use std::collections::{BTreeMap, HashMap};

/// The most security ids one market-quote request carries.
const BATCH: usize = 1_000;

impl QuoteSource for Dhan {
    fn batch_size(&self, _: Market) -> usize {
        BATCH
    }

    fn fetch_quotes(&self, _: Market, requests: &[QuoteRequest]) -> Result<Fetched, ProviderError> {
        let login = self.login()?;
        let mut outcome = Outcome::default();
        // Grouped by segment, the body the endpoint takes: `{segment: [securityId, …]}`.
        let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut rejected: Vec<String> = Vec::new();
        for request in requests {
            match grammar::dhan::parse(request.symbol.as_str()) {
                Some((segment, security_id)) => {
                    groups
                        .entry(segment.to_ascii_uppercase())
                        .or_default()
                        .push(security_id.to_owned());
                }
                None => rejected.push(request.symbol.as_str().to_owned()),
            }
        }
        for id in rejected {
            outcome.rejected.insert(id);
        }
        let answered = match self.read_quotes(&login, &groups) {
            Ok(answered) => answered,
            Err(error) => {
                return Ok(Fetched::from(Outcome::failing(
                    requests.iter().map(|r| r.symbol.as_str().to_owned()).collect(),
                    error,
                )));
            }
        };
        for request in requests {
            let id = grammar::of(DataSource::Dhan).id(request.symbol.as_str());
            match answered.get(&id) {
                Some(row) => {
                    outcome.quotes.insert(
                        id,
                        SourceQuote {
                            price: row.price,
                            previous_day_price: row.previous_close,
                            volume_24h: row.volume,
                            ..SourceQuote::default()
                        },
                    );
                }
                None => {
                    outcome.rejected.insert(id);
                }
            }
        }
        Ok(Fetched::from(outcome))
    }
}

impl Dhan {
    /// One market-quote request for every group, as `{segment: [securityId, …]}` keyed back by
    /// the ids the app keeps.
    fn read_quotes(
        &self,
        login: &DhanCredentials,
        groups: &BTreeMap<String, Vec<String>>,
    ) -> Result<HashMap<String, super::wire::QuoteRow>, ProviderError> {
        if groups.is_empty() {
            return Ok(HashMap::new());
        }
        let body = serde_json::to_string(groups)
            .map_err(|e| ProviderError::malformed(DataSource::Dhan, e))?;
        let text = post(
            self.http.as_ref(),
            login,
            &format!("{BASE_URL}/marketfeed/quote"),
            &body,
            None,
        )?;
        parse_quotes(&text)
    }
}

/// (Kept for the batch-size test's vocabulary: a rejected market here is `ErrorKind` away from
/// failing the round only when the request itself could not be made.)
#[allow(dead_code)]
const _REJECTED_NOTE: ErrorKind = ErrorKind::UnknownSymbol;
