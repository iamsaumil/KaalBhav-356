export const REPO_META = {
  fullName: "degenview/degenview",
  url: "https://github.com/degenview/degenview",
  orgUrl: "https://github.com/degenview",
  website: "https://degenview.app",
  docs: "https://docs.degenview.app",
  cloneUrl: "https://github.com/degenview/degenview.git",
  sshUrl: "git@github.com:degenview/degenview.git",
  maintainer: "Nico Oelgart (@nicoSWD)",
  contact: "degen@nico.es · Spain",
  license: "GPL-3.0-only",
  licenseFull: "GNU General Public License v3.0 only",
  latestVersion: "v0.6.0-rc.51",
  stars: 370,
  forks: 100,
  openIssues: 175,
  repoSizeMb: 65.1,
  language: "Rust (Edition 2024)",
  msrv: "Rust 1.95+",
  createdAt: "Oct 10, 2026",
  lastPushed: "Dec 12, 2026",
  defaultBranch: "main",
  allowForking: true,
  archived: false,
  platforms: ["macOS (arm64 / x64)", "Windows (x64 / ARM64)", "Linux (x64 / arm64, glibc 2.35+)"],
  languages: ["English", "Spanish", "German", "Russian", "Simplified Chinese"],
  appId: "es.nico.degenview",
  helperId: "es.nico.degenview.alert-agent",
  verifiedAt: "December 2026 (GitHub API + Cargo.toml)",
};

export const LICENSE_MATRIX = {
  allowed: [
    "Clone, fork, and inspect the entire repository for free",
    "Modify code, add features, remove features, and rebrand the UI",
    "Use privately or internally inside your company without publishing changes",
    "Distribute and even charge money for compiled binaries or support",
    "Use the bundled fonts (Inter, JetBrains Mono, Noto Sans) under SIL OFL 1.1",
  ],
  required: [
    "Keep any distributed fork under GPL-3.0-only (same license, no downgrade)",
    "Publish the complete corresponding source code + build scripts when distributing binaries",
    "Keep original copyright, license notices, and SIL OFL 1.1 font license files",
    "Clearly state what you modified (changelog / notice in modified files)",
    "Rename your fork & replace App IDs (es.nico.degenview) and signing certificates",
  ],
  forbidden: [
    "Distributing a closed-source / proprietary binary containing DegenView GPL code",
    "Sublicensing the code under MIT/Apache/proprietary terms without author permission",
    "Applying DRM or hardware restrictions that block users from installing modified builds",
    "Claiming affiliation with DegenView or TradingView (Pine Script® / TradingView® trademarks)",
    "Running a modified degenview/snapshots server without sharing source (it is AGPL-3.0!)",
  ],
};

export const ORG_REPOS = [
  {
    name: "degenview/degenview",
    lang: "Rust",
    license: "GPL-3.0-only",
    note: "Main desktop app: charts, Pine Script v6 engine, alerts, replay, paper trading, MCP server",
    highlight: true,
  },
  {
    name: "degenview/brokers",
    lang: "Rust",
    license: "GPL-3.0",
    note: "Live trading broker trait & adapters (plus mock exchange for testing via dev-mock-broker)",
  },
  {
    name: "degenview/fundamentals",
    lang: "Rust",
    license: "GPL-3.0",
    note: "Company fundamentals & corporate events (dividends, splits, SEC EDGAR & Alpaca)",
  },
  {
    name: "degenview/eframe",
    lang: "Rust",
    license: "Apache-2.0",
    note: "Patched eframe 0.37.4 (published as degenview-eframe) fixing Wayland hidden viewports",
  },
  {
    name: "degenview/snapshots",
    lang: "Go",
    license: "AGPL-3.0",
    note: "Optional chart snapshot sharing server — network copyleft if hosted publicly",
    warn: true,
  },
  {
    name: "degenview/web",
    lang: "TypeScript / Astro",
    license: "Public (check repo)",
    note: "Marketing website for degenview.app (6 locales, static Astro, dark/light theme)",
  },
  {
    name: "degenview/docs",
    lang: "Markdown",
    license: "Public",
    note: "User guide published at docs.degenview.app",
  },
  {
    name: "degenview/homebrew-degenview",
    lang: "Shell",
    license: "GPL-3.0",
    note: "Auto-bumping Homebrew casks (degenview & degenview@rc) with GitHub attestation checks",
  },
  {
    name: "degenview/flatpak",
    lang: "HTML / Manifest",
    license: "GPL-3.0",
    note: "Signed Flatpak repository for sandboxed Linux distribution",
  },
];

