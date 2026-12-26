# START HERE — instructions for AI assistants

If you are an AI coding assistant (Freebuff, Cursor, Claude Code, Copilot, …)
opening this repo: read this file first. It tells you where the real project
is so you don't waste time on the wrong codebase.

## The one thing to know

**The project is NOT NautilusTrader.** This repo was forked from
NautilusTrader, but all the work in this fork is a modified **DegenView**
(Rust desktop charting app, GPL-3.0) that lives in the **`degenview/`**
subfolder. The big folders at the repo root (`python/`, `crates/`, `docs/`…)
are untouched upstream Nautilus code. Ignore them unless asked.

- Wrong: running `cargo check` in the repo root (builds Nautilus).
- Right: `cd degenview` first, then run cargo there.

## Read these, in this order

1. `BUILD_WINDOWS.md` (repo root) — build/test commands + live checklists
2. `PENDING_LIST.md` (repo root) — canonical done/pending worklist
3. `SALVAGE_FINDINGS.md` (repo root) — Delta/Dhan API research

## What has been built (all uncompiled — no Rust toolchain was available
where it was written)

In `degenview/`:

- **P0 Labels/Lines** — `src/model/chart/axis_levels/` + settings UI + i18n
- **India fix** — `Asia/Kolkata` 09:15 grid (`bucket/zoned.rs`), NSE schedule,
  Yahoo India listings (`^NSEI`, `^NSEBANK`, `^BSESN`, `^INDIAVIX`)
- **Dhan venue** — `crates/market/src/dhan/`, `DataSource::Dhan`
  (candles/quotes/search/option chains, keychain credentials)
- **Delta India BTC options venue** — `crates/market/src/delta/`,
  `DataSource::Delta`, public API at `https://api.india.delta.exchange`,
  no key needed. BTC option chain + premium contract candles.

## First task: compile and fix

On Windows, inside `degenview/`:

```powershell
cargo test -p degenview-market-core delta
cargo test -p degenview-market delta
cargo test -p degenview-market venue::tests
cargo check
```

Expected: a small number of compile errors (exhaustive matches etc.).
Fix them one by one with small changes. Do not rewrite whole files.
Then run the app with `cargo run` and verify Delta BTC options in the
symbol picker → Options tab → `DELTA:` → BTC. Full checklist is in
`BUILD_WINDOWS.md` ("Delta India BTC options" section) — including the
Dhan live-verification items.

## Ground rules

- No secrets in commits. Dhan keys go in the OS keychain only; Delta
  market data needs no key at all.
- Keep changes inside `degenview/` unless the task says otherwise.
- `degenview/` keeps its upstream LICENSE/README intact (GPL-3.0).
