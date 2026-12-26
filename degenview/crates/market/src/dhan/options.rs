//! Dhan's option chains: the expiry list first (so the panel can offer every date), then one
//! chain per date. Dhan allows one unique chain request every three seconds, so both questions
//! ride the [`Pace::Dhan`][crate::ports::http::Pace::Dhan] schedule. The answer keys its
//! contracts by strike (`oc`), calls and puts beside each other, each with its premium, bid and
//! ask, the day's volume, its open interest and its implied volatility — written as a percent,
//! held here as the fraction the model keeps.

use super::wire::{date_to_days, days_date, parse_expiries, post};
use super::{BASE_URL, Dhan};
use crate::error::ProviderError;
use crate::ports::clock::Clock;
use crate::ports::http::Pace;
use crate::venue::options::{OptionChain, OptionChains, OptionQuote};
use crate::venue::ticker::json;
use degenview_market_core::DataSource;
use degenview_market_core::market::dhan::contract_segment;
use serde_json::Value;
use std::collections::HashMap;

impl OptionChains for Dhan {
    fn fetch_option_chain(
        &self,
        underlying: &str,
        expiry: Option<i64>,
    ) -> Result<OptionChain, ProviderError> {
        let login = self.login()?;
        let market = self.resolve(underlying)?;
        let expiries = self.expiries(&login, &market)?;
        let expiry_days: Vec<i64> = expiries.iter().filter_map(|d| date_to_days(d)).collect();
        let today = ist_today_days(self.clock.now_ms());
        let chosen = match expiry {
            Some(days) => expiries
                .iter()
                .find(|date| date_to_days(date) == Some(days))
                .cloned(),
            None => expiries
                .iter()
                .find(|date| date_to_days(date).is_some_and(|days| days >= today))
                .cloned()
                .or_else(|| expiries.first().cloned()),
        };
        let Some(expiry_date) = chosen else {
            return Ok(OptionChain {
                underlying: underlying.to_owned(),
                expiries: expiry_days,
                ..OptionChain::default()
            });
        };
        let text = self.chain(&login, &market, &expiry_date)?;
        parse_chain(&text, underlying, &expiry_days, &expiry_date, self, &market.segment)
    }
}

impl Dhan {
    /// Every expiry date listed for `market`, soonest first.
    fn expiries(
        &self,
        login: &degenview_market_core::market::dhan::DhanCredentials,
        market: &super::Resolved,
    ) -> Result<Vec<String>, ProviderError> {
        let body = serde_json::json!({
            "under_security_id": market.security_id,
            "under_exchange_segment": market.segment,
        })
        .to_string();
        let text = post(
            self.http.as_ref(),
            login,
            &format!("{BASE_URL}/optionchain/expirylist"),
            &body,
            Some(Pace::Dhan),
        )?;
        parse_expiries(&text)
    }

    /// One date's chain for `market`.
    fn chain(
        &self,
        login: &degenview_market_core::market::dhan::DhanCredentials,
        market: &super::Resolved,
        expiry_date: &str,
    ) -> Result<String, ProviderError> {
        let body = serde_json::json!({
            "under_security_id": market.security_id,
            "under_exchange_segment": market.segment,
            "expiry": expiry_date,
        })
        .to_string();
        post(
            self.http.as_ref(),
            login,
            &format!("{BASE_URL}/optionchain"),
            &body,
            Some(Pace::Dhan),
        )
    }
}

/// The Kolkata today of `now_ms` as days since 1970-01-01: the soonest expiry still ahead.
fn ist_today_days(now_ms: i64) -> i64 {
    (now_ms + 19_800_000).div_euclid(86_400_000)
}

/// A number Dhan wrote as a number or as text, finite or absent.
fn number(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(Value::as_f64)
        .or_else(|| value.and_then(Value::as_str).and_then(|s| s.parse().ok()))
        .filter(|n| n.is_finite())
}

