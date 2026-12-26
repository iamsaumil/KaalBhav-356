//! Dhan's wire shapes: the signed POST and its refusals, the chart answers' parallel arrays, the
//! market-quote answer, and the option-chain expiry list. Timestamps are epoch seconds; a day's
//! bar is stamped at its trading date, put back to the Kolkata midnight the chart cuts its days
//! on (a stamp already at that midnight stays).

use super::BASE_URL;
use crate::error::{ErrorKind, ProviderError};
use crate::ports::http::{Error as HttpError, Http, Pace, Request};
use crate::venue::ticker::json;
use degenview_market_core::DataSource;
use degenview_market_core::Kline;
use degenview_market_core::Timeframe;
use degenview_market_core::calendar::{civil_from_days, parse_iso8601};
use serde_json::Value;
use std::collections::HashMap;

/// The milliseconds in a day, and in the IST offset (UTC+05:30, no clock changes to model).
const DAY_MS: i64 = 86_400_000;
const IST_OFFSET_MS: i64 = 19_800_000;

/// The headers that sign a request: Dhan's login rides as `client-id` and `access-token`.
pub(super) fn headers(login: &degenview_market_core::market::dhan::DhanCredentials) -> Vec<(&str, &str)> {
    vec![
        ("client-id", login.client_id.as_str()),
        ("access-token", login.access_token.as_str()),
        ("Accept", "application/json"),
    ]
}

/// A POST of `body` to `url`, signed with `login`, answered whatever its status. Dhan refuses in
/// an envelope of its own (`errorType`/`errorMessage`) at every status, so a refusal's words are
/// kept; a 401 or 403 says the login is wrong or spent, a 429 that Dhan is pacing us, and a 404
/// that the market is unknown here.
pub(super) fn post(
    http: &dyn Http,
    login: &degenview_market_core::market::dhan::DhanCredentials,
    url: &str,
    body: &str,
    pace: Option<Pace>,
) -> Result<String, ProviderError> {
    let signed = headers(login);
    let mut request = Request::get(url).headers(&signed);
    if let Some(pace) = pace {
        request = request.paced(pace);
    }
    let answer = http
        .post_json(&request, body)
        .map_err(|error| ProviderError::http_with(DataSource::Dhan, &[], error))?;
    let refused =
        |status: u16, text: &str| -> ProviderError { refusal(status, text) };
    match answer.status {
        200 => {
            // A refusal can ride a 200: Dhan's envelope says so when it does.
            if let Some(error) = envelope_error(&answer.body) {
                return Err(error);
            }
            Ok(answer.body)
        }
        404 => Err(ProviderError::new(
            DataSource::Dhan,
            ErrorKind::UnknownSymbol,
        )),
        status => Err(refused(status, &answer.body)),
    }
}

/// What a non-200 (or an envelope riding a 200) means: the login refused is `Unauthorized`, the
/// host pacing us `RateLimited`, and anything else Dhan's own words when it gave any.
fn refusal(status: u16, body: &str) -> ProviderError {
    if matches!(status, 401 | 403) {
        return ProviderError::new(DataSource::Dhan, ErrorKind::Unauthorized);
    }
    if status == 429 {
        return ProviderError::http_with(
            DataSource::Dhan,
            &[],
            HttpError::Status(429),
        );
    }
    if let Some(message) = envelope_message(body) {
        return ProviderError::new(
            DataSource::Dhan,
            ErrorKind::Refused(Some(message)),
        );
    }
    ProviderError::http_with(DataSource::Dhan, &[], HttpError::Status(status))
}

/// The refusal inside a 200 answer, if Dhan put one there.
fn envelope_error(body: &str) -> Option<ProviderError> {
    let value: Value = serde_json::from_str(body).ok()?;
    let error_type = value.get("errorType")?.as_str()?;
    if error_type == "Rate_Limit" || value.get("errorCode").and_then(Value::as_str) == Some("DH-904") {
        return Some(ProviderError::http_with(
            DataSource::Dhan,
            &[],
            HttpError::Status(429),
        ));
    }
    Some(ProviderError::new(
        DataSource::Dhan,
        ErrorKind::Refused(envelope_message(body)),
    ))
}

/// The `errorMessage` of Dhan's refusal envelope, if the body is one.
fn envelope_message(body: &str) -> Option<String> {
    let value: Value = serde_json::from_str(body).ok()?;
    value
        .get("errorMessage")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|message| !message.is_empty())
        .map(ToOwned::to_owned)
}

/// A number Dhan wrote as a number or as text, finite or absent.
fn number(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(Value::as_f64)
        .or_else(|| value.and_then(Value::as_str).and_then(|s| s.parse().ok()))
        .filter(|n| n.is_finite())
}

