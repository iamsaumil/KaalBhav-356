//! Delta India's wire shapes: the public GET and its `{success, result, error}` envelope, the
//! product master (cursor-paged, a thousand rows a page), the tickers that price the products,
//! and the chart history's parallel arrays. Timestamps are epoch seconds. Nothing here is
//! signed: the market-data endpoints are public, and no login is held or sent.

use super::BASE_URL;
use crate::error::{ErrorKind, ProviderError};
use crate::ports::http::{Error as HttpError, Http, Pace, Request};
use crate::venue::ticker::json;
use degenview_market_core::DataSource;
use degenview_market_core::Kline;
use degenview_market_core::Timeframe;
use degenview_market_core::calendar::parse_iso8601;
use degenview_market_core::market::delta::parse_contract;
use serde_json::Value;

/// The milliseconds in a day.
const DAY_MS: i64 = 86_400_000;

/// A paced GET of `url`, answered whatever its status. Delta refuses in an envelope of its own
/// (`success` false beside an `error`), which can ride any status, so a refusal's words are
/// kept; a 429 is the host pacing us, and a 404 that the market is unknown here.
pub(super) fn get(http: &dyn Http, url: &str) -> Result<String, ProviderError> {
    let request = Request::get(url).paced(Pace::Delta);
    let answer = http
        .get_raw(&request)
        .map_err(|error| ProviderError::http_with(DataSource::Delta, &[], error))?;
    match answer.status {
        200 => {
            if let Some(error) = envelope_error(&answer.body) {
                return Err(error);
            }
            Ok(answer.body)
        }
        404 => Err(ProviderError::new(
            DataSource::Delta,
            ErrorKind::UnknownSymbol,
        )),
        429 => Err(ProviderError::http_with(
            DataSource::Delta,
            &[],
            HttpError::Status(429),
        )),
        status => Err(envelope_error(&answer.body)
            .unwrap_or_else(|| {
                ProviderError::http_with(DataSource::Delta, &[], HttpError::Status(status))
            })),
    }
}

/// The refusal inside an envelope, if Delta put one there: `success` false with the host's own
/// words beside it.
fn envelope_error(body: &str) -> Option<ProviderError> {
    let value: Value = serde_json::from_str(body).ok()?;
    if value.get("success").and_then(Value::as_bool) != Some(false) {
        return None;
    }
    let message = value
        .get("error")
        .and_then(|error| match error {
            Value::Object(_) => error
                .get("message")
                .and_then(Value::as_str)
                .or_else(|| error.get("code").and_then(Value::as_str)),
            Value::String(text) => Some(text.as_str()),
            _ => None,
        })
        .map(str::trim)
        .filter(|message| !message.is_empty())
        .map(ToOwned::to_owned);
    Some(ProviderError::new(
        DataSource::Delta,
        ErrorKind::Refused(message),
    ))
}

/// A number Delta wrote as a number or as text, finite or absent.
pub(super) fn number(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(Value::as_f64)
        .or_else(|| value.and_then(Value::as_str).and_then(|s| s.parse().ok()))
        .filter(|n| n.is_finite())
}

/// An id Delta wrote as a number or as text, in the spelling both pages of an answer share.
fn id_text(value: Option<&Value>) -> Option<String> {
    match value {
        Some(Value::Number(n)) => match n.as_i64().or_else(|| n.as_u64().map(|u| u as i64)) {
            Some(i) => Some(i.to_string()),
            None => Some(n.to_string()),
        },
        Some(Value::String(s)) => {
            let s = s.trim();
            (!s.is_empty()).then(|| s.to_owned())
        }
        _ => None,
    }
}

/// One live BTC option product of the master, as the chain and the search read it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Product {
    pub id: String,
    pub symbol: String,
    pub is_call: bool,
    pub strike: f64,
    pub expiry_day: i64,
}

impl Product {
    fn of(row: &Value) -> Option<Self> {
        let symbol = row.get("symbol")?.as_str()?.trim().to_owned();
        let contract = parse_contract(&symbol)?;
        let is_call = match row.get("contract_type").and_then(Value::as_str) {
            Some(kind) if kind.eq_ignore_ascii_case("call_options") => true,
            Some(kind) if kind.eq_ignore_ascii_case("put_options") => false,
            // The symbol's own C/P says the same when the row leaves the kind out.
            _ => contract.is_call,
        };
        if let Some(state) = row.get("state").and_then(Value::as_str)
            && !state.eq_ignore_ascii_case("live")
        {
            return None;
        }
        let strike = number(row.get("strike_price"))
            .filter(|strike| *strike > 0.0)
            .unwrap_or(contract.strike);
        let expiry_day = row
            .get("settlement_time")
            .and_then(Value::as_str)
            .and_then(settlement_day)
            .unwrap_or(contract.expiry_day);
        Some(Self {
            id: id_text(row.get("id"))?,
            symbol,
            is_call,
            strike,
            expiry_day,
        })
    }
}

