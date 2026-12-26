# Pending List — TradingView vs DegenView (after P0)

> P0 (price-axis Labels & Lines) is coded in `degenview/` — see the HTML demo.
> This file lists **everything still pending** from our whole discussion, where each
> item comes from, and **how we get it** (source / method).

## How this list was made (so you can trust it)

1. **TradingView side** — official sources only: tradingview.com/features,
   Support docs *Drawing tools available* (43000703396), *Chart types* (43000703407),
   *Getting started with Supercharts* (43000746464), the price-scale **Labels/Lines**
   lists (TV settings, mirrored in NinjaTrader's TV-chart doc + TV bid/ask blog).
2. **DegenView side** — code inspection, not the README: `src/model/drawings/tool.rs`
   (86 tools), `src/model/indicators/` (4 native + 21 bundled Pine),
   `src/model/chart/context/` (all right-click menus), `canvas/` settings,
   `price_scale.rs` modes, `crates/bars/src/kind.rs` (18 chart types), workspace
   panels, plus its `docs/` guides (charts, price-scale, formula-symbols…).
3. Cross-matched item-by-item in `TV_DEGEN_COMPLETE_INVENTORY.md`, then
   **re-verified today** (formula spreads, replay speeds, timezone) — two items
   moved from "pending" to "already done" that way.

Already done, so **not** pending: left drawing toolbar (complete), Pine v6 +
debugger/profiler/Strategy Tester, 18 chart types incl. Range, **formula spreads**
(`BTCUSDT/ETHUSDT`), replay (8 speeds), volume-profile drawings, economic
calendar, depth ladder, paper trading, BTC spot + perpetuals, MCP server,
Yahoo Indian tickers (`.NS`, `^NSEI` — intraday grid fix written this session, see #29b), all of **P0** (below).

Effort: S = days · M = 1–3 weeks · L = 1–2 months. Licence rule: GPL-3.0 base
accepts Apache-2.0 / BSD / MIT ports only.

---

## P0 — finish what this session started

| # | Pending item | TradingView | DegenView now | How we get it | Effort |
|---|---|---|---|---|---|
| 1 | Windows compile + test gate (`cargo check`, targeted tests) | — | code written, unverified | On your laptop per `BUILD_WINDOWS.md`; paste errors back, fixes made here | S (you) |
| 2 | **Bid/Ask data feed** (tags/lines already built) | Bid & ask labels/lines | toggles + painting done, **no data** (SourceQuote/WatchlistQuote carry no bid/ask) | Extend quote types with `bid/ask: Option<f64>`; populate per venue from tickers already parsed (Binance `bidPrice/askPrice`, Bybit `bid1/ask1`, OKX `bidPx/askPx`, Coinbase/Kraken equivalents); workspace sync mirrors extended-quote sync → `set_bid_ask` | M |
| 3 | Pine overlay indicators' axis tags | Name/value tags for every indicator | native EMA/Bollinger tags ✅; Pine plots ❌ | Collect last plot values from `VisualOutput` overlays in the frame; reuse the same level-tags path | M |
| 4 | Minor scale-settings rows: corner A/L-button visibility, currency/units label mode, scales placement (left scale) | Settings ▸ Scales and lines (§2c of inventory) | ❌ (lock price-to-bar ratio deliberately absent upstream — skip unless you ask) | Native canvas settings + menu rows, same pattern as P0 | S–M |
| 5 | Visual check vs your TV screenshot | High/Low pills at right positions/colours | implemented to match | You screenshot the Windows build; we tune spacing/colours from the picture | S |

## P1 — basic everyday parity

| # | Pending item | TradingView | DegenView now | How we get it | Effort |
|---|---|---|---|---|---|
| 6 | Bottom-bar date-range presets (1D 5D 1M 3M 6M YTD 1Y 5Y All) + Go-to-date | ✅ presets + picker | ❌ not found in chart UI (an MCP date menu exists elsewhere) | Native viewport presets in the chart's bottom bar; reuse existing date-menu logic if portable | S–M |
| 7 | Per-chart timezone picker | ✅ Exchange/local per chart | ◐ app-global Chart Timezone in Settings only | Persist zone per chart like `scale_mode` (see `docs/price-scale.md` pattern) + bottom-bar selector | M |
| 8 | Left-strip **Remove drawings/indicators** menu | ✅ bottom of left toolbar | ◐ exists in chart right-click menu only | Surface the same actions in the tool sidebar's bottom menu (actions already in model) | S |
| 9 | Emoji/Icons tile | ✅ icon tool | ◐ emoji via Signpost only | Emoji picker feeding a signpost/icon drawing (system emoji) | S |
| 10 | **Alerts on drawings** (cross my trendline) | ✅ | ❌ | Alert engine + segment-cross check on drawing anchors; new alert condition type | M |
| 11 | **Watchlist / multi-symbol alert** (one alert, many symbols) | ✅ (Ultimate) | ❌ | Alert condition evaluated over watchlist instruments from the quote book | M |
| 12 | Sync-options audit (symbol/timeframe/cursor/drawings across charts) | ✅ toggles per element | ◐ `ChartSyncSettings` + drawing Reach exist | Side-by-side audit vs TV; add missing toggles only | S–M |

## P2 — panels

| # | Pending item | TradingView | DegenView now | How we get it | Effort |
|---|---|---|---|---|---|
| 13 | **Screener panel** (crypto first, then stocks/India) | ✅ 7 screener types | ❌ (DexScreener is only a data source) | Free APIs: DexScreener, Binance public, CoinGecko; Indian screener from Dhan scrip master (after #29). Native egui panel like watchlist | M–L |
| 14 | **Heatmap panel** | ✅ crypto/stock treemap | ❌ | Squarified-treemap painter (public algorithm) + CoinGecko/Yahoo market-cap data; Dhan later | M |
| 15 | Hotlist (top gainers/losers) | ✅ | ❌ | Falls out of screener data (#13), no new source | S |
| 16 | News panel | ✅ headlines per symbol | ❌ | Free-tier news API, symbol-filtered (provider to pick; lowest priority) | M |
| 17 | Data Window parity | ✅ values at cursor bar | ◐ Table view exists | Audit vs TV data window (all series at cursor); extend table view if gaps | S–M |
| 18 | Earnings calendar | ✅ | ◐ fundamentals module/sibling repo exists (`degenview/fundamentals`) | Wire sibling repo's earnings/dividend data into calendar panel | M |

## P3 — indicators & patterns

| # | Pending item | TradingView | DegenView now | How we get it | Effort |
|---|---|---|---|---|---|
| 19 | **400+ built-in indicators** | ✅ 400+ | ◐ 4 native + 21 bundled Pine | **Rust `ta-lib` crate (BSD-3-Clause)** — pure-Rust TA-Lib port, 200+ indicators, cargo dependency (see `TV_DEGEN_COMPLETE_INVENTORY.md` §3 for the per-indicator map). LGPL Tulip avoided | M |
| 20 | Candlestick pattern recognition | ✅ built-in detector | ❌ | Same `ta-lib` crate: 61 CDL pattern functions ready-made | S (with #19) |
| 21 | Auto chart patterns (H&S, triangles, flags…) | ✅ | ❌ (manual pattern *drawings* exist) | Native swing-pivot detector on bars | M |
| 22 | Pivot family (Standard/Fibonacci/Camarilla/Demarck/Woodie, periods) | ✅ | ◐ one demo script | Bundled Pine ports (public formulas), like existing `bundled/*.pine` | S |
| 23 | Community Pine library (100k scripts) | ✅ 1-click | ❌ 21 bundled only | Importer for **licensed GitHub** Pine files (per-file licence check + attribution). Never scrape tradingview.com (ToS) | M |
| 24 | Indicator favorites/recents parity | ✅ | ◐ verify | Picker catalog audit; drawings already have favorites | S |

## P4 — data-heavy chart types

| # | Pending item | TradingView | DegenView now | How we get it | Effort |
|---|---|---|---|---|---|
| 25 | Second / tick / custom intervals | ✅ (Ultimate) | ❌ | Tick aggregator: build bars from trade streams — Binance aggTrades WS (free, now), Dhan WS ticks (later) | M–L |
| 26 | **Volume Footprint chart** | ✅ paid feature | ◐ Pine `request.footprint()` exists, no chart type | Port algorithms from **`marketcalls/openalgo-charts` (Apache-2.0)** to Rust; needs tick bid/ask classification (#2 + #25) | L |
| 27 | **TPO / Market Profile chart** | ✅ paid | ❌ (volume-profile *drawing* exists) | Same openalgo-charts port (TPO letters, POC, value area) | L |
| 28 | Session Volume Profile as chart type | ✅ | ◐ as drawing/indicator | Reuse existing `volume_profile.rs` math in the chart-type path | M |

## Markets — your original requirements (unchanged plan)

| # | Pending item | TradingView | DegenView now | How we get it | Effort |
|---|---|---|---|---|---|
| 29 | **Dhan equities & indices** (NSE/BSE, intraday) | ✅ | ◐ Yahoo `.NS`/`^NSEI` free today (poll only). **Dhan venue written** (`crates/market/src/dhan/`: klines windowed REST, quotes, scrip-master catalog search, options; `DataSource::Dhan` + grammar + Settings ▸ Market Data ▸ Dhan paste-client-id-and-token form, token in Keychain only) — **pending Windows compile** (`BUILD_WINDOWS.md`) | Same venue: WS v2 tick stream for the forming candle (#29b); verify BANKNIFTY security id 25 vs 10001 live; MCX evening-session schedule | M |
| 29b | **Live tick-true High/Low at any timeframe** (your strategy rule — see `LIVE_HL_ACCURACY.md`) | ✅ | ◐ BTC: ✅ already (WS klines, tick-true). India Yahoo: ⚠️ was broken (US-session grid) — **fix written this session** (India listing + 09:15-anchored Kolkata grid + NSE schedule), pending Windows compile. India live ticks: ❌ | Dhan WS v2 tick-by-tick feed (LTP+LTT) extending the forming candle by trade time (existing trade-socket path) + 5 s REST 1m repair; same for F&O premiums | M |
| 30 | **Indian F&O premiums** (futures + options OI) | ✅ | ◐ **Written with #29**: `OptionChains` on `/v2/optionchain` (+expirylist, 1 req/3 s paced) → per-strike premium + OI + IV%→fraction; futures/options candles via the same chart APIs (instrument from scrip master); no Greeks UI (your choice). Pending Windows compile | Verify chain field names live; chart a NIFTY option premium candle end-to-end | M |
| 31 | **BTC options** | ✅ Deribit/CME + Delta India | ◐ **Delta venue written** (`crates/market/src/delta/`: products cursor-walk, tickers chain join, `/v2/chart/history` premium candles 1m–1w, watchlist quotes; `DataSource::Delta`, picker Options tab + popular BTC, no key/login) — **pending Windows compile** (`BUILD_WINDOWS.md`) | Verify live: product/ticker field spellings, `BTCUSD` perpetual history symbol, tickers `symbols=` param. Deribit optional alternate later | M |
| 32 | Delta Exchange perps (your account, optional) | ✅ | ◐ BTC perps via Binance/Bybit/OKX already | Delta REST/WS venue module | M |
| 33 | Fundamentals (financials/earnings/dividends) | ✅ | ◐ sibling repo exists | Wire `degenview/fundamentals` data into the financials window | M |
| 34 | On-chain metrics | ✅ selected | ❌ | Free-tier on-chain APIs (optional, low priority) | M |

## Ship it privately (your privacy rule)

| # | Pending item | How we get it | Effort |
|---|---|---|---|
| 35 | Private fork hardening: updater/telemetry **off**, egress audit | Gate the update service; verify zero outbound calls except chosen providers (Dhan/Deribit/Delta/Binance…) | S–M |
| 36 | Windows release build from source | `BUILDING.md` flow on your laptop; unsigned-build SmartScreen note | S |
| 37 | User-docs PR for new features | PR to `degenview/docs` with own screenshots (per DegenView AGENTS) | S per feature |

## Explicitly NOT doing (decisions from our discussion)

- Cloud sync / mobile / web account, chat, community, publish-idea — **privacy by design**
- Email/SMS alerts — webhooks/desktop notifications already cover it
- Greeks UI — you chose **premium + OI only**
- Anything scraped from TradingView (proprietary Charting Library, script scraping) — licence/ToS
- Lock price-to-bar ratio — upstream deliberately absent (`docs/price-scale.md`); revisit only if you ask
