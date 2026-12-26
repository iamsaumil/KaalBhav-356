//! Dhan's wire shapes, read back from recorded answers: the chart's parallel arrays (with a
//! day's stamp put back to the IST midnight), the scrip master's segment mapping, a market-quote
//! row, and a chain's strike-keyed contracts — plus the requests the windowed candle fetch and
//! the signed calls actually send, and the refusals they are told as.

use super::Dhan;
use super::catalog::parse_scrip_master;
use super::wire::{date_to_days, parse_candles, parse_quotes};
use crate::error::ErrorKind;
use crate::ports::fakes::Rig;
use crate::venue::candles::{CandleRequest, CandleSource};
use crate::venue::options::OptionChains;
use crate::venue::quotes::{QuoteRequest, QuoteSource};
use crate::venue::search::SymbolSearch;
use degenview_market_core::exchange::Market;
use degenview_market_core::market::dhan::DhanCredentials;
use degenview_market_core::{DataSource, Timeframe, VenueSymbol};

fn venue(rig: &Rig) -> Dhan {
    Dhan::new(&rig.context())
}

fn signed(rig: &Rig) {
    rig.credentials.save_dhan(DhanCredentials {
        client_id: "1100000001".to_owned(),
        access_token: "token-value".to_owned(),
    });
}

#[test]
fn intraday_bars_keep_their_epoch_open() {
    let body = r#"{"open":[2450.0],"high":[2455.0],"low":[2448.0],"close":[2452.5],"volume":[12345],"timestamp":[1796974800]}"#;
    let bars = parse_candles(body, Timeframe::MINUTE_15).expect("bars");
    assert_eq!(bars.len(), 1);
    assert_eq!(bars[0].open_time, 1_796_974_800_000);
    assert_eq!(bars[0].close_time - bars[0].open_time, 900_000 - 1);
    assert_eq!(bars[0].high, 2455.0);
    assert_eq!(bars[0].volume, 12_345.0);
}

#[test]
fn a_days_bar_opens_at_the_ist_midnight_whichever_way_it_is_stamped() {
    // 2026-12-11 stamped as UTC midnight, and the same date as a true IST-midnight epoch.
    let utc_stamped = r#"{"timestamp":[1796947200],"open":[1],"high":[1],"low":[1],"close":[1],"volume":[1]}"#;
    let ist_stamped = r#"{"timestamp":[1796927400],"open":[1],"high":[1],"low":[1],"close":[1],"volume":[1]}"#;
    for body in [utc_stamped, ist_stamped] {
        let bars = parse_candles(body, Timeframe::DAY_1).expect("bars");
        assert_eq!(bars[0].open_time, 1_796_947_200_000 - 19_800_000, "{body}");
        assert_eq!(bars[0].close_time - bars[0].open_time, 86_400_000 - 1);
    }
}

#[test]
fn an_empty_chart_answer_is_an_empty_range_not_a_failure() {
    let body = r#"{"open":[],"high":[],"low":[],"close":[],"volume":[],"timestamp":[]}"#;
    let bars = parse_candles(body, Timeframe::MINUTE_15).expect("bars");
    assert!(bars.is_empty());
}

const SCRIP_MASTER: &str = "\
SEM_EXM_EXCH_ID,SEM_SEGMENT,SEM_SMST_SECURITY_ID,SEM_INSTRUMENT_NAME,SEM_EXPIRY_CODE,SEM_TRADING_SYMBOL,SEM_LOT_UNITS,SEM_CUSTOM_SYMBOL,SEM_EXPIRY_DATE,SEM_STRIKE_PRICE,SEM_OPTION_TYPE,SEM_TICK_SIZE,SEM_EXPIRY_FLAG,SEM_EXCH_INSTRUMENT_TYPE,SEM_SERIES,SM_SYMBOL_NAME
NSE,E,1333,EQUITY,,RELIANCE,,RELIANCE,,,,,EQ,,Reliance Industries Limited
NSE,D,49081,OPTSTK,20261229,NIFTY26DEC2524500CE,25,NIFTY,2026-12-29,24500,CE,,,,,
BSE,E,500209,EQUITY,,INFY,,INFY,,,,,EQ,,\"Infosys Limited, Bangalore\"
";