/// The day a product's `settlement_time` falls on, as days since 1970-01-01.
fn settlement_day(text: &str) -> Option<i64> {
    parse_iso8601(text.trim()).map(|ms| ms.div_euclid(DAY_MS))
}

/// One page of the product master: its live BTC option products and the cursor of the next
/// page, when Delta offers one.
pub(super) fn parse_products(body: &str) -> Result<(Vec<Product>, Option<String>), ProviderError> {
    let value = json(DataSource::Delta, body)?;
    let rows = value
        .get("result")
        .and_then(Value::as_array)
        .ok_or_else(|| ProviderError::malformed(DataSource::Delta, "expected products"))?;
    let products = rows.iter().filter_map(Product::of).collect();
    let next = value
        .get("meta")
        .and_then(|meta| meta.get("after"))
        .and_then(|after| match after {
            Value::String(s) => Some(s.trim().to_owned()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        })
        .filter(|cursor| !cursor.is_empty());
    Ok((products, next))
}

/// One contract's ticker beside its product: the premium, the book, the day's volume and open
/// interest, its implied volatility and the underlying's spot when Delta states it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Ticker {
    pub product_id: Option<String>,
    pub symbol: Option<String>,
    pub close: Option<f64>,
    pub spot: Option<f64>,
    pub bid: Option<f64>,
    pub ask: Option<f64>,
    pub mark_iv: Option<f64>,
    pub volume: Option<f64>,
    pub open_interest: Option<f64>,
    pub change_pct: Option<f64>,
}

/// The tickers answer: `result` as ticker rows.
pub(super) fn parse_tickers(body: &str) -> Result<Vec<Ticker>, ProviderError> {
    let value = json(DataSource::Delta, body)?;
    let rows = value
        .get("result")
        .and_then(Value::as_array)
        .ok_or_else(|| ProviderError::malformed(DataSource::Delta, "expected tickers"))?;
    Ok(rows.iter().map(ticker_of).collect())
}

fn ticker_of(row: &Value) -> Ticker {
    let quotes = row.get("quotes");
    let greeks = row.get("greeks");
    Ticker {
        product_id: id_text(row.get("product_id")),
        symbol: row
            .get("symbol")
            .and_then(Value::as_str)
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty()),
        close: number(row.get("close")),
        spot: number(row.get("spot_price")).or_else(|| greeks.and_then(|g| number(g.get("spot")))),
        bid: quotes.and_then(|q| number(q.get("best_bid"))),
        ask: quotes.and_then(|q| number(q.get("best_ask"))),
        mark_iv: quotes.and_then(|q| number(q.get("mark_iv"))),
        volume: number(row.get("volume")),
        open_interest: number(row.get("oi_contracts")).or_else(|| number(row.get("oi"))),
        change_pct: number(row.get("ltp_change_24h")),
    }
}


/// The chart-history answer: parallel arrays (`t`, `o`, `h`, `l`, `c`, `v` in epoch seconds)
/// under `result`, marked `s: "ok"` when Delta answered well. A missing field falls back to
/// the close, as the venue's own chart draws it.
pub(super) fn parse_candles(body: &str, base: Timeframe) -> Result<Vec<Kline>, ProviderError> {
    let value = json(DataSource::Delta, body)?;
    let result = value
        .get("result")
        .ok_or_else(|| ProviderError::malformed(DataSource::Delta, "expected chart history"))?;
    let empty: Vec<Value> = Vec::new();
    let column = |name: &str| -> &[Value] {
        result
            .get(name)
            .and_then(Value::as_array)
            .unwrap_or(&empty)
    };
    let (times, opens, highs, lows, closes, volumes) = (
        column("t"),
        column("o"),
        column("h"),
        column("l"),
        column("c"),
        column("v"),
    );
    let at = |values: &[Value], i: usize| number(values.get(i));
    let mut candles = Vec::with_capacity(times.len());
    for i in 0..times.len() {
        let (Some(t), Some(close)) = (at(times, i), at(closes, i)) else {
            continue;
        };
        // A stamp outside the calendar is a bogus row, not a panic: skip it.
        if !(0.0..=253_402_300_799.0).contains(&t) {
            continue;
        }
        let Some(open_time) = (t as i64).checked_mul(1_000) else {
            continue;
        };
        candles.push(Kline {
            open_time,
            close_time: open_time + base.nominal_ms() - 1,
            open: at(opens, i).unwrap_or(close),
            high: at(highs, i).unwrap_or(close),
            low: at(lows, i).unwrap_or(close),
            close,
            volume: at(volumes, i).unwrap_or(0.0),
        });
    }
    Ok(candles)
}

/// The address of one chain of product-master pages.
pub(super) fn products_url(after: Option<&str>) -> String {
    let mut url = format!(
        "{BASE_URL}/v2/products?contract_types=call_options,put_options&states=live&page_size=1000"
    );
    if let Some(after) = after {
        url.push_str(&format!("&after={after}"));
    }
    url
}
