# Dropbox salvage audit — what's worth keeping (2026-12-26)

Two folders audited: `/111 - analyze-degen-view-app (1)` and `/222 - analyze-degen-view-app (1)`
(React/Vite/TS research apps, the earlier Claude analysis of DegenView).
Read/compared: `deltaAdapter.ts`, `options-adapter.mjs`, `optionProviders.ts`,
`marketSessions.ts`, `repoAudit.ts`, `docs/OPTIONS_DATA_SETUP.md`, `.env.example`.

## Verdict up front

Keep **facts/intelligence**, not code (React/Node can't port to egui/Rust anyway).
Copying TS→Rust line-by-line would be slower and less idiomatic than writing fresh
from these notes. Their India-options design (Upstox/Groww/Dhan chain) was never
completed — details below — so our Rust Dhan provider is *ahead* of it.
The one thing genuinely ahead of us: **Delta India BTC options, fully mapped.**

## 1. Delta India BTC options — fully worked out (salvage this)

`src/lib/deltaAdapter.ts` (222) + `server/options-adapter.mjs` (111).
Public REST, **no keys needed for market data** (`https://api.india.delta.exchange`):

| Need | Endpoint | Notes |
|---|---|---|
| Product master | `GET /v2/products?contract_types=call_options,put_options&states=live&page_size=1000` | cursor pagination via `meta.after`, safety cap 30 pages |
| Chain quotes | `GET /v2/tickers?contract_types=call_options,put_options&underlying_asset_symbols=BTC&expiry_date=DD-MM-YYYY` | expiry format `DD-MM-YYYY` (not ISO!) |
| Premium candles | `GET /v2/chart/history?symbol=C-BTC-…&resolution=1\|5\|15\|60\|240\|D\|W&from=&to=` | parallel arrays `t/o/h/l/c/v`, `s:"ok"`; intraday lookback 7d, longer 180d |

- Product symbol format: `C-BTC-<strike>-<DDMMYY>` / `P-BTC-…` (regex `^[CP]-BTC-\d+(\.\d+)?-\d{6}$`).
- Product fields: `id, symbol, contract_type, strike_price, settlement_time, state, tick_size, contract_value, underlying_asset.symbol`.
- Ticker fields: `product_id, symbol, close, spot_price, quotes.{best_bid,best_ask,mark_iv,bid_iv,ask_iv}, greeks.{delta,theta,gamma,vega,spot}, volume, oi_contracts, oi, timestamp`.
- IV is a fraction (0.52), unlike Dhan's percent — **no ÷100** for Delta.
- Join tickers↔products by symbol (fallback product_id); drop rows missing either.
- Freshness: quote age computed from ticker `timestamp`; STALE/PARTIAL states.
- Throttle: ≥900 ms between calls; backoff 15 s on rate-limit.
This supersedes the old Deribit (#31) plan for BTC options — Delta needs no account.
(Rust port = fresh venue crate modelled on `dhan/` once P0 compiles.)

## 2. Their India-options design — was never finished (we're ahead)

- `options-adapter.mjs`: Dhan chain route returns **501 NOT_IMPLEMENTED** ("requires
  Dhan optionchain mapping at deploy time"); Dhan expiries implemented via
  `/v2/optionchain/expirylist` with hard-coded NIFTY=13/BANKNIFTY=25 (matches ours).
- Groww route guesses endpoints (`/v1/option-chain/exchange/NSE/underlying/…`);
  unverified, treat as unproven.
- `optionProviders.ts`: provider fall-through server→Delta→SIM; SIM data must never
  render silently (explicit sandbox only) — a good principle, already ours via
  `MissingKey`/explicit states.
- Premium-candle route in adapter: 501 stub (mapping unverified) — our Dhan
  contract-candle path (scrip-master resolve) is ahead of this.

## 3. Session/H-L logic — confirms our India fix

`marketSessions.ts`: IST = UTC+5:30, NSE 09:15–15:30 Mon–Fri, session H/L and
previous-session close derived by IST-day bucketing; explicit null instead of
mislabeling when no prior session exists. Same conclusions as our `zoned.rs` +
schedule fix — independent confirmation, nothing to port.

## 4. Upstream intel from `repoAudit.ts` (verified Dec 2026)

- Maintainer: Nico Oelgart (@nicoSWD), `degen@nico.es`; app id `es.nico.degenview`.
- Companion repos worth watching: **`degenview/brokers`** (live-trading broker trait
  & adapters + mock exchange), **`degenview/fundamentals`** (SEC EDGAR corporate
  events, Alpaca fundamentals), `degenview/docs`, `degenview/web`.
  Our fork has none of these integrated — candidates for P2/P3 scoping, not urgent.
- License matrix confirms our GPL-3.0-only handling; snapshots server is AGPL-3.0
  (network copyleft) — do not touch without care.

## 5. Not salvageable / skip

- React/TS UI, SIM engine, WealthyPob indicator port (Pine `wealthyPob.ts` 45K +
  source 61K — only if user specifically wants that indicator; otherwise skip).
- `providers.ts` (29K, Yahoo/market catalog heuristics) — DegenView's own catalog is
  richer; the Yahoo-options warning ("don't use Yahoo options endpoints") matches
  upstream reality.
- Order-routing stubs (403 TRADING_DISABLED) — principle noted, no code needed.

## Files kept locally (read-only reference)

`dropbox/` in repo root: `options-adapter.mjs`, `deltaAdapter.ts`,
`optionProviders.ts`, `marketSessions.ts`, `repoAudit.ts`, `OPTIONS_DATA_SETUP.md`,
`.env.example`. Not compiled, not part of the build.

## Status update — Delta implemented in Rust

The Delta BTC-options venue above is now written into the Rust app
(`crates/market/src/delta/`, `DataSource::Delta`, picker Options tab with popular BTC,
premium candles 1m–1w, watchlist quotes, `Pace::Delta` 900ms). No login/keys — market data
only, exactly as salvaged. Uncompiled in the sandbox; Windows verification steps are in
BUILD_WINDOWS.md ("Delta India BTC options" section).
