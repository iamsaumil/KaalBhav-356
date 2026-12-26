//! Delta's list of markets for the picker: the BTC underlying the chains sit on, and any one
//! contract asked for by its own symbol. The full product master is a thousand rows a page —
//! far too much to walk for a keystroke — so a contract is found by being named, exactly as
//! the chain names it, and the underlying is the standing hit. Both are known without asking
//! anyone, which is also what the picker lists when the search itself fails.

use super::Delta;
use crate::error::ProviderError;
use crate::venue::search::{Found, NAME_SEPARATOR, SearchResult, SymbolSearch};
use degenview_market_core::DataSource;
use degenview_market_core::market::delta::{UNDERLYING, parse_contract};
use degenview_market_core::market::search_text::normalize;

/// The hits a query knows without asking the network.
fn hits(query: &str) -> Vec<SearchResult> {
    let mut hits = Vec::new();
    if parse_contract(query).is_some() {
        let symbol = query.trim().to_ascii_uppercase();
        hits.push(SearchResult::new(DataSource::Delta, symbol.clone(), symbol));
        return hits;
    }
    let needle = normalize(query);
    if !needle.is_empty()
        && (normalize(UNDERLYING).contains(&needle)
            || normalize("Bitcoin").contains(&needle)
            || needle == "BTCUSD")
    {
        hits.push(
            SearchResult::new(
                DataSource::Delta,
                format!("{UNDERLYING}{NAME_SEPARATOR}Bitcoin"),
                UNDERLYING,
            )
            .pair(UNDERLYING, "USD"),
        );
    }
    hits
}

impl SymbolSearch for Delta {
    fn search_tickers(&self, query: &str) -> Result<Found, ProviderError> {
        Ok(Found::answered(hits(query)))
    }

    fn known_tickers(&self, query: &str) -> Found {
        Found::answered(hits(query))
    }
}
