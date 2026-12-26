//! Dhan's candles: the intraday chart answers at most 90 days a request (five years back) and
//! the daily chart everything from inception, so one page walks backwards in windows until it
//! holds what was asked for or reaches the floor of the history. Every other timeframe folds
//! from these on the Kolkata grid, so a folded candle's High and Low are the true range of the
//! trades inside it.

use super::wire::{chart_url, ist_date, parse_candles, post};
use super::{Dhan, Resolved};
use crate::candles::normalize;
use crate::error::ProviderError;
use crate::kline_endpoint::{self, KlineEndpoint};
use crate::paging::{HistoryStart, Paging};
use crate::ports::clock::Clock;
use crate::venue::candles::{CandleRequest, CandleSource};
use degenview_market_core::market::dhan::{DhanCredentials, carries_open_interest};
use degenview_market_core::{DataSource, Kline, Timeframe};
use std::collections::HashSet;
use std::time::Duration;

/// The most bars one page asks for.
const MAX_PER_REQUEST: usize = 5_000;
const DAY_MS: i64 = 86_400_000;
/// Dhan's intraday window: at most 90 days a request.
const INTRADAY_WINDOW_MS: i64 = 90 * DAY_MS;
/// A daily page steps back a year at a time.
const DAILY_WINDOW_MS: i64 = 366 * DAY_MS;
/// Intraday history reaches five years back; daily bars are taken from 2000.
const INTRADAY_FLOOR_MS: i64 = 5 * 366 * DAY_MS;
const DAILY_FLOOR_MS: i64 = 946_598_400_000;

const PAGING: Paging = Paging {
    page: MAX_PER_REQUEST,
    // Lengths folded from the minute need several pages of base bars, so one call may page past
    // a single request.
    max_candles: 20_000,
    pause: Duration::ZERO,
    history_start: HistoryStart::ShortPage,
};

struct Klines<'a> {
    venue: &'a Dhan,
    login: &'a DhanCredentials,
}

/// The `interval` the intraday chart takes for one of this venue's own lengths.
fn interval(base: Timeframe) -> &'static str {
    match base.nominal_ms() {
        300_000 => "5",
        900_000 => "15",
        1_500_000 => "25",
        3_600_000 => "60",
        _ => "1",
    }
}

impl Klines<'_> {
    /// One chart window: the bars of `market` at `base` opening on the IST dates of
    /// `[start_ms, end_ms]`.
    fn window(
        &self,
        market: &Resolved,
        base: Timeframe,
        start_ms: i64,
        end_ms: i64,
    ) -> Result<Vec<Kline>, ProviderError> {
        let mut body = serde_json::json!({
            "securityId": market.security_id,
            "exchangeSegment": market.segment,
            "instrument": market.instrument,
            "fromDate": ist_date(start_ms),
            "toDate": ist_date(end_ms),
        });
        if base != Timeframe::DAY_1 {
            body["interval"] = serde_json::Value::String(interval(base).to_owned());
            body["oi"] = serde_json::Value::String(
                if carries_open_interest(&market.segment) {
                    "true"
                } else {
                    "false"
                }
                .to_owned(),
            );
        }
        let text = post(
            self.venue.http.as_ref(),
            self.login,
            &chart_url(base),
            &body.to_string(),
            None,
        )?;
        parse_candles(&text, base)
    }
}

impl KlineEndpoint for Klines<'_> {
    const SOURCE: DataSource = DataSource::Dhan;
    const PAGING: Paging = PAGING;

    fn page(
        &self,
        id: &str,
        base: Timeframe,
        limit: usize,
        before: Option<i64>,
    ) -> Result<Vec<Kline>, ProviderError> {
        let market = self.venue.resolve(id)?;
        let now = self.venue.clock.now_ms();
        let daily = base == Timeframe::DAY_1;
        let floor = if daily {
            DAILY_FLOOR_MS
        } else {
            now.saturating_sub(INTRADAY_FLOOR_MS)
        };
        let step = if daily {
            DAILY_WINDOW_MS
        } else {
            INTRADAY_WINDOW_MS
        };
        let mut end = before.map_or(now, |before| before.saturating_sub(1));
        let mut collected: Vec<Kline> = Vec::new();
        loop {
            let start = end.saturating_sub(step).max(floor);
            let mut candles = self.window(&market, base, start, end)?;
            if let Some(before) = before {
                candles.retain(|candle| candle.open_time < before);
            }
            collected.append(&mut candles);
            if collected.len() >= limit || start <= floor {
                break;
            }
            end = start.saturating_sub(1);
        }
        collected.sort_by_key(|candle| candle.open_time);
        let mut seen = HashSet::new();
        collected.retain(|candle| seen.insert(candle.open_time));
        if collected.len() > limit {
            collected.drain(..collected.len() - limit);
        }
        Ok(normalize(collected))
    }
}

impl CandleSource for Dhan {
    fn fetch_candles(&self, request: &CandleRequest<'_>) -> Result<Vec<Kline>, ProviderError> {
        let login = self.login()?;
        kline_endpoint::candles(
            &Klines {
                venue: self,
                login: &login,
            },
            self.clock.now_ms(),
            request,
        )
    }
}
