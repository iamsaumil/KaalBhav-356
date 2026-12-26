# TradingView vs DegenView — Full Gap Analysis & Import Plan

> **Your screenshot issue first:** On TradingView (your screenshot), the right price axis shows
> **"High 51,085.80"** and **"Low 42,455.93"** pills — the highest/lowest price in the *visible*
> chart range, drawn on the axis while you pan/zoom. In DegenView this exists **only on the
> High-Low Bars chart type** (`crates/bars/src/kind.rs:457` — "High-Low bars only: label the
> highest high and lowest low on screen"), not on Candles. Fix = lift those labels to the price
> axis for **all** chart types. Small, native Rust change — UI Sprint #1, item 1.

**Status legend:** ✅ already in DegenView · ◐ partial · ❌ missing
**Effort:** S = days, M = 1–3 weeks, L = 1–2 months (estimate, solo pace on Windows build)

---

## 1. Charting core & UI

| # | Feature | TradingView | DegenView | Status | Where to get it / how |
|---|---|---|---|---|---|
| 1 | **Visible-range High/Low axis labels** | ✅ on every chart | ◐ only on High-Low Bars type | ❌→fix | **Native fix** in DegenView's own price-scale renderer (`kind.rs:457` logic, applied to Candles etc.). Reference: `tradingview/lightweight-charts` (Apache-2.0) price-scale plugin examples for label styling |
| 2 | OHLC legend (top-left), last-price countdown, volume | ✅ | ✅ | ✅ | — |
| 3 | Crosshair + OHLC snap on hover | ✅ | ✅ (Ctrl/Cmd snaps to candle OHLC) | ✅ | — |
| 4 | Zoom/pan/magnet/log & % scale, auto-scale | ✅ | ✅ | ✅ | — |
| 5 | Multi-chart layouts, saved layouts, templates | 16/tab | ✅ grids + tabs | ✅ | — |
| 6 | Symbol/timeframe/drawing **sync across charts** | ✅ | ◐ colour-linked tabs | ◐ | Native extension when we touch layout code (M) |
| 7 | Compare symbols (% / log) | ✅ | ✅ | ✅ | — |
| 8 | **Custom spreads / formulas** (e.g. `BTCUSDT / ETHUSDT`, ratio charts) | ✅ math formulas | ❌ Compare is %/log only | ❌ | **Native**: expression evaluator over the bars layer (M). No external lib needed |
| 9 | Bar replay | 9 speeds, synced multi-chart replay | ✅ 0.5x/1x/2x/5x/10x | ◐ | Native tweak: add speeds + multi-chart sync (S–M) |
| 10 | Screenshot/share chart image | ✅ | ✅ Screenshot Studio | ✅ | — |
| 11 | Keyboard shortcuts, command search (Ctrl+K) | ✅ | ✅ | ✅ | — |
| 12 | Cloud layouts/alerts sync, mobile & web apps | ✅ everywhere | ❌ desktop-only, local-only | ❌ **by design** | Skip (your privacy rule). Optional later: web companion via `lightweight-charts` (Apache-2.0) |

## 2. Chart types (TradingView has 21, DegenView has 18)

| # | Chart type | TV | DegenView | Status | Where to get it |
|---|---|---|---|---|---|
| 13 | Candles, Hollow Candles, Volume Candles, OHLC Bars, **High-Low Bars**, Heikin Ashi | ✅ | ✅ all six | ✅ | — |
| 14 | Renko, Kagi, Line Break, Point & Figure, Range | ✅ | ✅ all five | ✅ | — |
| 15 | Line, Line w/ markers, Step Line, Area, HLC Area, Baseline, Columns | ✅ | ✅ all seven | ✅ | — |
| 16 | **Volume Footprint** chart | ✅ (paid) | ◐ Pine `request.footprint()` exists, no chart type | ❌ | **Port from `marketcalls/openalgo-charts`** (Apache-2.0, JS/canvas — has Footprint + order-flow); needs tick-by-tick trades classified bid/ask. Binance aggTrades (free) for BTC; Dhan WS ticks later (L) |
| 17 | **TPO / Market Profile** chart | ✅ (paid) | ❌ (has Volume Profile *indicator* only) | ❌ | Same source: openalgo-charts implements TPO letters/POC/value-area (Apache-2.0); port algorithm to Rust (L) |
| 18 | **Session Volume Profile** as chart type | ✅ | ◐ as indicator | ◐ | Reuse existing `crates/bars/src/volume_profile.rs` (M) |
| 19 | **Second intervals (1s/5s/15s), tick & custom intervals** | ✅ Ultimate | ❌ none found in code | ❌ | **Native tick aggregator**: build bars from trade stream (Binance trades WS free; Dhan WS later) (M–L) |
| 20 | Range bars (fixed price-range) | ✅ | ✅ `Range` type | ✅ | — |

## 3. Indicators, strategies, drawings

| # | Feature | TV | DegenView | Status | Where to get it |
|---|---|---|---|---|---|
| 21 | Built-in indicators | 400+ | 25+ built-in, unlimited via Pine | ◐ | **Rust `ta-lib` crate (BSD-3-Clause)** — official pure-Rust TA-Lib port, 200+ indicators, drops in as cargo dependency; or ship them as bundled Pine scripts (S–M) |
| 22 | Pine Script v6 (run locally) | ✅ cloud | ✅ local engine, debugger, profiler | ✅ | — |
| 23 | Community script library (100k+ scripts, 1-click add) | ✅ | ❌ 20 bundled only | ❌ | **Public GitHub Pine collections** (each file keeps its author's licence — import with attribution; *never* scrape TradingView's site, that's against their terms). Add "import .pine folder" to Pine Studio (M) |
| 24 | Strategy Tester / backtest | ✅ | ✅ up to 99,000 bars, TV-faithful fills | ✅ | — |
| 25 | Drawing tools | 90–110 | 80+ (lines, channels, Fib, Gann, Elliott, patterns…) | ◐ | Per-tool audit during coding; add missing ones natively (S each) |
| 26 | **Auto pattern recognition** (chart + candlestick patterns) | ✅ built-in detector | ❌ none | ❌ | **`ta-lib` crate (BSD-3)**: 61 candlestick (CDL) patterns ready-made. Chart patterns (H&S, triangles…) = native code on swing pivots (M) |
| 27 | Volume profile, anchored VWAP, depth ladder/DOM | ✅ | ✅ all present | ✅ | — |

## 4. Panels: screener, heatmap, alerts, watchlists

| # | Feature | TV | DegenView | Status | Where to get it |
|---|---|---|---|---|---|
| 28 | **Screeners** (stocks, crypto, forex, ETF, CEX, DEX, Pine) | ✅ 7 types | ❌ (DexScreener is only a data source) | ❌ | Data APIs already free: **DexScreener API**, CoinGecko, Binance public API; Indian screener from **Dhan scrip master**. Panel UI native in egui; study `openalgo-charts` (Apache-2.0) widget patterns (M–L) |
| 29 | **Heatmaps** (crypto/stocks by market cap) | ✅ | ❌ | ❌ | Squarified treemap algorithm (public) drawn with DegenView's painter; data: CoinGecko/Yahoo/Dhan (M) |
| 30 | Watchlists | ✅ | ✅ | ✅ | — |
| 31 | Price alerts, indicator/Pine alerts, webhooks, desktop notifications | ✅ | ✅ all | ✅ | — |
| 32 | **Alerts on drawing tools** (cross my trendline) | ✅ | ❌ | ❌ | Native: reuse alert engine + line-cross check on drawings (M) |
| 33 | **Multi-symbol / watchlist alert** (one alert, many symbols) | ✅ Ultimate | ❌ | ❌ | Native on top of #32 alert engine (M) |
| 34 | Email / SMS alerts | ✅ | ❌ (desktop + webhook only) | ◐ | Optional: webhook→Telegram/Discord/Telegram-bot patterns on GitHub; SMTP crate (S) — likely skip, webhook covers it |

## 5. Markets & data (your original requirements)

| # | Feature | TV | DegenView | Status | Where to get it |
|---|---|---|---|---|---|
| 35 | BTC spot + **BTC perpetual futures** | ✅ | ✅ Binance/Bybit/OKX/Bitget/BingX `BTCUSDT.P` | ✅ | — |
| 36 | **BTC options** | ✅ Deribit/CME | ❌ | ❌ | **Deribit public API** (no key) + existing `OptionChains` trait (`crates/market/src/venue/options.rs`) (M) |
| 37 | Indian stocks/indices (NSE/BSE) | ✅ | ◐ Yahoo `.NS`/`^NSEI` only | ◐ | **Dhan source** (your account) — `vci` module is the template (M) |
| 38 | **Indian F&O premiums** (futures + options OI) | ✅ | ❌ | ❌ | **Dhan** `/v2/optionchain` + implement `OptionChains` like `alpaca/options.rs` (M) |
| 39 | Options strategy builder, P&L/Greeks profile charts | ✅ Ultimate | ❌ chain trait only | ❌ | Your decision: **premium + OI only** → skip Greeks UI (later optional: Black–Scholes port, e.g. `py_vollib` algorithm) |
| 40 | US stocks/forex/metals/crypto majors | ✅ | ✅ 35 sources | ✅ | — |
| 41 | Economic calendar on chart | ✅ | ✅ (`crates/calendar`) | ✅ | — |
| 42 | Fundamentals / earnings / dividends | ✅ | ◐ (`degenview/fundamentals` exists in org) | ◐ | Wire that existing sibling repo's data (M) |
| 43 | On-chain crypto metrics | ✅ selected | ❌ | ❌ | Free-tier on-chain APIs (GitHub examplesgalore); low priority |
| 44 | Paper trading panel | ✅ | ✅ (market/limit/stop on chart) | ✅ | — |
| 45 | Live broker trading panel | ✅ many brokers | ◐ IBKR/OKX connections exist | ◐ | Add brokers natively as needed (you: Dhan/Delta later) |
| 46 | MCP server for AI tools | ❌ | ✅ bonus | ✅ | — (DegenView ahead of TV here) |

## 6. Import rules (licences) — read this before we copy anything

DegenView is **GPL-3.0-only**. Anything we merge must be GPL-compatible:

| Source | Licence | Can we use? |
|---|---|---|
| `tradingview/lightweight-charts` (GitHub) | Apache-2.0 | ✅ Port logic / use as future web companion |
| `marketcalls/openalgo-charts` (GitHub) | Apache-2.0 | ✅ Port footprint/TPO/VP algorithms to Rust (keep attribution) |
| Rust `ta-lib` crate | BSD-3-Clause | ✅ Direct cargo dependency (indicators + 61 candle patterns) |
| Rust `ta-indicators` crate | MIT + BSD-3 | ✅ Alternative |
| Public Pine scripts on GitHub | varies per file | ✅ Only files whose licence allows it; keep header attribution |
| DexScreener / CoinGecko / Binance / Deribit / Dhan APIs | free/public terms | ✅ Data only, no code copied |
| Tulip Indicators (C) | LGPL | ⚠️ Avoid — prefer BSD/MIT Rust crates |
| TradingView **Charting Library** (the full TV widget) | Proprietary, non-redistributable | ❌ Never |
| Scripts scraped from tradingview.com | TV Terms forbid | ❌ Never |

## 7. Proposed order of work (UI & existing features first, as you asked)

**UI Sprint 1 — chart parity quick wins (native Rust, no new data):**
1. High/Low visible-range pills on all chart types ← your screenshot issue
2. Replay: extra speeds to match TV's 9
3. Drawing-alert + watchlist-alert (#32, #33)
4. Pattern recognition indicator from `ta-lib` crate (#26)
5. Custom spreads/formulas in Compare (#8)

**UI Sprint 2 — new panels:**
6. Screener panel — crypto first (DexScreener/Binance), Indian after Dhan (#28)
7. Heatmap panel (#29)

**Data-heavy (after tick aggregation exists):**
8. Second/tick intervals (#19) → then 9. Footprint + TPO chart types ported from openalgo-charts (#16, #17)

**Markets (already planned, unchanged):**
10. Dhan equities/indices → 11. Dhan F&O premiums (premium+OI) → 12. Deribit BTC options → 13. Delta Exchange perps (optional)

**Not doing:** cloud sync/mobile (privacy), email/SMS alerts (webhook covers), Greeks UI (your choice), anything scraped from TradingView.

---

*Evidence: DegenView code inspected at `crates/bars/src/kind.rs` (18 chart types, High-Low label comment),
`crates/bars/src/volume_profile.rs`, `crates/pine` footprint registry, `crates/market/src/venue/options.rs`,
CHANGELOG (Strategy Tester, economic calendar); TradingView feature list from tradingview.com/features and
chart-type docs; GitHub sources verified via search (openalgo-charts, lightweight-charts, ta-lib crate).*
