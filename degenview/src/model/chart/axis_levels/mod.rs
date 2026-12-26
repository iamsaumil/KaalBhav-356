//! The prices the price axis can tag beside the last price: the highest high and lowest low
//! in view, and the previous trading day's close.
//!
//! Pure: given the bars and the market's bucket grid, never the clock, so a frame, a snapshot
//! and a test agree on one answer. These are TradingView's *High and low* and *Previous day
//! close* axis labels and lines (Settings ▸ Scales and lines); what was checked against it is
//! listed in `docs/chart-canvas.md`.

use degenview_market_core::Kline;
use degenview_market_core::market::bucket::Grid;
use degenview_market_core::market::session;

#[cfg(test)]
mod tests;

/// The highest high and the lowest low among `bars` (the bars in view, as the chart draws
/// them): TradingView names the extremes of what is on screen, not of the whole series.
/// `None` with nothing to name.
pub fn visible_high_low(bars: &[Kline]) -> Option<(f64, f64)> {
    let first = bars.first()?;
    let (mut high, mut low) = (first.high, first.low);
    for bar in &bars[1..] {
        high = high.max(bar.high);
        low = low.min(bar.low);
    }
    Some((high, low))
}

const DAY_MS: i64 = 86_400_000;

/// The previous trading day's close.
///
/// On a daily chart it is the bar before the newest: that bar ended at this day's open,
/// whatever stamp the provider puts on a day. On a shorter chart it is the close of the last
/// bar that had closed by the time the newest bar's trading day opened — midnight UTC on a
/// market that trades around the clock, the session's open on a share's grid. A bar of a
/// week or longer carries no day inside it, so there is no previous day to name. `None` until
/// a loaded bar closed before that open: the start of the series.
pub fn previous_day_close(bars: &[Kline], grid: Grid) -> Option<f64> {
    let last = bars.last()?;
    let span = last.close_time - last.open_time;
    // A day bar spans its day (23–25 hours across a clock change); a week or longer is out.
    if (DAY_MS / 24 * 20..=DAY_MS / 24 * 40).contains(&span) {
        return bars.iter().rev().nth(1).map(|bar| bar.close);
    }
    if span > DAY_MS / 24 * 40 {
        return None;
    }
    let opened = match grid {
        Grid::Utc | Grid::WeekdayUtc => session::bar_day(last.open_time) * DAY_MS,
        _ => grid.day_open_ms(grid.session_day(last.open_time)),
    };
    bars.iter()
        .rev()
        .find(|bar| bar.close_time <= opened)
        .map(|bar| bar.close)
}
