# KaalBhav-356 — DegenView India + BTC Options

> **For humans and AI assistants: start here.**
> The real project in this repo is the **`degenview/` folder** — a modified
> [DegenView](https://github.com/degenview/degenview) Rust charting app.
> Everything else in the repo root is the untouched upstream
> [NautilusTrader](https://github.com/nautechsystems/nautilus_trader) base code
> this fork was created from. **Ignore the root folders (`python/`, `crates/`, …)
> for this project** — the original upstream README is preserved in
> [`UPSTREAM_NAUTILUS_README.md`](UPSTREAM_NAUTILUS_README.md).

## Read in this order

1. [`START_HERE.md`](START_HERE.md) — 2-minute summary for AI assistants
2. [`GOALS_AND_DECISIONS.md`](GOALS_AND_DECISIONS.md) — our end goal + locked decisions
3. [`BUILD_WINDOWS.md`](BUILD_WINDOWS.md) — how to build/test on Windows
4. [`PENDING_LIST.md`](PENDING_LIST.md) — what is done, what is pending
5. [`SALVAGE_FINDINGS.md`](SALVAGE_FINDINGS.md) — Delta/Dhan API research notes

## What was built (inside `degenview/`)

- **P0 Labels/Lines** — axis-level labels/lines settings, painting, i18n (7 locales)
- **India grid fix** — Asia/Kolkata 09:15-anchored buckets, NSE schedule, Yahoo India listings
- **Dhan provider** (`DataSource::Dhan`) — candles, quotes, scrip-master search, option chains
- **Delta India BTC options** (`DataSource::Delta`) — public data, no API key:
  option-chain list, per-expiry premium/bid/ask/volume/OI/IV chain, premium
  contract candles (1m–1w) for any `C-BTC-<strike>-<DDMMYY>` contract

All of the above is **written but not yet compiled** — see `BUILD_WINDOWS.md`
for the exact test commands and live-verification checklist.

## Build / run (Windows, PowerShell)

```powershell
git clone -b arena/b4330bfc-nautilus-trader https://github.com/iamsaumil/KaalBhav-356.git
cd .\KaalBhav-356\degenview
cargo test -p degenview-market-core delta
cargo test -p degenview-market delta
cargo check
cargo run
```

⚠️ Always run `cargo` **inside `degenview/`**. Running it in the repo root
builds upstream NautilusTrader instead — that is a different project.

## Layout

| Path | What it is |
| :-- | :-- |
| `degenview/` | ✅ The app — DegenView fork with all our work |
| `BUILD_WINDOWS.md` | Windows build + live-verify checklists |
| `PENDING_LIST.md` | Canonical worklist (done/pending) |
| `SALVAGE_FINDINGS.md` | Dropbox research: Delta/Dhan API mapping |
| `UPSTREAM_NAUTILUS_README.md` | Original upstream README (reference only) |
| everything else at root | Upstream NautilusTrader base — not part of this project |

## License

`degenview/` is GPL-3.0-only (upstream DegenView license kept intact inside
that folder). The NautilusTrader base code keeps its own licenses.
