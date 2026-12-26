# Our Goal & Decisions — KaalBhav (DegenView India + BTC Options)

> Why this file exists: so you (the owner), and any AI assistant helping on
> this project, always know **what we decided** and **where we are going** —
> without re-asking or re-deciding old things. If a detail here conflicts
> with `PENDING_LIST.md`, trust `PENDING_LIST.md` for task status and this
> file for the decisions and the end goal.

---

## 1. The end goal

Build our own **TradingView alternative for an Indian trader**, running
locally on our own laptop:

- A fast desktop chart app with **Pine Script (v6)** running locally,
  drawings, labels/lines, alerts, bar replay, watchlists — the everyday
  charting features TradingView users expect, without a TradingView account.
- **Indian markets done correctly**: NSE/BSE stocks and indices charted on
  the real Indian session grid (09:15 IST anchor), with trustworthy
  intraday High/Low at any timeframe.
- **Indian F&O**: chart futures and **option premiums + Open Interest**
  strike-by-strike (NIFTY, BANKNIFTY, stocks).
- **Crypto**: BTC spot/perpetuals (Binance/Bybit/OKX, already free) **plus
  BTC options** — chain, premium/bid/ask, volume, OI, IV, and a premium
  candle chart for any contract.
- **Privacy-first**: local-first app. No account, no cloud sync, no data
  leaving the machine except to the data providers *we choose*.
  API keys stay in the OS keychain / out of the repo completely.

When finished, this replaces TradingView for our daily work: morning
India charts with correct H/L, opening an option strike to see its premium
chart + OI, and checking the BTC options chain — all in one private app.

## 2. Locked decisions (already made — don't re-decide)

| Topic | Decision | Why |
|---|---|---|
| Base app | **DegenView** (Rust, local Pine v6, GPL-3.0), *not* NautilusTrader | NautilusTrader is a trading engine with no charts/Pine/UI. DegenView is built as a TradingView replacement. (This GitHub repo was created inside a Nautilus workspace, which is why old Nautilus code is still in the root — ignore it, see `START_HERE.md`.) |
| Indian data | **Dhan** (owner's own account, free API) + free Yahoo `.NS`/`^NSEI` as fallback | Full NSE/BSE intraday + F&O coverage |
| Indian F&O depth | **Premium + OI only — no Greeks UI** | Owner's choice: simpler and enough for strike charts |
| BTC options source | **Delta Exchange India** (`api.india.delta.exchange`, public, no login/key) | Owner has a Delta account; public data needs no key. *Supersedes* the earlier Deribit idea — Deribit stays an optional alternate for later |
| BTC spot/perps | Binance / Bybit / OKX (already in DegenView, free) | No new work needed |
| Privacy / hosting | **Private first, open-source later** | Repo stays private while building; once the project is complete and verified, the owner will make it public/open-source. App-side: updater/telemetry off target, zero outbound calls except chosen providers |
| Secrets | **Never in the repo** | Dhan token only in OS keychain; Delta needs no key for market data |
| Style | Small, careful changes on top of upstream; keep upstream licence/notices | Easier to update from upstream DegenView later |

## 3. Explicitly NOT doing

- Cloud sync, mobile/web account, chat, community, "publish idea" — privacy by design
- Email/SMS alerts (webhooks/desktop notifications already cover it)
- Greeks UI (delta/theta/vega panels) — premium + OI only, per decision above
- Anything scraped from TradingView (proprietary Charting Library, script scraping) — licence/ToS
- Locking price-to-bar ratio (upstream deliberately absent; revisit only if owner asks)

## 4. What is already built (written, pending Windows compile)

All inside `degenview/`. Written without a Rust compiler available, so the
**immediate next step is compile + fix small errors on Windows**
(commands in `BUILD_WINDOWS.md`):

1. **P0 Labels/Lines** — axis-level labels/lines settings, painting, settings UI, i18n ×7
2. **India grid fix** — Asia/Kolkata 09:15-anchored buckets, NSE schedule, Yahoo India
   listings (`^NSEI`, `^NSEBANK`, `^BSESN`, `^INDIAVIX`); 1h bars now cut 09:15–10:15 IST
3. **Dhan provider** (`DataSource::Dhan`, `crates/market/src/dhan/`) — windowed REST
   candles, batched quotes, scrip-master search, option chains (3s-paced), Settings form
4. **Delta India BTC options** (`DataSource::Delta`, `crates/market/src/delta/`) —
   products cursor-walk → expiries, tickers chain join (premium/bid/ask/volume/OI/
   mark-IV/spot), `/v2/chart/history` premium candles (1m–1w), watchlist quotes
5. **Front-page cleanup** — this README/START_HERE structure so humans and AIs
   opening the repo link go straight to the `degenview/` project

## 5. Road to the end goal (next steps, in order)

| Step | What | Detail |
|---|---|---|
| 1 | **Compile on Windows + fix errors** | `cargo test -p degenview-market-core delta`, `-p degenview-market delta`, `cargo check` inside `degenview/` (`BUILD_WINDOWS.md`) |
| 2 | **Live-verify Dhan** | Field spellings, BANKNIFTY security id (25 vs 10001), chart a NIFTY option premium end-to-end |
| 3 | **Live-verify Delta BTC options** | Product/ticker fields, `BTCUSD` history symbol, tickers `symbols=` param; open picker → Options → `DELTA:` → BTC → a contract chart |
| 4 | **Dhan WS v2 tick stream (#29b)** | Live tick-true High/Low at any timeframe for India equities + F&O premiums (extends the forming candle by trade time) |
| 5 | **P1 everyday parity** | Presets, Go-to, per-chart timezone, alerts/sync polish (see `PENDING_LIST.md`) |
| 6 | **P2 panels, P3 indicators, P4 data-heavy types** | Screener/heatmap/news, ta-lib, tick/footprint — only as needed |
| 7 | **Privacy hardening + Windows release build** | Updater/telemetry off, egress audit, signed/unsigned release build from source |
| 8 | **Open source** | Owner makes this repo public once complete and verified |

Canonical task list with effort estimates: [`PENDING_LIST.md`](PENDING_LIST.md).

## 6. How to work on this (for any AI or contributor)

1. Read `START_HERE.md`, then `BUILD_WINDOWS.md`, then `PENDING_LIST.md`.
2. Work inside `degenview/`; always `cd degenview` before any `cargo` command.
3. Small changes, one error/fix at a time — no whole-file rewrites.
4. No secrets in commits, ever.
5. Keep this file updated when a decision changes (note the date and what changed).
