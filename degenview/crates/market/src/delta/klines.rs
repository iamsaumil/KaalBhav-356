//! Delta's premium candles: the chart history answers parallel arrays for a `[from, to]`
//! window, so one page walks backwards in windows until it holds what was asked for, reaches
//! the floor of a contract's short life, or meets an empty window — the trades before a
//! contract was listed. A window holds about what was asked for (a day at the least, half a
//! year at the most), so the newest page is newest-first only in its asking. Every other
//! timeframe folds from these on the UTC grid.

use super::wire::{get, parse_candles};
use super::{BASE_URL, Delta};
use crate::candles::normalize;
use crate::error::{ErrorKind, ProviderError};
use crate::kline_endpoint::{self, KlineEndpoint};
use crate::paging::{HistoryStart, Paging};
use crate::ports::clock::Clock;
use crate::venue::candles::{CandleRequest, CandleSource};
use degenview_market_core::market::delta::history_symbol;
use degenview_market_core::{DataSource, Kline, Timeframe};
use std::collections::HashSet;
use std::time::Duration;

/// The most bars one page asks for.
const MAX_PER_REQUEST: usize = 5_000;
const DAY_MS: i64 = 86_400_000;
/// The longest window one history request asks for.
const MAX_WINDOW_MS: i64 = 180 * DAY_MS;
/// History reaches back two years: a listed option's whole life, and margin enough.
const FLOOR_MS: i64 = 2 * 366 * DAY_MS;

const PAGING: Paging = Paging {
    page: MAX_PER_REQUEST,
    max_candles: 20_000,
    pause: Duration::ZERO,
    history_start: HistoryStart::ShortPage,
};

struct Klines<'a> {
    venue: &'a Delta,
}

/// The `resolution` the chart history takes for one of this venue's own lengths.
fn resolution(base: Timeframe) -> &'static str {
    if base == Timeframe::DAY_1 {
        return "D";
    }
    if base == Timeframe::WEEK_1 {
        return "W";
    }
    match base.nominal_ms() {
        300_000 => "5",
        900_000 => "15",
        3_600_000 => "60",
        14_400_000 => "240",
        _ => "1",
    }
}

/// How far back one window reaches: enough for the page asked for, a day at the least, half a
/// year at the most.
fn window_ms(base: Timeframe, limit: usize) -> i64 {
    let asked = (limit as i64).saturating_mul(base.nominal_ms());
    asked.clamp(DAY_MS, MAX_WINDOW_MS)
}

impl Klines<'_> {
    /// One history window of `symbol` at `base`, opening in `[start_ms, end_ms]`.
    fn window(
        &self,
        symbol: &str,
        base: Timeframe,
        start_ms: i64,
        end_ms: i64,
    ) -> Result<Vec<Kline>, ProviderError> {
        let url = format!(
            "{BASE_URL}/v2/chart/history?symbol={symbol}&resolution={}&from={}&to={}",
            resolution(base),
            start_ms.div_euclid(1_000),
            end_ms.div_euclid(1_000),
        );
        let text = get(self.venue.http.as_ref(), &url)?;
        parse_candles(&text, base)
    }
}

impl KlineEndpoint for Klines<'_> {
    const SOURCE: DataSource = DataSource::Delta;
    const PAGING: Paging = PAGING;

    fn page(
        &self,
        id: &str,
        base: Timeframe,
        limit: usize,
        before: Option<i64>,
    ) -> Result<Vec<Kline>, ProviderError> {
        let unknown = || ProviderError::new(DataSource::Delta, ErrorKind::UnknownSymbol);
        let symbol = history_symbol(id).ok_or_else(unknown)?;
        let now = self.venue.clock.now_ms();
        let floor = now.saturating_sub(FLOOR_MS);
        let step = window_ms(base, limit);
        let mut end = before.map_or(now, |before| before.saturating_sub(1));
        let mut collected: Vec<Kline> = Vec::new();
        loop {
            let start = end.saturating_sub(step).max(floor);
            let mut candles = self.window(&symbol, base, start, end)?;
            if let Some(before) = before {
                candles.retain(|candle| candle.open_time < before);
            }
            // An empty window older than the newest trades is the start of the market's life:
            // older windows would only repeat it, down to the floor.
            let empty = candles.is_empty();
            collected.append(&mut candles);
            if empty || collected.len() >= limit || start <= floor {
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

impl CandleSource for Delta {
    fn fetch_candles(&self, request: &CandleRequest<'_>) -> Result<Vec<Kline>, ProviderError> {
        kline_endpoint::candles(
            &Klines { venue: self },
            self.clock.now_ms(),
            request,
        )
    }
}