#[test]
fn the_scrip_master_names_segments_the_apis_take() {
    let listed = parse_scrip_master(SCRIP_MASTER).expect("scrip master");
    assert_eq!(listed.len(), 3);
    let reliance = &listed[0];
    assert_eq!(reliance.id, "NSE_EQ:1333");
    assert_eq!(reliance.ticker, "RELIANCE");
    assert_eq!(reliance.name, "Reliance Industries Limited");
    assert_eq!(listed[1].id, "NSE_FNO:49081");
    assert_eq!(listed[1].instrument, "OPTSTK");
    // A quoted company name keeps its comma.
    assert_eq!(listed[2].name, "Infosys Limited, Bangalore");
}

#[test]
fn search_finds_a_share_by_its_company_and_the_indices_without_the_list() {
    let rig = Rig::new();
    rig.http.on("api-scrip-master", SCRIP_MASTER);
    let found = venue(&rig).search_tickers("reliance").expect("search");
    let hits = found.hits;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].full_symbol, "NSE_EQ:1333");
    assert_eq!(hits[0].source, DataSource::Dhan);
    let known = venue(&rig).known_tickers("NIFTY").hits;
    assert!(known.iter().any(|hit| hit.full_symbol == "IDX_I:13"), "{known:?}");
}

const BARS: &str = r#"{"open":[2450.0,2452.5],"high":[2455.0,2460.0],"low":[2448.0,2450.0],"close":[2452.5,2458.0],"volume":[12345,9000],"timestamp":[1796974800,1796975700]}"#;

#[test]
fn the_newest_page_asks_the_intraday_chart_signed_and_reads_oldest_first() {
    let rig = Rig::new();
    signed(&rig);
    rig.http.on("/charts/intraday", BARS);
    let symbol = VenueSymbol::new(DataSource::Dhan, "NSE_EQ:1333");
    let candles = venue(&rig)
        .fetch_candles(&CandleRequest::latest(&symbol, Timeframe::MINUTE_15, 2))
        .expect("candles");
    assert_eq!(candles.len(), 2);
    assert_eq!(candles[0].open_time, 1_796_974_800_000);
    let sent = rig.http.sent();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(sent[0].headers.contains(&("client-id".into(), "1100000001".into())), "{sent:?}");
    assert!(sent[0].headers.contains(&("access-token".into(), "token-value".into())), "{sent:?}");
    let body: serde_json::Value =
        serde_json::from_str(&sent[0].body.clone().expect("a body")).expect("json body");
    assert_eq!(body["securityId"], "1333");
    assert_eq!(body["exchangeSegment"], "NSE_EQ");
    assert_eq!(body["instrument"], "EQUITY");
    assert_eq!(body["interval"], "15");
    assert!(body["fromDate"].as_str().is_some_and(|d| d.len() == 10), "{body}");
    assert!(body["toDate"].as_str().is_some_and(|d| d.len() == 10), "{body}");
}

#[test]
fn a_trading_symbol_resolves_through_the_scrip_master_to_its_row() {
    for (symbol, security_id, instrument) in [
        ("NIFTY26DEC2524500CE", "49081", "OPTSTK"),
        ("RELIANCE", "1333", "EQUITY"),
    ] {
        let rig = Rig::new();
        signed(&rig);
        rig.http.on("api-scrip-master", SCRIP_MASTER);
        rig.http.on("/charts/intraday", BARS);
        let venue_symbol = VenueSymbol::new(DataSource::Dhan, symbol);
        let candles = venue(&rig)
            .fetch_candles(&CandleRequest::latest(&venue_symbol, Timeframe::MINUTE_15, 2))
            .expect("candles");
        assert_eq!(candles.len(), 2, "{symbol}");
        let body_text = rig
            .http
            .sent()
            .into_iter()
            .find_map(|sent| sent.body)
            .expect("a chart body");
        let body: serde_json::Value = serde_json::from_str(&body_text).expect("json body");
        assert_eq!(body["securityId"], security_id, "{symbol}");
        assert_eq!(body["instrument"], instrument, "{symbol}");
        assert!(body["exchangeSegment"].as_str().is_some_and(|s| !s.is_empty()), "{symbol}");
    }
}

#[test]
fn without_a_login_candles_refuse_as_missing_key_and_ask_nothing() {
    let rig = Rig::new();
    let symbol = VenueSymbol::new(DataSource::Dhan, "NSE_EQ:1333");
    let error = venue(&rig)
        .fetch_candles(&CandleRequest::latest(&symbol, Timeframe::MINUTE_15, 2))
        .expect_err("no login");
    assert_eq!(error.kind, ErrorKind::MissingKey);
    assert!(rig.http.sent().is_empty());
}

