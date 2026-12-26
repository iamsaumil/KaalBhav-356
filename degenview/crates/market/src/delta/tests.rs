//! Delta's wire shapes, read back from recorded answers: the product master's rows (a strike
//! written as text, a settled product, an expiry read out of the symbol itself), a chain joined
//! to its tickers by product id with one product left unpriced, the chart history's parallel
//! arrays, a watchlist round, and the searches that need no network — plus the refusals the
//! envelope is told as.

use super::Delta;
use super::wire::{parse_candles, parse_products};
use crate::error::ErrorKind;
use crate::ports::fakes::Rig;
use crate::venue::candles::{CandleRequest, CandleSource};
use crate::venue::options::OptionChains;
use crate::venue::quotes::{QuoteRequest, QuoteSource};
use crate::venue::search::SymbolSearch;
use degenview_market_core::exchange::Market;
use degenview_market_core::{DataSource, Timeframe, VenueSymbol};

fn venue(rig: &Rig) -> Delta {
    Delta::new(&rig.context())
}

#[test]
fn intraday_bars_keep_their_epoch_open() {
    let body = r#"{"success":true,"result":{"t":[1796974800,1796975700],"o":[1200.0,1250.0],"h":[1260.0,1280.0],"l":[1190.0,1240.0],"c":[1250.0,1275.0],"v":[10,20],"s":"ok"}}"#;
    let bars = parse_candles(body, Timeframe::MINUTE_15).expect("bars");
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].open_time, 1_796_974_800_000);
    assert_eq!(bars[0].close_time - bars[0].open_time, 900_000 - 1);
    assert_eq!(bars[0].high, 1260.0);
    assert_eq!(bars[1].volume, 20.0);
}

const PRODUCTS: &str = r#"{"success":true,"result":[
{"id":12345,"symbol":"C-BTC-85000-251226","contract_type":"call_options","strike_price":85000,"settlement_time":"2026-12-25T12:00:00.000Z","state":"live"},
{"id":12346,"symbol":"P-BTC-85000-251226","contract_type":"put_options","strike_price":"85000","settlement_time":"2026-12-25T12:00:00.000Z","state":"live"},
{"id":12347,"symbol":"C-BTC-90000-251226","contract_type":"call_options","state":"live"},
{"id":9,"symbol":"C-BTC-80000-251226","contract_type":"call_options","strike_price":80000,"settlement_time":"2026-12-25T12:00:00.000Z","state":"settled"}
],"meta":{"after":null}}"#;

#[test]
fn the_product_master_names_only_the_live_btc_contracts() {
    let (products, next) = parse_products(PRODUCTS).expect("products");
    assert_eq!(next, None);
    assert_eq!(products.len(), 3);
    assert_eq!(products[0].id, "12345");
    assert!(products[0].is_call);
    assert_eq!(products[0].strike, 85_000.0);
    assert!(!products[1].is_call);
    // No strike_price and no settlement_time: the symbol itself says both.
    assert_eq!(products[2].strike, 90_000.0);
    assert_eq!(products[1].expiry_day, products[2].expiry_day);
}

const TICKERS: &str = r#"{"success":true,"result":[
{"product_id":12345,"symbol":"C-BTC-85000-251226","close":1250.5,"spot_price":85234.0,"quotes":{"best_bid":1240.0,"best_ask":1260.0,"mark_iv":0.52},"volume":120,"oi_contracts":340},
{"product_id":12346,"symbol":"P-BTC-85000-251226","close":900.0,"quotes":{"best_bid":890.0,"best_ask":910.0,"mark_iv":52.0},"volume":80,"oi":210}
]}"#;

#[test]
fn a_chain_reads_premium_bid_ask_volume_and_open_interest_by_strike() {
    let rig = Rig::new();
    rig.http.on("/v2/products", PRODUCTS);
    rig.http.on("/v2/tickers", TICKERS);
    let chain = venue(&rig).fetch_option_chain("BTC", None).expect("chain");
    assert_eq!(chain.underlying_price, Some(85_234.0));
    assert_eq!(chain.expiries.len(), 1);
    assert_eq!(chain.expiry, chain.expiries.first().copied());
    assert_eq!(chain.calls.len(), 2);
    let call = &chain.calls[0];
    assert_eq!(call.symbol, "C-BTC-85000-251226");
    assert_eq!(call.strike, 85_000.0);
    assert_eq!(call.last, Some(1250.5));
    assert_eq!(call.bid, Some(1240.0));
    assert_eq!(call.ask, Some(1260.0));
    assert_eq!(call.volume, Some(120));
    assert_eq!(call.open_interest, Some(340));
    assert_eq!(call.implied_volatility, Some(0.52));
    assert!(call.in_the_money);
    // The 90000 call has no ticker: it stands in its row, unpriced.
    assert_eq!(chain.calls[1].symbol, "C-BTC-90000-251226");
    assert_eq!(chain.calls[1].last, None);
    assert_eq!(chain.puts.len(), 1);
    assert_eq!(chain.puts[0].open_interest, Some(210));
    // A mark_iv written as a percent is read as one.
    assert_eq!(chain.puts[0].implied_volatility, Some(0.52));
    assert!(!chain.puts[0].in_the_money);
    // Every question rides the Delta schedule.
    let sent = rig.http.sent();
    assert!(sent.iter().all(|s| s.pace.is_some()), "{sent:?}");
    assert!(sent.iter().any(|s| s.url.contains("expiry_date=25-12-2026")), "{sent:?}");
}

