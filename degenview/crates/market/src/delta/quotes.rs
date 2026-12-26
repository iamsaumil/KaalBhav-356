//! Delta's prices for a watchlist: one tickers request with the symbols asked for beside it,
//! each answered with its last price and the day's volume. The previous close is worked out
//! from the ticker's own 24-hour change, the figure Delta states; a market the answer does not
//! carry is rejected by name, and a request that could not be made at all fails the round with
//! its reason.

use super::wire::{get, parse_tickers};
use super::{BASE_URL, Delta};
use crate::error::ProviderError;
use crate::ports::http::Http;
use crate::venue::quotes::{Fetched, Outcome, QuoteRequest, QuoteSource};
use degenview_market_core::DataSource;
use degenview_market_core::exchange::Market;
use degenview_market_core::market::delta::history_symbol;
use degenview_market_core::market::grammar;
use degenview_market_core::market::quote::SourceQuote;
use std::collections::HashMap;

/// The most symbols one tickers request carries.
const BATCH: usize = 100;

impl QuoteSource for Delta {
    fn batch_size(&self, _: Market) -> usize {
        BATCH
    }

    fn fetch_quotes(&self, _: Market, requests: &[QuoteRequest]) -> Result<Fetched, ProviderError> {
        let mut outcome = Outcome::default();
        let mut asked: Vec<String> = Vec::new();
        for request in requests {
            match history_symbol(request.symbol.as_str()) {
                Some(symbol) => {
                    if !asked.contains(&symbol) {
                        asked.push(symbol);
                    }
                }
                None => {
                    outcome.rejected.insert(request.symbol.as_str().to_owned());
                }
            }
        }
        if asked.is_empty() {
            return Ok(Fetched::from(outcome));
        }
        let tickers = match self.read_tickers(&asked) {
            Ok(tickers) => tickers,
            Err(error) => {
                return Ok(Fetched::from(Outcome::failing(
                    requests.iter().map(|r| r.symbol.as_str().to_owned()).collect(),
                    error,
                )));
            }
        };
        for request in requests {
            let id = grammar::of(DataSource::Delta).id(request.symbol.as_str());
            let Some(symbol) = history_symbol(&id) else {
                continue;
            };
            match tickers.get(&symbol).filter(|t| t.close.is_some_and(|c| c > 0.0)) {
                Some(ticker) => {
                    outcome.quotes.insert(
                        id,
                        SourceQuote {
                            price: ticker.close.unwrap_or_default(),
                            previous_day_price: ticker
                                .change_pct
                                .and_then(|pct| {
                                    let price = ticker.close.unwrap_or_default();
                                    let base = price / (1.0 + pct / 100.0);
                                    (price > 0.0 && base > 0.0 && base.is_finite()).then_some(base)
                                }),
                            volume_24h: ticker.volume,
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

impl Delta {
    /// One tickers request for `symbols`, keyed back by the symbol each row names.
    fn read_tickers(
        &self,
        symbols: &[String],
    ) -> Result<HashMap<String, super::wire::Ticker>, ProviderError> {
        let url = format!("{BASE_URL}/v2/tickers?symbols={}", symbols.join(","));
        let text = get(self.http.as_ref(), &url)?;
        let rows = parse_tickers(&text)?;
        Ok(rows
            .into_iter()
            .filter_map(|ticker| ticker.symbol.clone().map(|symbol| (symbol, ticker)))
            .collect())
    }
}