/// One contract of a chain answer, as [`OptionQuote`] keeps it.
fn contract(
    row: &Value,
    strike: f64,
    is_call: bool,
    spot: Option<f64>,
    symbol: String,
) -> OptionQuote {
    OptionQuote {
        symbol,
        strike,
        last: number(row.get("last_price")).filter(|v| *v >= 0.0),
        bid: number(row.get("top_bid_price")).filter(|v| *v > 0.0),
        ask: number(row.get("top_ask_price")).filter(|v| *v > 0.0),
        volume: number(row.get("volume")).map(|v| v.max(0.0) as u64),
        open_interest: number(row.get("oi")).map(|v| v.max(0.0) as u64),
        // Dhan writes implied volatility as a percent; the model keeps the fraction.
        implied_volatility: number(row.get("implied_volatility")).map(|v| v / 100.0),
        in_the_money: spot.is_some_and(|spot| if is_call { strike < spot } else { strike > spot }),
    }
}

/// The chain answer: `data.last_price` is the underlying's last trade and `data.oc` the
/// contracts keyed by strike. A contract's symbol is its trading symbol from the scrip master
/// when the list has it, else the id its candles are asked by.
fn parse_chain(
    body: &str,
    underlying: &str,
    expiry_days: &[i64],
    expiry_date: &str,
    venue: &Dhan,
    underlying_segment: &str,
) -> Result<OptionChain, ProviderError> {
    let value = json(DataSource::Dhan, body)?;
    let data = value
        .get("data")
        .ok_or_else(|| ProviderError::malformed(DataSource::Dhan, "expected an option chain"))?;
    let spot = number(data.get("last_price")).filter(|v| *v > 0.0);
    let contracts = data
        .get("oc")
        .and_then(Value::as_object)
        .ok_or_else(|| ProviderError::malformed(DataSource::Dhan, "expected chain contracts"))?;
    let segment = contract_segment(underlying_segment);
    let mut rows: Vec<(f64, &Value)> = contracts
        .iter()
        .filter_map(|(strike, pair)| strike.trim().parse().ok().map(|strike| (strike, pair)))
        .collect();
    rows.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut calls = Vec::new();
    let mut puts = Vec::new();
    for (strike, pair) in rows {
        if let Some(ce) = pair.get("ce") {
            calls.push(contract(ce, strike, true, spot, symbol_of(venue, segment, ce)));
        }
        if let Some(pe) = pair.get("pe") {
            puts.push(contract(pe, strike, false, spot, symbol_of(venue, segment, pe)));
        }
    }
    Ok(OptionChain {
        underlying: underlying.to_owned(),
        underlying_price: spot,
        expiries: expiry_days.to_vec(),
        expiry: date_to_days(expiry_date),
        calls,
        puts,
    })
}

/// The key Dhan wrote one strike under (`25650.000000`): integral strikes as written, others in
/// the shortest round-trip spelling.
fn strike_key(strike: f64) -> String {
    if strike == strike.trunc() && strike.abs() < 1.0e15 {
        format!("{strike:.6}")
    } else {
        strike.to_string()
    }
}

/// A contract's chartable name: its trading symbol from the scrip master, else its own id.
fn symbol_of(venue: &Dhan, segment: &str, row: &Value) -> String {
    let security_id = row
        .get("security_id")
        .and_then(|v| match v {
            Value::Number(n) => Some(n.to_string()),
            Value::String(s) => Some(s.trim().to_owned()),
            _ => None,
        })
        .unwrap_or_default();
    venue
        .trading_symbol(segment, &security_id)
        .unwrap_or_else(|| format!("{segment}:{security_id}"))
}

/// The unused-import guard for the date spelling this module shares with `wire`.
#[allow(dead_code)]
fn _date_spelling(days: i64) -> String {
    days_date(days)
}

/// A chain's expiries by date, for callers that hold the strings Dhan wrote.
#[allow(dead_code)]
fn _by_date(dates: &[String]) -> HashMap<String, i64> {
    dates
        .iter()
        .filter_map(|date| date_to_days(date).map(|days| (date.clone(), days)))
        .collect()
}
