use super::*;
use degenview_market_core::market::bucket::Grid;

const HOUR_MS: i64 = 3_600_000;

fn bar(open_time: i64, close_time: i64, high: f64, low: f64, close: f64) -> Kline {
    Kline {
        open_time,
        close_time,
        open: close,
        high,
        low,
        close,
        volume: 1.0,
    }
}

#[test]
fn the_visible_high_and_low_are_the_extremes_in_view() {
    assert_eq!(visible_high_low(&[]), None);
    let bars = [
        bar(0, HOUR_MS, 110.0, 95.0, 105.0),
        bar(HOUR_MS, 2 * HOUR_MS, 120.0, 100.0, 115.0),
        bar(2 * HOUR_MS, 3 * HOUR_MS, 112.0, 90.0, 92.0),
    ];
    assert_eq!(visible_high_low(&bars), Some((120.0, 90.0)));
    assert_eq!(visible_high_low(&bars[..1]), Some((110.0, 95.0)));
}

#[test]
fn the_previous_day_close_is_the_last_bar_of_the_day_before() {
    // Hourly bars across a UTC midnight: day one's last bar closes at the boundary, and the
    // forming bar of day two is the newest.
    let bars = [
        bar(0, HOUR_MS, 110.0, 90.0, 100.0),
        bar(DAY_MS - HOUR_MS, DAY_MS, 120.0, 100.0, 110.0),
        bar(DAY_MS, DAY_MS + HOUR_MS, 130.0, 115.0, 120.0),
    ];
    assert_eq!(previous_day_close(&bars, Grid::Utc), Some(110.0));
}

#[test]
fn on_a_daily_chart_it_is_the_bar_before() {
    let bars = [
        bar(0, DAY_MS, 110.0, 90.0, 100.0),
        bar(DAY_MS, 2 * DAY_MS, 120.0, 100.0, 110.0),
        bar(2 * DAY_MS, 3 * DAY_MS, 130.0, 115.0, 120.0),
    ];
    assert_eq!(previous_day_close(&bars, Grid::Utc), Some(110.0));
    // A 23-hour day across a clock change is still a day.
    let spring = [
        bar(0, 23 * HOUR_MS, 110.0, 90.0, 100.0),
        bar(23 * HOUR_MS, 47 * HOUR_MS, 120.0, 100.0, 110.0),
    ];
    assert_eq!(previous_day_close(&spring, Grid::Utc), Some(100.0));
}

#[test]
fn there_is_no_previous_day_at_the_start_of_a_series_or_on_a_week() {
    assert_eq!(previous_day_close(&[], Grid::Utc), None);
    let today_only = [bar(DAY_MS, DAY_MS + HOUR_MS, 130.0, 115.0, 120.0)];
    assert_eq!(previous_day_close(&today_only, Grid::Utc), None);
    let weekly = [
        bar(0, 7 * DAY_MS, 110.0, 90.0, 100.0),
        bar(7 * DAY_MS, 14 * DAY_MS, 130.0, 115.0, 120.0),
    ];
    assert_eq!(
        previous_day_close(&weekly, Grid::Utc),
        None,
        "a week holds no previous day"
    );
}