const HISTORY: &str = r#"{"success":true,"result":{"t":[1796974800,1796975700],"o":[1200.0,1250.0],"h":[1260.0,1280.0],"l":[1190.0,1240.0],"c":[1250.0,1275.0],"v":[10,20],"s":"ok"}}"#;

#[test]
fn a_contracts_premium_candles_are_asked_by_its_own_symbol() {
    let rig = Rig::new();
    rig.http.on("/v2/chart/history", HISTORY);
    let symbol = VenueSymbol::new(DataSource::Delta, "C-BTC-85000-251226");
    let candles = venue(&rig)
        .fetch_candles(&CandleRequest::latest(&symbol, Timeframe::MINUTE_15, 2))
        .expect("candles");
    assert_eq!(candles.len(), 2);
    assert_eq!(candles[0].open_time, 1_796_974_800_000);
    let sent = rig.http.sent();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(sent[0].url.contains("symbol=C-BTC-85000-251226"), "{}", sent[0].url);
    assert!(sent[0].url.contains("resolution=15"), "{}", sent[0].url);
}

#[test]
fn the_underlyings_candles_are_the_perpetuals() {
    let rig = Rig::new();
    rig.http.on("/v2/chart/history", HISTORY);
    let symbol = VenueSymbol::new(DataSource::Delta, "BTC");
    venue(&rig)
        .fetch_candles(&CandleRequest::latest(&symbol, Timeframe::MINUTE_15, 2))
        .expect("candles");
    let sent = rig.http.sent();
    assert!(sent[0].url.contains("symbol=BTCUSD"), "{}", sent[0].url);
}

#[test]
fn a_refusal_in_the_envelope_is_told_as_the_hosts_words() {
    let rig = Rig::new();
    rig.http.on_raw(
        "/v2/chart/history",
        200,
        r#"{"success":false,"error":{"code":"bad_request","message":"unknown symbol"}}"#,
        &[],
    );
    let symbol = VenueSymbol::new(DataSource::Delta, "C-BTC-85000-251226");
    let error = venue(&rig)
        .fetch_candles(&CandleRequest::latest(&symbol, Timeframe::MINUTE_15, 2))
        .expect_err("refused");
    match &error.kind {
        ErrorKind::Refused(Some(words)) => assert_eq!(words, "unknown symbol"),
        kind => panic!("{kind:?}"),
    }
}

const QUOTE_TICKERS: &str = r#"{"success":true,"result":[
{"symbol":"BTCUSD","close":85234.0,"volume":999.0,"ltp_change_24h":2.0}
]}"#;

#[test]
fn quotes_read_the_last_price_the_volume_and_a_previous_close_from_the_days_change() {
    let rig = Rig::new();
    rig.http.on("/v2/tickers", QUOTE_TICKERS);
    let asked = [
        QuoteRequest::plain(DataSource::Delta, "BTC"),
        QuoteRequest::plain(DataSource::Delta, "ETH"),
    ];
    let fetched = venue(&rig).fetch_quotes(Market::Spot, &asked).expect("quotes");
    let quote = &fetched.outcome.quotes["BTC"];
    assert_eq!(quote.price, 85_234.0);
    assert_eq!(quote.volume_24h, Some(999.0));
    let previous = quote.previous_day_price.expect("previous close");
    assert!((previous - 85_234.0 / 1.02).abs() < 1e-9, "{previous}");
    assert!(fetched.outcome.rejected.contains("ETH"));
}

#[test]
fn search_finds_the_underlying_and_a_contract_named_by_its_symbol() {
    let rig = Rig::new();
    let venue = venue(&rig);
    let underlying = venue.known_tickers("btc").hits;
    assert!(underlying.iter().any(|hit| hit.full_symbol == "BTC"), "{underlying:?}");
    let contract = venue
        .search_tickers("c-btc-85000-251226")
        .expect("search")
        .hits;
    assert_eq!(contract.len(), 1);
    assert_eq!(contract[0].full_symbol, "C-BTC-85000-251226");
    assert_eq!(contract[0].source, DataSource::Delta);
    assert!(venue.known_tickers("doge").hits.is_empty());
}