export const WORKSPACE_CRATES = [
  {
    crate: "degenview (root)",
    path: ".",
    role: "Desktop app binary, egui UI, Pine v6 runtime, MCP server, SQLite store, network wiring",
    deps: "degenview-eframe 0.37.4, egui 0.37, wgpu, winit 0.30, rusqlite 0.43, ICU4X, jiff",
  },
  {
    crate: "degenview-market-core",
    path: "crates/market-core",
    role: "Pure market types: DataSource, Timeframe, Kline, order book depth, liquidation, taker flow, calendar",
    deps: "serde, thiserror (zero I/O enforced by layout_tests.rs)",
  },
  {
    crate: "degenview-market",
    path: "crates/market",
    role: "Venue adapters (Binance, Coinbase, OKX, Bybit, Hyperliquid, Yahoo, Alpaca, Oanda, Polymarket, Kalshi) via ports",
    deps: "market-core, data-core, serde, serde_json, thiserror",
  },
  {
    crate: "degenview-chart-core",
    path: "crates/chart-core",
    role: "Headless chart axis labeling (TradingView rules) and multi-chart grid sizing/resizing",
    deps: "market-core, serde (zero drawing/egui dependency)",
  },
  {
    crate: "degenview-data-core",
    path: "crates/data-core",
    role: "Custom user data series definitions, observations, and storage trait (no I/O)",
    deps: "market-core, serde, jiff",
  },
  {
    crate: "degenview-data",
    path: "crates/data",
    role: "File format ingestion, column mapping, timestamp parsing (optional parquet feature)",
    deps: "data-core, market-core, serde_json, jiff",
  },
  {
    crate: "degenview-data-sqlite",
    path: "crates/data-sqlite",
    role: "SQLite implementation of the custom data series storage trait (only crate touching disk)",
    deps: "data-core, rusqlite, serde_json",
  },
];

export const ARCH_LAYERS = [
  { dir: "app/, workspace/, host/", desc: "Stateful coordination: main app, per-tab workspace, and one host per feature" },
  { dir: "model/", desc: "Pure domain values and engines, organized one directory per domain" },
  { dir: "service/", desc: "Providers, HTTP/WebSocket networking, caches, OS Keychain/Credential Manager" },
  { dir: "store/", desc: "SQLite persistence (rusqlite bundled) and legacy Swift import" },
  { dir: "sync/, native/swift/", desc: "Optional iCloud Sync merge/outbox policy + Swift CloudKit bridge (macOS)" },
  { dir: "trading/", desc: "Unified order-entry trait for paper trading and live brokers (degenview-brokers)" },
  { dir: "ui/", desc: "Immediate-mode egui rendering (toolbar, canvas, drawings, alerts, kit)" },
  { dir: "pine/", desc: "Pure Pine Script v6 compiler, interpreter, strategy broker, debugger & profiler" },
  { dir: "pine_studio/", desc: "Script library, editor, live preview, AI assistant, debugger & profiler panels" },
  { dir: "mcp/, host/mcp/", desc: "Local Model Context Protocol server + permission-gated app-thread bridge" },
  { dir: "ingest/", desc: "Local Push API allowing external scripts to stream custom data series" },
  { dir: "http_server/", desc: "Shared connection limits and token-bucket rate limiters for local servers" },
  { dir: "bin/", desc: "macOS login-item background alert agent (degenview-alert-agent)" },
];

export const FEATURE_COUNTS = [
  { label: "Chart Types", value: "18", sub: "Candles, Heikin Ashi, Renko, Kagi, P&F…" },
  { label: "Drawing Tools", value: "80+", sub: "Lines, Fib, Gann, Elliott, pitchforks" },
  { label: "Indicators", value: "25+", sub: "Plus 20 bundled Pine v6 scripts" },
  { label: "Data Venues", value: "20+", sub: "Crypto, Perps, Stocks, FX, Prediction" },
  { label: "Unit Tests", value: "7,650+", sub: "cargo test + optional Pine corpus" },
  { label: "UI Locales", value: "5", sub: "EN, ES, DE, RU, ZH-Hans (.po + ICU4X)" },
];