/// The chart answer: parallel arrays (`open`, `high`, `low`, `close`, `volume`, `timestamp` in
/// epoch seconds; an `open_interest` array rides beside them on derivatives and is not kept —
/// the model has no candle open interest to hold it in). A missing field falls back to the
/// close, as the venue's own chart draws it. A day's stamp is put back to the IST midnight the
/// chart cuts its days on.
pub(super) fn parse_candles(body: &str, base: Timeframe) -> Result<Vec<Kline>, ProviderError> {
    let value = json(DataSource::Dhan, body)?;
    let empty: Vec<Value> = Vec::new();
    let column = |name: &str| -> &[Value] {
        value
            .get(name)
            .and_then(Value::as_array)
            .unwrap_or(&empty)
    };
    let (times, opens, highs, lows, closes, volumes) = (
        column("timestamp"),
        column("open"),
        column("high"),
        column("low"),
        column("close"),
        column("volume"),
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
        let Some(open_ms) = (t as i64).checked_mul(1_000) else {
            continue;
        };
        let open_time = if base == Timeframe::DAY_1 {
            ist_midnight_ms(open_ms)
        } else {
            open_ms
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

/// The IST midnight of the day `ms` falls in, from either spelling Dhan uses for a trading
/// date: a true IST-midnight epoch, or the date written as if the clock were UTC.
pub(super) fn ist_midnight_ms(ms: i64) -> i64 {
    (ms + IST_OFFSET_MS).div_euclid(DAY_MS) * DAY_MS - IST_OFFSET_MS
}

/// One market's line from the market-quote answer: its last price, the previous close, and the
/// day's volume, as far as Dhan stated them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct QuoteRow {
    pub price: f64,
    pub previous_close: Option<f64>,
    pub volume: Option<f64>,
}

/// The market-quote answer: `data` keyed by segment, then by security id.
pub(super) fn parse_quotes(body: &str) -> Result<HashMap<String, QuoteRow>, ProviderError> {
    let value = json(DataSource::Dhan, body)?;
    let data = value
        .get("data")
        .and_then(Value::as_object)
        .ok_or_else(|| ProviderError::malformed(DataSource::Dhan, "expected quote rows"))?;
    let mut quotes = HashMap::new();
    for (segment, rows) in data {
        let Some(rows) = rows.as_object() else {
            continue;
        };
        for (security_id, row) in rows {
            let Some(price) = number(row.get("last_price"))
                .or_else(|| number(row.get("ltp")))
                .filter(|price| *price > 0.0)
            else {
                continue;
            };
            let previous_close = number(row.get("previous_close_price"))
                .or_else(|| number(row.get("previous_close")))
                .or_else(|| {
                    row.get("ohlc")
                        .and_then(|ohlc| number(ohlc.get("close")))
                })
                .filter(|close| *close > 0.0);
            quotes.insert(
                format!("{}:{}", segment.trim().to_ascii_uppercase(), security_id.trim()),
                QuoteRow {
                    price,
                    previous_close,
                    volume: number(row.get("volume")).filter(|volume| *volume >= 0.0),
                },
            );
        }
    }
    Ok(quotes)
}

/// The option-chain expiry list: `data` as `YYYY-MM-DD` strings, soonest first.
pub(super) fn parse_expiries(body: &str) -> Result<Vec<String>, ProviderError> {
    let value = json(DataSource::Dhan, body)?;
    let rows = value
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| ProviderError::malformed(DataSource::Dhan, "expected expiry dates"))?;
    let mut expiries: Vec<String> = rows
        .iter()
        .filter_map(|row| row.as_str())
        .map(|date| date.trim().to_owned())
        .filter(|date| date_to_days(date).is_some())
        .collect();
    expiries.sort();
    expiries.dedup();
    Ok(expiries)
}

/// `YYYY-MM-DD` at `ms` on the Kolkata clock: the `fromDate`/`toDate` the chart APIs take.
pub(super) fn ist_date(ms: i64) -> String {
    days_date((ms + IST_OFFSET_MS).div_euclid(DAY_MS))
}

/// A `YYYY-MM-DD` date as days since 1970-01-01.
pub(super) fn date_to_days(date: &str) -> Option<i64> {
    parse_iso8601(&format!("{}T00:00:00.000Z", date.trim())).map(|ms| ms.div_euclid(DAY_MS))
}

/// Days since 1970-01-01 as `YYYY-MM-DD`.
pub(super) fn days_date(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The chart address for one of this venue's own candle lengths: intraday windows on
/// `/charts/intraday`, days on `/charts/historical`.
pub(super) fn chart_url(base: Timeframe) -> String {
    if base == Timeframe::DAY_1 {
        format!("{BASE_URL}/charts/historical")
    } else {
        format!("{BASE_URL}/charts/intraday")
    }
}
