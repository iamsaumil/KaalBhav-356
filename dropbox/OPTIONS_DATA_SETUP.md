# Options Data, Yahoo Chart Data & Price Scale — Setup Guide

## Two separate features

1. **Price-scale settings** (right axis): Auto, Regular/Percent/Log, Labels,
   Lines, countdown. Display-only; they never create an options chain.
2. **Options chain** (Options panel): provider-backed expiries, strikes,
   calls/puts, quotes, OI, IV, Greeks. Requires a market-data provider.

## Current wiring in this repo

- Chart engine: **custom canvas** (`src/components/ChartCanvas.tsx`). There is
  no `lightweight-charts` dependency in `package.json`; the price-axis zone
  fix lives in the custom canvas handlers and is preserved, not replaced.
- Options chain: `src/components/OptionsPanel.tsx` → `src/lib/optionProviders.ts`
  → same-origin `/api/options/*` → `server/options-adapter.mjs` → Upstox/Dhan,
  or Delta India public endpoints for BTC.
- Yahoo is used **only** as a delayed/experimental underlying-OHLC source
  (`fetchYahooUnderlyingCandles`). Yahoo options endpoints are deprecated
  no-ops and are never used for chains or executable prices.

## Connect data (Settings → Data & Broker Connections)

1. Start the adapter: `node server/options-adapter.mjs` (see `server/.env.example`).
2. Proxy `/api` to it in dev; same-origin reverse proxy in production.
3. Groww: create the API token at groww.in/trade-api, set `GROWW_ACCESS_TOKEN`
   on the server, then use **Test connection**. Reconnect when the token expires.
4. Delta India: public BTC options need no account key. Account/order features
   additionally require key + secret + permissions, server-side only.
5. Dhan: set `DHAN_CLIENT_ID` + `DHAN_ACCESS_TOKEN` server-side; the adapter
   honors the documented ~1 request / 3s option-chain throttle.

## Validation checklist (before calling anything live)

- Expiry/strike/side/lot/tick/contract ID match the provider response.
- Compare underlying + sample option quotes during market hours; record
  timestamps and live vs delayed status.
- CE and PE each load that contract's premium candles, never underlying candles.
- Empty expiry, expired contract, missing Greeks, closed market, stale socket,
  token expiry, 429, and provider errors all show honest non-live states.
- Every Labels/Lines toggle has a visible chart effect across symbols/timeframes.
- Wealthy POB math unchanged; backtest fee remains 0.10%/side (see
  `scripts/verify-production.mjs`).
