# Build & verify on your Windows laptop (P0: Labels & Lines)

The Rust change is already written in the `degenview/` folder in this workspace
(28 files touched, see the HTML demo `degenview-labels-demo.html` for what to look for).
This sandbox has no Rust toolchain and cannot reach crates.io, so the compile/test gate
runs on your machine:

## 1. Prerequisites (once)
- **Rust stable (MSVC)** via rustup from `rustup.rs` (default options are fine).
- **Visual Studio Build Tools** with “Desktop development with C++” (MSVC compiler + Windows SDK).
- Restart the terminal after installing.

## 2. Open the project
Open the `degenview` folder (the one containing `Cargo.toml` and `AGENTS.md`) in a terminal:

```powershell
cargo check
cargo test -p degenview --lib axis_levels
cargo test -p degenview --lib context
```

- `cargo check` = compiler verdict on the whole change.
- The two test filters cover the new pure logic (`visible_high_low`,
  `previous_day_close`) and the price-axis menu/toggles.
- If anything is red, paste the error output back into the chat — fixes will be made here.

## 3. Run and verify (12-second checklist)
```powershell
cargo run
```
On a BTC chart (e.g. `BINANCE:BTCUSDT`):
1. **Right-click the price axis** (right edge) → **Labels** and **Lines** submenus.
   High and low labels/lines are ON by default — the High/Low pills from your
   TradingView screenshot should now appear on Candles.
2. Toggle **Symbol name label** → name row appears inside the last-price tag.
3. Toggle **Previous day close label/line** → tag appears at yesterday's close.
4. Toggle **Indicator value labels** with EMA on → EMA tag on the axis.
5. Switch **Regular → Percent → Logarithmic** → tags follow the scale.
6. Pan/zoom → High/Low pills follow the visible range (they name what's on screen).
7. **Settings ▸ Appearance ▸ Scales** — same switches live there.
8. Bid/Ask toggles exist but stay empty for now: no venue gives charts a bid/ask
   yet (that's package P0b, next).

## 4. Notes
- All of this is per-chart and saved with layouts/templates, like TradingView's.
- Text goes through the app's `tr!` system with translations in all 7 catalogs
  (de/es/hi/pl/ru/zh/zh-Hant) — already added in this change.
- Privacy: local-first as before, no account. Updater/telemetry shutoff for the
  private fork comes with the packaging step before daily use.

## India grid fix (second change this session, in `degenview/`)

Yahoo Indian symbols (`.NS` / `.BO` shares, `^NSEI`, `^NSEBANK`, `^BSESN`, `^INDIAVIX`) previously had no listing, so intraday candles were cut on the US session grid. The fix adds the India listing on an Asia/Kolkata grid whose intraday buckets count from the 09:15 open. If `cargo check` above already passed, also run:

```
cargo test -p degenview-market-core --lib yahoo_listing
cargo test -p degenview-market-core --lib zoned
cargo test -p degenview --lib session_stats
```

Verify in the app (market hours): `^NSEI` and `RELIANCE.NS` at 15m and 1h — first 1h candle reads 09:15–10:15 IST and matches TradingView/Dhan High/Low for that candle. See `LIVE_HL_ACCURACY.md`. Paste any compiler errors back here.


## Dhan provider (Settings ▸ Market Data ▸ Dhan) — added this session, uncompiled

New `DataSource::Dhan` + `crates/market/src/dhan/` venue (modelled on `vci`): windowed intraday/daily
REST candles (1/5/15/25/60m natives on the Kolkata 09:15 grid), batched market quotes, scrip-master
search (public CSV, works before any login), option chains (expirylist + chain, 3s-paced), and the
Settings paste-form for client id + access token (Keychain only). Run:

```powershell
cargo test -p degenview-market-core dhan
cargo test -p degenview-market dhan
cargo test -p degenview-market venue::tests
cargo check            # whole workspace; paste any errors back
```

Then in the app during market hours: Settings ▸ Market Data ▸ Dhan → paste Client ID + Access Token
(web.dhan.co → My Profile → Trading & Data APIs; tokens expire daily, needs an active Data API
subscription) → Test Connection. Search `RELIANCE` and `NIFTY`, open 15m/1h charts, and compare
High/Low against TradingView/Dhan. If Dhan answers a refusal, note its words — field names in
`wire.rs` may need one live correction round. Also verify: BANKNIFTY id (assumed 25, rival claim
10001), marketfeed/quote + optionchain field spellings, first-candle stamps near 09:15.

Options-chain audit fixes (same round): Dhan joins `lists_options()` so the picker Options tab
offers it; its popular underlyings are NIFTY/BANKNIFTY/RELIANCE/HDFCBANK/INFY/TCS by security id;
a contract picked by its trading symbol (e.g. `NIFTY26DEC2524500CE`) resolves through the scrip
master to its candles; a missing Dhan login says to paste the token in Settings ▸ Market Data ▸ Dhan.
In the app: symbol picker → Options tab → name the venue `DHAN:` (or open the picker on a Dhan
NIFTY chart) → pick NIFTY → chain with premium/bid/ask/volume/OI per strike → click a contract for
its premium chart. `cargo test -p degenview-market dhan` covers the trading-symbol resolution.

## Delta India BTC options (public, no key) — added after Dhan, uncompiled

New `DataSource::Delta` + `crates/market/src/delta/` venue (modelled on `dhan`, from the
Dropbox salvage mapping — see SALVAGE_FINDINGS.md §1): `/v2/products` cursor-walk (live BTC
calls/puts, 1000/page) → expiries; `/v2/tickers` per expiry joined by product id → OptionChain
(premium, bid/ask, volume, OI, mark-IV, spot); `/v2/chart/history` premium candles for any
contract (`C-BTC-85000-251226`, resolutions 1/5/15/60/240/D/W); watchlist quotes via tickers
`symbols=`. Every request rides `Pace::Delta` (900 ms spacing). No credentials anywhere: there
is no Settings form because there is nothing to paste. Run:

```powershell
cargo test -p degenview-market-core delta
cargo test -p degenview-market delta
cargo test -p degenview-market venue::tests
cargo check            # whole workspace; paste any errors back
```

Then in the app: symbol picker → Options tab → venue `DELTA:` → BTC (or search `BTC` / a
contract symbol) → chain by expiry → click any strike's call/put for its premium chart;
check the 15m/1h/1d candles against Delta's own app. Live-verify and note corrections:
product fields (`settlement_time`, `strike_price`), ticker fields (`oi_contracts` vs `oi`,
`quotes.mark_iv` fraction vs percent), the `BTCUSD` perpetual history symbol used for the
`BTC` underlying chart, and the tickers `symbols=` parameter for watchlist quotes.
