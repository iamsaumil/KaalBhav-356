# Live & accurate candle High/Low — the rule for a high/low-based strategy

**Requirement (locked):** whatever the data source (Dhan or anything else), the High/Low of the
candle must be **live and tick-accurate for whichever timeframe is chosen**, because the
strategy calculates from the High/Low of any timeframe's candle. One candle series feeds the
chart, the axis High/Low labels (P0), Pine scripts and alerts — they can never disagree.

## How DegenView calculates candle High/Low today (verified in code)

- **Any timeframe folds from base candles.** A target timeframe is served by folding the finest
  base candles the source has (`FoldPlan`, `crates/market-core/src/market/bucket/`): bucket
  High = max of base highs, Low = min of base lows, Open = first base open, Close = last base
  close (`Kline::absorb`). Folding 1m → 15m → 1h is therefore exact at every timeframe, as long
  as the base candles and the bucket cut (grid) are right.
- **WebSocket kline sources (Binance, Bybit, OKX, Kraken, … BTC spot + perps): tick-true.**
  The exchange streams running-total klines per base bar; `LiveFold` rebuilds the forming
  bucket from the latest state of each base bar plus the candle REST already gave, so the
  forming candle's High/Low is true before it closes. A REST refresh every 5 s (15 s for
  rate-limited sources) replaces the forming candle with the server's own account, merged bar
  by bar — nothing double-counted, socket misses repaired.
- **Trade-tick sources (stock sockets):** every trade price extends the forming candle —
  High = max(High, price), Low = min(Low, price), Close = price — bucketed by trade time.
  A broken connection marks the chart with a gap; it refetches before its candles are trusted.
- **Poll-only sources (Yahoo today):** the returned candles are aggregated by Yahoo's servers,
  so a fetched candle's High/Low is true; the cost is latency — up to one poll cycle (5 s)
  plus the publisher's own delay. (Some Yahoo indices are measured in the code at
  901–912 s late; the Indian indices' delay is unmeasured — verify on the laptop, checklist
  below.)

## India: the grid bug found, and the fix written this session

Until this fix, Indian symbols on Yahoo (`.NS`, `.BO`, `^NSEI`, …) had **no listing row**, so
their grid fell back to the US session: intraday buckets anchored at 09:30 New York and kept
only inside US hours. Daily bars worked; intraday Indian candles were filtered out or cut on
the wrong clock — unusable for a High/Low strategy.

Fix (written, needs the Windows compile gate in `BUILD_WINDOWS.md`):

- `yahoo_listing`: an INDIA listing for `.NS`/`.BO` shares and for `^NSEI`, `^NSEBANK`,
  `^BSESN`, `^INDIAVIX` — INR, sessions Mon–Fri 09:15–15:30 IST (`schedule::NSE`).
- `bucket::zoned`: `INDIA_ZONE` (Asia/Kolkata, UTC+5:30) whose intraday buckets count from
  the **09:15 open** (`session_open_ms`), so 30m runs 09:15–09:45, 1h 09:15–10:15, 45m
  09:15–10:00, 2h 09:15–11:15 — exactly as the exchanges and TradingView cut them.
  Every timeframe your strategy might pick folds exactly from the 1m/5m/15m/30m Yahoo natives.

Yahoo-path limits that remain: poll-only latency (no tick stream), no F&O contracts,
1m history ≈ 30 days, and no bar-countdown label for India yet.

## Dhan design (next package — accuracy first)

Researched against Dhan's official docs (2026-12-26):

- **Base candles:** Dhan intraday REST gives **1, 5, 15, 25, 60-minute** OHLCV+OI candles for
  the last 5 years (90 days per request), server-aggregated from exchange ticks
  ([docs.dhanhq.co](https://docs.dhanhq.co/api/v2/historical-data/get-intraday-historical)).
  Dhan's own support answer recommends fetching 1-minute data and converting to any timeframe
  ([dhan.freshdesk.com](https://dhan.freshdesk.com/support/solutions/articles/82000891165-what-timeframe-data-can-i-get-from-historical-data-apis/)) —
  which is exactly the `FoldPlan` fold above. Plan: natives `[1m, 5m, 15m, 25m, 60m, 1D]`
  on the new Kolkata 09:15-anchored grid, on the existing `vci` venue template.
- **Live ticks:** Dhan's WebSocket v2 feed is **tick-by-tick**: Ticker packets carry LTP +
  last-trade time (epoch), Quote adds day OHLC/volume/OI, Full adds 5-level depth (bid/ask)
  and OI day high/low ([docs.dhanhq.co](https://dhanhq.co/docs/v2/live-market-feed/)).
  Each tick extends the forming candle by trade time — the same code path as the existing
  trade-socket sources — so the **forming candle's High/Low is tick-updated instantly at any
  timeframe**, and the 5 s REST 1m poll repairs any tick missed during a reconnect (gap →
  refetch rule). Closed candles are always the server's true account.
- **F&O premiums** ride the same path (option/future security IDs from Dhan's security
  master; the intraday API returns OI per candle): premium High/Low tick-true likewise.
  Premium + OI only, no Greeks UI (locked decision).
- **Token:** your Dhan access token lives only in the local OS keychain/config — never in the
  repo, logs or sync. A Data API subscription on your account is required (Dhan docs).

## Verify on the laptop (after `cargo check` passes)

1. Market hours: open `^NSEI` and `RELIANCE.NS` on Yahoo at 15m and 1h. First 1h candle must
   read **09:15–10:15 IST**; its High/Low must match TradingView/Dhan for the same candle.
2. `BTCUSDT` (Binance) at 1m/15m/1h: forming-candle High/Low vs the Binance app — must match.
3. Kill the network for ~30 s during market hours, reconnect: the gap refetch must restore the
   true High/Low (no invented range, no missing spike).
4. Note Yahoo's Indian delay: compare the forming candle's close/time with the Dhan app —
   write the observed delay here so the Yahoo path's honesty is measured, not guessed.
