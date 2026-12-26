//! Delta's BTC option chains: the product master first (so the panel can offer every expiry
//! date there is), then one tickers answer for the chosen date, joined back to its products by
//! product id — the symbol only where the ticker carries no id. A product whose ticker never
//! came back still stands in its strike row, unpriced, as an empty cell stands in every chain.

use super::wire::{Product, Ticker, get, parse_tickers};
use super::{BASE_URL, Delta};
use crate::error::{ErrorKind, ProviderError};
use crate::ports::http::Http;
use crate::venue::options::{OptionChain, OptionChains, OptionQuote};
use degenview_market_core::DataSource;
use degenview_market_core::market::delta::{UNDERLYING, expiry_param};
use std::collections::HashMap;

/// The underlying `underlying` names, as Delta writes it.
fn underlying_of(underlying: &str) -> Option<String> {
    let text = underlying.trim().to_ascii_uppercase();
    let text = text.rsplit(':').next().unwrap_or(&text);
    match text {
        "BTC" | "BTCUSD" | "BTCUSDT" => Some(UNDERLYING.to_owned()),
        _ => None,
    }
}

impl OptionChains for Delta {
    fn fetch_option_chain(
        &self,
        underlying: &str,
        expiry: Option<i64>,
    ) -> Result<OptionChain, ProviderError> {
        let underlying = underlying_of(underlying)
            .ok_or_else(|| ProviderError::new(DataSource::Delta, ErrorKind::UnknownSymbol))?;
        let products = self.products()?;
        let expiries = self.expiries(&products);
        let chosen = match expiry {
            Some(days) => expiries.iter().copied().find(|day| *day == days),
            None => expiries.first().copied(),
        };
        let Some(expiry_day) = chosen else {
            return Ok(OptionChain {
                underlying: underlying.to_owned(),
                expiries,
                ..OptionChain::default()
            });
        };
        let tickers = self.tickers(expiry_day)?;
        Ok(parse_chain(
            &underlying,
            &products,
            &tickers,
            &expiries,
            expiry_day,
        ))
    }
}

impl Delta {
    /// One expiry's tickers: every live BTC option ticker of that date.
    fn tickers(&self, expiry_day: i64) -> Result<Vec<Ticker>, ProviderError> {
        let url = format!(
            "{BASE_URL}/v2/tickers?contract_types=call_options,put_options&underlying_asset_symbols=BTC&expiry_date={}",
            expiry_param(expiry_day)
        );
        let text = get(self.http.as_ref(), &url)?;
        parse_tickers(&text)
    }
}

/// One contract of a chain, as [`OptionQuote`] keeps it.
fn quote(product: &Product, ticker: Option<&Ticker>, spot: Option<f64>) -> OptionQuote {
    OptionQuote {
        symbol: product.symbol.clone(),
        strike: product.strike,
        last: ticker
            .and_then(|t| t.close)
            .filter(|v| *v >= 0.0),
        bid: ticker
            .and_then(|t| t.bid)
            .filter(|v| *v > 0.0),
        ask: ticker
            .and_then(|t| t.ask)
            .filter(|v| *v > 0.0),
        volume: ticker
            .and_then(|t| t.volume)
            .map(|v| v.max(0.0) as u64),
        open_interest: ticker
            .and_then(|t| t.open_interest)
            .map(|v| v.max(0.0) as u64),
        // Delta writes mark_iv as a fraction (0.52); a figure past 5 can only be a percent.
        implied_volatility: ticker.and_then(|t| t.mark_iv).and_then(|iv| {
            let iv = if iv > 5.0 { iv / 100.0 } else { iv };
            (iv > 0.0).then_some(iv)
        }),
        in_the_money: spot.is_some_and(|spot| {
            if product.is_call {
                product.strike < spot
            } else {
                product.strike > spot
            }
        }),
    }
}

/// The chain: the chosen date's products priced by their tickers, lowest strike first on each
/// side. The spot is the first one Delta states beside any ticker of the date.
fn parse_chain(
    underlying: &str,
    products: &[Product],
    tickers: &[Ticker],
    expiries: &[i64],
    expiry_day: i64,
) -> OptionChain {
    let spot = tickers
        .iter()
        .filter_map(|t| t.spot)
        .find(|spot| *spot > 0.0);
    let by_id: HashMap<&str, &Ticker> = tickers
        .iter()
        .filter_map(|t| t.product_id.as_deref().map(|id| (id, t)))
        .collect();
    let by_symbol: HashMap<&str, &Ticker> = tickers
        .iter()
        .filter_map(|t| t.symbol.as_deref().map(|symbol| (symbol, t)))
        .collect();
    let mut calls = Vec::new();
    let mut puts = Vec::new();
    for product in products.iter().filter(|p| p.expiry_day == expiry_day) {
        let ticker = by_id
            .get(product.id.as_str())
            .or_else(|| by_symbol.get(product.symbol.as_str()));
        // An id is authoritative: a ticker whose id names another product never prices this one.
        let ticker = match (ticker, ticker.and_then(|t| t.product_id.as_deref())) {
            (Some(t), Some(id)) if id != product.id => None,
            (t, _) => t.copied(),
        };
        let quote = quote(product, ticker, spot);
        if product.is_call {
            calls.push(quote);
        } else {
            puts.push(quote);
        }
    }
    let by_strike = |a: &OptionQuote, b: &OptionQuote| {
        a.strike
            .partial_cmp(&b.strike)
            .unwrap_or(std::cmp::Ordering::Equal)
    };
    calls.sort_by(by_strike);
    puts.sort_by(by_strike);
    OptionChain {
        underlying: underlying.to_owned(),
        underlying_price: spot,
        expiries: expiries.to_vec(),
        expiry: Some(expiry_day),
        calls,
        puts,
    }
}
