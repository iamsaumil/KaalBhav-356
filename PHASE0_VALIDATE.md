# Phase 0 — Validate DegenView on your Windows PC

Goal: confirm the "TradingView pain" is gone and that Pine + BTC + Indian tickers work
*before* we write any Indian-market code. No coding needed — just install and click.

## 1. Download (latest: v0.6.0-rc.61)
- Installer (recommended):  
  `https://github.com/degenview/degenview/releases/download/v0.6.0-rc.61/DegenView-v0.6.0-rc.61-windows-x64-setup.exe`
- Or portable (no install): the `…-windows-x64.zip` from the same release page.
- Windows SmartScreen will flag the unsigned exe — click **More info → Run anyway**.

## 2. First run
- Launch DegenView. **No account, no login.** This alone confirms your "re-login every 3 min" pain is gone.
- (Privacy note: the prebuilt binary may check for updates. For now just validate features;
  we disable the updater entirely in our private fork during Phase 4.)

## 3. Test Pine Script (your #1 requirement)
- Open a chart → add indicator → **Pine Studio** (or press `Ctrl/Cmd+K` and search "Pine").
- Load a bundled script (MACD / RSI / VWAP / Ichimoku) or paste a simple v6 script, e.g.:
  ```pine
  //@version=6
  indicator("My EMA", overlay=true)
  plot(ta.ema(close, 21), color=color.orange)
  ```
- Confirm it **compiles and plots live** with no upload/account. ✅ = Pine works locally.

## 4. Test BTC + BTC F&O (already built in)
- Symbol search (`Ctrl/Cmd+K`):
  - `BINANCE:BTCUSDT` → spot chart (history + live).
  - `BINANCE:BTCUSDT.P` → **perpetual futures** (separate history + live candles). ✅

## 5. Test Indian stocks & indices (via Yahoo — free, already in DegenView)
- `YAHOO:RELIANCE.NS` (NSE equities)
- `YAHOO:^NSEI` (Nifty 50)
- `YAHOO:^BSESN` (Sensex)
- `YAHOO:^NSEBANK` (Bank Nifty)
- Confirm candles load. ⚠️ Yahoo Indian data is usually **daily / limited intraday** —
  that's why Phase 1 adds the **Dhan** source for full coverage + intraday.

## 6. Report back (copy/paste)
- [ ] Pine script compiled & plotted? (yes / error text)
- [ ] `BINANCE:BTCUSDT` + `BINANCE:BTCUSDT.P` load with live + history?
- [ ] `YAHOO:RELIANCE.NS` / `YAHOO:^NSEI` load?
- [ ] App stays open with no forced login/ads?
- [ ] Windows version & edition (e.g. Win11 24H2 x64)?
- [ ] Any error messages?

Once you confirm, I start **Phase 1: the Dhan source** (equities + indices + F&O premiums).
