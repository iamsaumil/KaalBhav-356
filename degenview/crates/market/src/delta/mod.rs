//! Delta India: BTC option contracts and their chains from Delta's public market-data
//! endpoints (`https://api.india.delta.exchange`) — the product master (`/v2/products`, cursor
//! pages of a thousand), the tickers that price those products (`/v2/tickers`, one expiry at a
//! time), and premium candles from the chart history (`/v2/chart/history`). No login is asked
//! for or held: the endpoints answer anyone, paced just under a second apart
//! ([`Pace::Delta`][crate::ports::http::Pace::Delta]).
//!
//! A market's id is the contract's own symbol (`C-BTC-85000-251226`), or `BTC` for the
//! underlying the chains sit on, whose candles are the perpetual's. Buckets cut on the UTC day:
//! the contracts trade around the clock.

mod catalog;
mod klines;
mod options;
mod quotes;
#[cfg(test)]
mod tests;
mod wire;

use self::wire::{Product, get, parse_products};
use super::ports::clock::Clock;
use super::ports::context::MarketContext;
use super::ports::http::Http;
use super::venue::Venue;
use super::venue::candles::Candles;
use super::venue::info::{Caching, VenueInfo};
use super::venue::options::OptionChains;
use super::venue::quotes::QuoteSource;
use super::venue::search::SymbolSearch;
use crate::error::ProviderError;
use degenview_market_core::DataSource;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

pub(super) const BASE_URL: &str = "https://api.india.delta.exchange";

/// The most product-master pages one walk takes before it gives up.
const MAX_PRODUCT_PAGES: usize = 30;
const DAY_MS: i64 = 86_400_000;

pub struct Delta {
    http: Arc<dyn Http>,
    clock: Arc<dyn Clock>,
}

impl Delta {
    pub fn new(context: &MarketContext) -> Self {
        Self {
            http: context.http.clone(),
            clock: context.clock.clone(),
        }
    }

    /// Settings' answer to "does Delta answer us": the first page of the product master, the
    /// cheapest public question there is.
    pub fn test_connection(&self) -> Result<(), ProviderError> {
        let text = get(self.http.as_ref(), &wire::products_url(None))?;
        parse_products(&text)?;
        Ok(())
    }

    /// Every live BTC option product, walked page by page until the master runs out of pages
    /// (or the safety cap stops the walk).
    pub(super) fn products(&self) -> Result<Vec<Product>, ProviderError> {
        let mut products = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        let mut after: Option<String> = None;
        for _ in 0..MAX_PRODUCT_PAGES {
            let text = get(self.http.as_ref(), &wire::products_url(after.as_deref()))?;
            let (mut page, next) = parse_products(&text)?;
            products.append(&mut page);
            match next {
                Some(cursor) if cursor != after.clone().unwrap_or_default() && seen.insert(cursor.clone()) => {
                    after = Some(cursor);
                }
                _ => break,
            }
        }
        Ok(products)
    }

    /// Every expiry day the products carry, soonest first, past ones left out: a contract whose
    /// settlement has passed is no longer listed live.
    pub(super) fn expiries(&self, products: &[Product]) -> Vec<i64> {
        let today = self.clock.now_ms().div_euclid(DAY_MS);
        let mut days: Vec<i64> = products
            .iter()
            .map(|product| product.expiry_day)
            .filter(|day| *day >= today)
            .collect();
        days.sort_unstable();
        days.dedup();
        days
    }
}

static INFO: VenueInfo = VenueInfo {
    id: DataSource::Delta,
    caching: Caching::Always(Duration::ZERO),
    pace: None,
};

impl Venue for Delta {
    fn info(&self) -> &'static VenueInfo {
        &INFO
    }

    fn candles(&self) -> Candles<'_> {
        Candles::Ranged(self)
    }

    fn search(&self) -> &dyn SymbolSearch {
        self
    }

    fn quotes(&self) -> Option<&dyn QuoteSource> {
        Some(self)
    }

    fn option_chains(&self) -> Option<&dyn OptionChains> {
        Some(self)
    }
}