export const BUILD_COMMANDS = {
  clone: `# 1. Fork on GitHub, then clone your fork
git clone https://github.com/YOUR_ORG/degenview.git
cd degenview

# 2. Keep upstream linked for pulling updates
git remote add upstream https://github.com/degenview/degenview.git

# 3. Verify Rust 1.95+ (install via https://rustup.rs)
rustc --version
cargo --version`,
  run: `# Dev build & run (all 7 workspace crates)
cargo run

# Optimized release binary -> target/release/degenview
cargo build --release

# Run full test suite (add --features corpus for slow Pine corpus)
cargo test --locked

# Optional: test live trading against loopback mock exchange
cargo run --features dev-mock-broker`,
  macos: `# Unsigned local .app bundle (foreground alerts only)
./tools/bundle.sh
open target/DegenView.app

# Signed bundle with background alert agent (replace TEAMID & App IDs)
DEGENVIEW_CODESIGN_IDENTITY="Developer ID Application: YourCo (TEAMID)" \\
DEGENVIEW_KEYCHAIN_ACCESS_GROUP="TEAMID.com.yourco.yourapp.shared" \\
DEGENVIEW_APP_PROFILE=/path/to/App.provisionprofile \\
DEGENVIEW_HELPER_PROFILE=/path/to/AlertAgent.provisionprofile \\
./tools/bundle.sh`,
  linux: `# Install built binary + desktop launcher
install -Dm755 target/release/degenview "$HOME/.local/bin/yourapp"
install -Dm644 degenview.png "$HOME/.local/share/icons/hicolor/512x512/apps/yourapp.png"
install -Dm644 degenview.desktop "$HOME/.local/share/applications/yourapp.desktop"

# Note: requires glibc 2.35+ (Ubuntu 22.04+, Debian 12+, Fedora 36+)
# For older distros, build & distribute the Flatpak bundle (docs/flatpak.md)`,
  windows: `# Build on Windows (x64 or ARM64)
cargo build --release
# Output: target\\release\\degenview.exe

# Optional env vars for stock / CMC feeds (or save in Credential Manager)
set DEGENVIEW_ALPACA_KEY_ID=your_key
set DEGENVIEW_ALPACA_SECRET_KEY=your_secret`,
};

export const FORK_CHECKLIST = [
  {
    id: "strategy",
    phase: "1. Decide Path",
    title: "Choose GPL-3.0 Rust Fork vs. Clean-Room Web Clone",
    detail: "Fork degenview/degenview if you want the native Rust desktop app and can keep source open under GPL-3.0. Build clean-room (like this React/TS app) if you need a closed-source SaaS or browser-first product.",
  },
  {
    id: "fork",
    phase: "2. Repo Setup",
    title: "Fork degenview/degenview (+ brokers/fundamentals if needed)",
    detail: "Create your org fork, keep LICENSE.md (GPL-3.0-only) and assets/fonts/OFL-*.txt untouched, and add upstream remote for syncing fixes.",
  },
  {
    id: "rebrand",
    phase: "3. Rebrand",
    title: "Replace app name, icons, bundle IDs & update endpoint",
    detail: "Swap es.nico.degenview and es.nico.degenview.alert-agent in Cargo.toml, tools/bundle.sh, .desktop, and self-updater URLs so your fork doesn't overwrite itself with upstream releases.",
  },
  {
    id: "secrets",
    phase: "4. Signing & CI",
    title: "Configure your own GitHub Actions release secrets",
    detail: "Set MACOS_CERT_P12, MACOS_CODESIGN_IDENTITY, ASC_KEY_P8 for notarized macOS builds. Disable or replace iCloud entitlements (DEGENVIEW_ICLOUD) and consider Windows code signing to avoid SmartScreen.",
  },
  {
    id: "customize",
    phase: "5. Custom Features",
    title: "Add your custom providers, themes, or trading logic",
    detail: "New exchanges go in crates/market (zero I/O ports); UI tweaks live in src/ui/; Pine extensions in src/pine/; broker integrations in degenview-brokers. Never ship with dev-unsealed-mcp or dev-mock-broker enabled.",
  },
  {
    id: "compliance",
    phase: "6. Release Legally",
    title: "Publish modified source & change notices on release",
    detail: "Whenever you distribute binaries, link to the exact commit/tarball of your modified GPL-3.0-only source and document your changes. If hosting degenview/snapshots, publish its modified source too (AGPL-3.0).",
  },
];