#[test]
fn a_spent_token_is_told_as_unauthorized_and_a_rate_limit_as_one() {
    for (status, kind) in [(401, ErrorKind::Unauthorized), (429, ErrorKind::RateLimited)] {
        let rig = Rig::new();
        signed(&rig);
        rig.http.on_raw("/charts/intraday", status, r#"{"errorType":"Authentication_Failure","errorMessage":"Invalid token"}"#, &[]);
        let symbol = VenueSymbol::new(DataSource::Dhan, "NSE_EQ:1333");
        let error = venue(&rig)
            .fetch_candles(&CandleRequest::latest(&symbol, Timeframe::MINUTE_15, 2))
            .expect_err("refused");
        assert_eq!(error.kind, kind, "{status}");
    }
}

const QUOTES: &str = r#"{"data":{"NSE_EQ":{"1333":{"last_price":2452.5,"ohlc":{"open":2450.0,"high":2455.0,"low":2448.0,"close":2440.0},"volume":12345}}}}"#;

#[test]
fn quotes_read_the_last_price_the_previous_close_and_the_volume() {
    let rows = parse_quotes(QUOTES).expect("quotes");
    let row = rows["NSE_EQ:1333"];
    assert_eq!(row.price, 2452.5);
    assert_eq!(row.previous_close, Some(2440.0));
    assert_eq!(row.volume, Some(12_345.0));

    let rig = Rig::new();
    signed(&rig);
    rig.http.on("/marketfeed/quote", QUOTES);
    let asked = [
        QuoteRequest::plain(DataSource::Dhan, "NSE_EQ:1333"),
        QuoteRequest::plain(DataSource::Dhan, "NSE_EQ:999990"),
    ];
    let fetched = venue(&rig)
        .fetch_quotes(Market::Spot, &asked)
        .expect("quotes");
    assert_eq!(fetched.outcome.quotes["NSE_EQ:1333"].price, 2452.5);
    assert!(fetched.outcome.rejected.contains("NSE_EQ:999990"));
    let sent = rig.http.sent();
    let body: serde_json::Value =
        serde_json::from_str(&sent[0].body.clone().expect("a body")).expect("json body");
    assert_eq!(body["NSE_EQ"], serde_json::json!(["1333", "999990"]));
}

const EXPIRIES: &str = r#"{"data":["2026-12-29","2027-01-05"]}"#;
const CHAIN: &str = r#"{"data":{"last_price":24500.0,"oc":{"24500.000000":{"ce":{"security_id":49081,"last_price":120.5,"oi":1000,"implied_volatility":12.5,"top_bid_price":119.0,"top_ask_price":121.0,"volume":500},"pe":{"security_id":49082,"last_price":118.0,"oi":900,"implied_volatility":12.6,"top_bid_price":117.0,"top_ask_price":119.0,"volume":400}}}}}"#;

#[test]
fn a_chain_reads_premium_bid_ask_volume_and_open_interest_by_strike() {
    let rig = Rig::new();
    signed(&rig);
    rig.http.on("/optionchain/expirylist", EXPIRIES);
    rig.http.on("/v2/optionchain", CHAIN);
    let chain = venue(&rig)
        .fetch_option_chain("IDX_I:13", None)
        .expect("chain");
    assert_eq!(chain.underlying_price, Some(24_500.0));
    assert_eq!(chain.expiries.len(), 2);
    assert_eq!(chain.expiry, date_to_days("2026-12-29"));
    assert_eq!(chain.calls.len(), 1);
    let call = &chain.calls[0];
    assert_eq!(call.strike, 24_500.0);
    assert_eq!(call.last, Some(120.5));
    assert_eq!(call.bid, Some(119.0));
    assert_eq!(call.ask, Some(121.0));
    assert_eq!(call.volume, Some(500));
    assert_eq!(call.open_interest, Some(1_000));
    assert_eq!(call.implied_volatility, Some(0.125));
    // No scrip master was recorded, so the contract keeps the id its candles are asked by.
    assert_eq!(call.symbol, "NSE_FNO:49081");
    assert_eq!(chain.puts[0].open_interest, Some(900));
    // Both chain questions ride the three-second schedule.
    let sent = rig.http.sent();
    assert!(sent.iter().all(|s| s.pace.is_some()), "{sent:?}");
}
