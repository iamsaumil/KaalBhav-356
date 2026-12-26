# Plan: A TradingView alternative with Pine + Indian markets + F&O + BTC

> **Base repo decision: `degenview/degenview` (NOT this `nautilus_trader` repo).**
> NautilusTrader is a backtest/live *trading engine* with no charting, no Pine, no UI. DegenView
> is a purpose-built TradingView replacement (Rust desktop app, local Pine v6 engine, drawing
> tools, alerts, bar replay, 35 data sources, GPL-3.0, runs fully offline/local).

---

## 0. Your answers → locked-in decisions

| Question | Your answer | Consequence |
|---|---|---|
| Indian data provider | **Dhan** (you have an account) | Add a `Dhan` source: NSE/BSE equities, indices, **F&O options chain + OI + premium** via Dhan HQ API |
| F&O depth | **Premium + OI only** (no Greeks) | Simpler: chart each strike's last price + open interest. No delta/IV work |
| Hosting / privacy | **Private fork, privacy-first** | Fork DegenView privately; keep its local-first model and **disable updater/telemetry** so nothing leaves your machine |
| BTC options | **Add BTC options (Deribit)** | Deribit public options chain (no key) for BTC options; you also have **Delta Exchange** for BTC perps+futures |

---

## 1. Must-have features → status

| Need | Status on DegenView | Work |
|---|---|---|
| Run Pine code easily & smoothly | ✅ Local Pine v6 engine (live preview, AI assistant) | none |
| All TV features (charts, drawings, alerts, replay, watchlists, compare) | ✅ Built in | none |
| Indian stocks & indices | ◐ Free today via **Yahoo** (`.NS`/`^NSEI`/`^BSESN`) | Add **Dhan** source for full coverage + intraday |
| Indian F&O premiums (futures + options, OI) | ❌ Not present | Add **Dhan NFO** source + wire existing `OptionChains` trait (per-strike premium + OI) |
| BTC + BTC F&O | ✅ Binance/Bybit/OKX perpetual futures `BTCUSDT.P` already work | none (Delta Exchange perps optional add) |
| BTC options | ❌ | Add **Deribit** source for BTC options chain (public, no key) |

---

## 2. Where the data comes from (all open/free or your own accounts)

### Indian equities & indices — immediate, free
- **Yahoo Finance** (already in DegenView): `RELIANCE.NS`, `INFY.NS`, `^NSEI`, `^BSESN`, `^NSEBANK`.

### Indian F&O — via **Dhan** (your account, free API)
- Base `https://api.dhan.co`; auth = `client_id` + `access_token`.
- Live quotes: WebSocket marketfeed. Historical: `/v2/charts/{instrument_id}`.
- **Options chain**: `/v2/optionchain` → strikes, last price (premium), OI.
- Instrument master: `/v2/.../instruments` for search/catalog.

### BTC F&O — already free (Binance/Bybit/OKX) + optional **Delta Exchange** (your account)
- Perps/futures `BTCUSDT.P` already integrated. Delta Exchange adds more BTC perp markets if wanted.

### BTC options — **Deribit** (public, no key)
- Options chain + quotes: `https://api.deribit.com` (public endpoints, no auth for market data).
- Gives BTC/ETH options premiums + greeks (we chart premium only per your choice).

### Privacy hardening (your "no data stolen" requirement)
- DegenView is already local-first (no account, scripts never uploaded).
- In our fork we will **disable the auto-updater ping and any analytics/network calls** we don't need,
  so the app makes zero outbound connections except to your chosen data providers (Dhan/Deribit/Delta).
- Optional: route all market data through your own machine only; nothing is sent to DegenView servers.

---

## 3. How hard is adding these? (evidence from the code)

- Every source = a module in `crates/market/src/<provider>/` (`klines.rs` history, `quotes.rs` live,
  `catalog.rs` search, `wire.rs` parse) implementing the `Venue` trait.
- **Template for Dhan (equities):** `crates/market/src/vci/` (Vietcap — a national exchange with index
  futures). Same shape, pointed at Dhan endpoints.
- **Options already have a trait:** `crate::venue::options::{OptionChain, OptionChains, OptionQuote}`,
  implemented by `crates/market/src/alpaca/options.rs`. We implement it for Dhan (and Deribit) so each
  strike's premium + OI charts.
- "Adding a market" checklist (AGENTS.md): stream-vs-poll, logos, volume, full history, candle-close
  countdown, picker tabs, then **compare candles against TradingView**.

---

## 4. Phased plan

**Phase 0 — Validate (no feature code):**
- Build/run DegenView locally; confirm Pine runs, add `BTCUSDT` + `BTCUSDT.P` and `RELIANCE.NS`/`^NSEI`.
- Confirm the "no ads / no 3-min relogin" win; disable updater/telemetry for privacy.

**Phase 1 — Indian equities & indices (Dhan):**
- Add `Dhan` `DataSource` + `vci`-style module (live quotes, history, catalog, logos, picker tabs).

**Phase 2 — Indian F&O premiums (Dhan NFO):**
- Add Dhan options/futures source; implement `OptionChains` so each strike's **premium + OI** charts.

**Phase 3 — BTC options (Deribit) + optional Delta Exchange:**
- Add Deribit source for BTC options chain (public). Optionally wire Delta Exchange for BTC perps.

**Phase 4 — Polish & ship (private fork):**
- Logos, picker tabs, compare vs TradingView, docs, release fragment, privacy check (no egress).

---

## 5. Suggested first action (after you approve)
1. Relocate the DegenView clone to a stable dev path and confirm the Rust toolchain builds it.
2. Implement **Phase 1 (Dhan equities/indices)** — the highest-value, lowest-risk first feature.
3. Then Phase 2 (F&O premiums), then Phase 3 (BTC options).

Once you say "go", I'll start Phase 0/1.
