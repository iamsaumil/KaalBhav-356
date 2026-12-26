# TradingView vs DegenView — COMPLETE Tab-by-Tab Inventory

> Every tab, toolbar tile, menu and panel of TradingView, checked against the actual
> DegenView source code in this workspace (`degenview/src/model/drawings/tool.rs`,
> `src/model/indicators/`, `src/model/chart/context/mod.rs`, `src/model/chart/canvas/`,
> `src/ui/workspace/tool_sidebar.rs`, `src/ui/workspace/toolbar.rs`).
> **Analysis only — no coding yet.**
>
> Legend: ✅ present · ◐ partial / different place · ❌ missing

---

## 0. Direct answers to your 3 questions

| Your question | Answer |
|---|---|
| "All indicators there like Cycle, Fibonacci, all tools on left side?" | **YES — left side is complete.** 86 grouped drawing tools + Crosshair + Ruler, tile-for-tile = TradingView. All 11 Fibonacci, 4 Gann, 4 Pitchforks, **3 Cycle tools**, 5 Elliott, 6 chart patterns, channels, shapes, annotations, forecasting — all present (proof §1). |
| "Indicators list?" | **PARTIAL.** DegenView: 4 native + 20 bundled Pine scripts. TradingView: 400+ built-in. Gap list + import source (`ta-lib` Rust crate) in §3. |
| "Right side price index, right-click → Labels/Lines menu — very basic, every app has it" | **BIGGEST GAP.** TV price-scale menu = **9 Labels + 4 Lines**. DegenView = **2 Labels + 1 Line** only. Your screenshot (High/Low pills + dotted lines) = the missing "High and low" label+line. Full item list in §2 — this becomes Work Package #1. |

---

## 1. LEFT TOOLBAR — every tile, every tool (TradingView vs DegenView)

TradingView source: official drawing-tools list (43000703396). DegenView source: `Tool` enum + `ToolGroup` (`src/model/drawings/tool.rs`). DegenView groups tools into 6 flyout tiles + cursor tile + ruler, exactly like TV.

### 1a. Cursor tile
| TradingView | DegenView |
|---|---|
| Cross ✅ · Dot ✅ · Arrow ✅ · Eraser ✅ | Cross · Dot · Arrow · Demonstration · Eraser — **✅ (even one extra)** (`CursorMode`, `src/model/cursor/mod.rs`) |

### 1b. Lines tile — menu 1: Trend lines (9) ✅ all present
Trend line · Ray · Info line · Extended line · Trend angle · Horizontal line · Horizontal ray · Vertical line · Crossline

### 1c. Lines tile — menu 2: Channels (4) ✅ all present
Parallel channel · Regression trend · Flat top/bottom · Disjoint channel

### 1d. Lines tile — menu 3: Pitchforks (4) ✅ all present
Pitchfork · Schiff pitchfork · Modified Schiff pitchfork · Inside pitchfork

### 1e. Fibonacci & Gann tile — Fibonacci (11) ✅ all present
Fib retracement · Trend-based fib extension · Fib channel · Fib time zone · Fib speed resistance fan · Trend-based fib time · Fib circles · Fib spiral · Fib speed resistance arcs · Fib wedge · Pitchfan

### 1f. Fibonacci & Gann tile — Gann (4) ✅ all present
Gann box · Gann square fixed · Gann square · Gann fan

### 1g. Patterns tile — Chart patterns (6) ✅ all present
XABCD pattern · Cypher pattern · Head and shoulders · ABCD pattern · Triangle pattern · Three drives pattern

### 1h. Patterns tile — Elliott waves (5) ✅ all present
Elliott impulse (1·2·3·4·5) · Elliott correction (A·B·C) · Elliott triangle (A·B·C·D·E) · Elliott double combo (W·X·Y) · Elliott triple combo (W·X·Y·X·Z)

### 1i. Patterns tile — Cycles (3) ✅ all present ← your "Cycle" question
**Cyclic lines · Time cycles · Sine line** — all 3 present.

### 1j. Brushes / Arrows / Shapes tile (16) ✅ all present
Brushes (2): Brush · Highlighter
Arrows (4): Arrow marker · Arrow · Arrow mark up · Arrow mark down
Shapes (10): Rectangle · Rotated rectangle · Path · Circle · Ellipse · Polyline · Triangle · Arc · Curve · Double curve

### 1k. Text & Notes tile (12) ✅ present (+extras)
Text · Note · Price note · Pin · Table · Callout · Comment · Price label · Signpost · Flag mark
Content (2): Image · Post *(TV has image/link equivalents; Table/Signpost are DegenView extras)*
◐ TV's standalone **Emoji/Icons tile** → DegenView has emoji inside Signpost only; no dedicated icons tile.

### 1l. Forecasting tile (12) ✅ all present
Forecasting (6): Long position · Short position · Position forecast · Bars pattern · Ghost feed · Sector
Volume-based (3): Anchored VWAP · Fixed range volume profile · Anchored volume profile
Measurers (3): Price range · Date range · Date and price range
Plus standalone: **Ruler/Measure** ✅ · **Zoom in/out** ✅ (sidebar + nav buttons)

### 1m. Bottom utilities of left strip
| Utility | TV | DegenView |
|---|---|---|
| Magnet / Strong magnet | ✅ | ✅ Magnet off / Weak / Strong (`MagnetMode`) |
| Keep drawing (stay in drawing mode) | ✅ | ✅ "Keep drawing" toggle |
| Lock all drawings | ✅ | ✅ Lock/unlock all |
| Hide all drawings | ✅ | ✅ Hide all |
| Sync drawings (this layout / all layouts) | ✅ | ✅ Reach: none / layout / global |
| Favorite tools (star) | ✅ | ✅ starred favorites in menus |
| Remove drawings / Remove indicators | ✅ (left strip menu) | ◐ exists in chart **right-click** menu, not a left-strip tile (`context/mod.rs` RemoveDrawings/RemoveIndicators) |
| Paper Trading toggle (bottom) | ✅ (trading panel) | ✅ bottom of strip |
| Alerts bell (bottom) | — | ✅ DegenView extra |

**§1 verdict: Left side = DONE ✅.** 86 grouped + Crosshair + Ruler = 88 tools. Only micro-gaps: emoji-icons tile, Remove-menu placement.

---

## 2. RIGHT SIDE — price scale, right-click menu, Labels & Lines ⭐ (your main concern)

### 2a. Right-click on the price axis (right edge) — complete menu comparison

TradingView menu (price-scale context menu): scale modes, then **Labels** submenu, then **Lines** submenu.
DegenView source: `price_axis()` in `src/model/chart/context/mod.rs:1122`.

| Menu item | TradingView | DegenView |
|---|---|---|
| Auto (fits data to screen) | ✅ | ✅ `ToggleAutoScale` |
| Scale price chart only | — | ✅ DegenView extra |
| Invert scale (Alt+I) | ✅ | ✅ `ToggleInvertedScale` |
| Regular | ✅ | ✅ |
| Percent (Alt+P) | ✅ | ✅ |
| Indexed to 100 | ✅ | ✅ |
| Logarithmic (Alt+L) | ✅ | ✅ |
| **LABELS submenu ↓** | | |
| Symbol name label | ✅ | ❌ **missing** |
| Symbol last price label | ✅ | ✅ "Last price label" |
| Symbol previous day close price label | ✅ | ❌ **missing** |
| **High and low price labels** | ✅ | ❌ **missing on Candles** ◐ only inside High-Low Bars chart type (`style.rs:668` "Name the highest high and lowest low in view") ← **your screenshot** |
| Bid and ask labels | ✅ | ❌ **missing** (order-book depth exists, scale tags don't) |
| Indicators name labels | ✅ | ❌ **missing** (names show in top-left legend, not as axis tags) |
| Indicators value labels | ✅ | ❌ **missing** (values in legend/status line, not axis tags) |
| Countdown to bar close | ✅ | ✅ |
| No overlapping labels | ✅ | ❌ **missing** (verify painter behaviour; no setting found) |
| **LINES submenu ↓** | | |
| Price line (last price) | ✅ | ✅ "Last price line" |
| Previous day close price line | ✅ | ❌ **missing** |
| **High and low price lines** | ✅ | ❌ **missing** ← your screenshot's dotted lines |
| Bid and ask price lines | ✅ | ❌ **missing** |

**Score: TV 9 Labels + 4 Lines → DegenView 2 Labels + 1 Line. 10 items missing — this is Work Package #1.**

### 2b. Corner scale button (bottom-right A/L cell)
| Item | TV | DegenView |
|---|---|---|
| A (auto) / L (log) quick buttons + mode menu (Regular/Percent/Indexed/Log) | ✅ | ✅ corner scale menu (`src/ui/chart/scale_menu.rs`) |
| A/L buttons visibility setting (hover / always / never) | ✅ | ◐ button exists; visibility setting not found |

### 2c. Settings dialog → "Scales and Lines" tab — every row
TV rows (Settings → Scales and lines): **Symbol** (Name ✓ / Value ✓ / Line ✓ + dropdown: "Price and % value" vs "Value according to scale") · **Previous day close** (Value ✓ / Line ✓) · **Indicators and financials** (Name ✓ / Value ✓) · **High and low** (Value ✓ / Line ✓) · **Bid and ask** (Value ✓ / Line ✓ + bid/ask colours) · **Currency and units** display mode · **Lock price to bar ratio** · **Scales placement** (stack left / stack right / auto) · **No overlapping labels** · **Plus button**.

| TV row | DegenView equivalent | Status |
|---|---|---|
| Symbol Name/Value/Line | Last price label ✓ + Last price line ✓; name tag on axis ✗; price+% tag mode ✗ | ◐ |
| Previous day close Value/Line | — | ❌ |
| Indicators Name/Value (on axis) | legend/status-line only | ❌ (axis) |
| High and low Value/Line | only in High-Low Bars style | ❌ (universal) |
| Bid and ask Value/Line + colours | — | ❌ |
| Currency & units label mode | — | ❌ |
| Lock price-to-bar ratio | — | ❌ (verify) |
| Scales placement / left scale | right scale only found | ❌ (verify) |
| Scale text size/colour, axis line colour | ✅ `ScaleAppearance` | ✅ |
| Margins (top/bottom/right space) | ✅ `ChartMargins` (TV parity) | ✅ |
| Scale modes A/L visibility | — | ❌ (verify) |

### 2d. Your screenshot, explained precisely
TV draws, on the right axis: **"High 51,085.80"** pill + **"Low 42,455.93"** pill, both with dotted lines across the chart = the §2a "High and low labels/lines" settings switched ON. DegenView's only equivalent is buried in the **High-Low Bars** chart-type style. **Fix = promote that logic to universal price-scale Labels/Lines toggles (native code, no import needed).**

---

## 3. INDICATORS picker (fx button) — every category

TV picker tabs: **All · Favorites · Built-in · Community scripts · My scripts**. 400+ built-ins in categories: Trend · Oscillators · Volatility · Volume · Volume profile · Pivots · Market breadth · Candlestick/pattern recognition · Strategies.
DegenView picker (`src/model/indicators/catalog.rs`): **Native (4) · Bundled Pine (20) · My scripts (any .pine)**.

| Category | TradingView built-ins (examples, exhaustive names in TV docs) | DegenView status |
|---|---|---|
| Native ✅ | Volume · EMA · Bollinger Bands · Supertrend (as "Trend Flips") | ✅ the only 4 native |
| Bundled Pine ✅ | RSI · MACD · Stochastic · Stochastic RSI · ADX/DMI · Aroon · ATR · Awesome Oscillator · CCI · Chaikin Money Flow · Donchian · Ichimoku · Keltner · Linear Regression Bands · MFI · OBV · Parabolic SAR · VWAP · Williams %R · Williams Fractals · MA Ribbon (SMA/EMA multiple) | ✅ 21 files in `src/model/pine/bundled/` + 8 Pine Studio demos (Pivot Levels, EMA Cross, Bollinger Squeeze…) |
| Moving averages ❌ | SMA*, DEMA, TEMA, WMA, VWMA, SMMA, Hull MA, KAMA/Adaptive MA, McGinley Dynamic, Guppy MMA, Alligator/Gator | ❌ except ribbon ◐ → import: `ta-lib` crate |
| Oscillators ❌ | Momentum, Price Momentum Oscillator, ROC, CMO, TSI, Coppock Curve, Fisher Transform, Schaff Trend Cycle, Ultimate Oscillator, Relative Vigor Index, Elder-Ray, Vortex Index, Waddah Attah, Balance of Power | ❌ → `ta-lib` crate |
| Volatility ❌ | Envelopes, Standard Deviation, Historical Volatility | ❌ → `ta-lib` crate (ATR/BB/Keltner/Donchian already ✅) |
| Volume ❌ | Accumulation/Distribution, Force Index, Price Volume Trend, Price×Volume, PVO, Volume ROC, Klinger Oscillator, Money Flow (✅ MFI/CMF already) | ❌ → `ta-lib` crate |
| Pivots ❌ | Pivot Points Standard/Fibonacci/Camarilla/Demark/Woodie, Monthly/Weekly/HL pivots | ◐ demo script only → native Pine ports |
| Volume profile | Volume Profile, Session VP, Footprint, TPO | ◐ VP as drawing tools ✅; Session VP/Footprint/TPO ❌ (§5 chart types) |
| Breadth/stats ❌ | Advance/Decline Line, McClellan Oscillator/Summation, Correlation Coefficient, Relative Strength, Max Drawdown | ❌ (Relative Strength doable via Pine `request.security` ✅) |
| Patterns ❌ | Candlestick pattern recognition, Auto chart patterns (H&S, triangles…) | ❌ → `ta-lib` crate: 61 CDL patterns ready (BSD-3) |
| Strategies | Built-in strategies (backtest) | ✅ via Pine Strategy Tester (99k bars) |
| Community library | 100,000+ scripts, 1-click add | ❌ → import licensed GitHub Pine files only (never scrape TV) |
| Favorites tab | ✅ | ◐ verify (drawing favorites exist; indicator favorites TBC) |

**Import source for all ❌ indicator rows: Rust `ta-lib` crate (BSD-3-Clause, pure Rust, 200+ indicators + 61 candlestick patterns) as a cargo dependency, or bundled Pine ports.**

---

## 4. TOP TOOLBAR (chart toolbar) — every button

| Button | TradingView | DegenView (`src/ui/workspace/toolbar.rs`) |
|---|---|---|
| Symbol search box | ✅ | ✅ picker (Ctrl/Cmd+K quick search too) |
| Timeframe selector (+ custom/range) | ✅ | ✅ (seconds/tick intervals ❌ — §5) |
| Chart type selector | ✅ 21 types | ✅ 18 types (missing: Footprint, TPO, Session VP chart types) |
| Compare (+) | ✅ | ✅ CompareSymbol |
| Indicators (fx) | ✅ | ✅ (+ picker §3) |
| Indicator templates | ✅ | ◐ Chart templates exist (right-click menu) |
| Alert (clock) | ✅ | ✅ |
| Bar Replay | ✅ | ✅ (+ replay bar with speeds) |
| Undo / Redo | ✅ | ✅ |
| Layouts menu (grid, save, sync options) | ✅ | ✅ layout menu: save/new/copy/rename/open/delete/autosave + grid presets & linking |
| Sync symbol/timeframe/cursor/drawings across charts | ✅ | ◐ `ChartSyncSettings` + drawing Reach (layout/global) — audit parity item |
| Settings (gear) | ✅ | ✅ |
| Quick search | ✅ | ✅ Ctrl/Cmd+K |
| Fullscreen | ✅ | ◐ verify (window fullscreen) |
| Publish idea / share to TV community | ✅ | ❌ by design (no account/cloud) |
| Snapshot/screenshot | ✅ | ✅ Snapshot menu + Screenshot Studio |
| Portfolio / Pine Studio buttons | (bottom panel) | ✅ top-right (DegenView extras) |

---

## 5. RIGHT SIDEBAR panels (vertical icon bar) — every panel

TV right icon bar (Supercharts): **Watchlist (+Details, +News inside) · Alerts · Object tree · Data window · Screeners · Economic calendar · (Pine Editor, Trading panel icons)**.

| Panel | TradingView | DegenView |
|---|---|---|
| Watchlist | ✅ multi-lists, sections, alerts on list | ✅ watchlist module + toggle (top-right) |
| Symbol Details (info box under watchlist) | ✅ | ◐ Financials/fundamentals window exists (`src/ui/fundamentals`) |
| News headlines | ✅ | ❌ **missing** → optional free news API later |
| Alerts panel (list/manage) | ✅ | ✅ alerts window + bell badge |
| Object tree (layers) | ✅ | ✅ (chart menu toggle; rename/hide/lock/remove) |
| Data window (values at cursor bar) | ✅ | ◐ "Table view" = bars table; cursor-values window parity TBC |
| Screeners (stocks/crypto/forex/ETF/CEX/DEX/Pine) | ✅ 7 | ❌ **missing** → DexScreener/Binance/CoinGecko free APIs + Dhan master |
| Economic calendar | ✅ | ✅ calendar panel/module (+ on-chart event markers) |
| Earnings calendar | ✅ | ❌/◐ (fundamentals repo may cover; verify) |
| Hotlist (top gainers/losers) | ✅ | ❌ → comes free with screener data |
| Heatmap | ✅ | ❌ → treemap + CoinGecko/Yahoo/Dhan (§7 of previous analysis) |
| Chat / Ideas community | ✅ | ❌ by design (privacy/no-account) |
| Pine Editor | ✅ bottom panel | ✅ Pine Studio window (debugger+profiler — ahead of TV) |
| Trading panel (paper/broker) | ✅ | ✅ Paper panel + broker module (IBKR/OKX live) ◐ |
| Session statistics | — | ✅ DegenView extra |

---

## 6. BOTTOM area of chart

| Item | TradingView | DegenView |
|---|---|---|
| Date-range presets (1D 5D 1M 3M 6M YTD 1Y 5Y All) | ✅ | ❌ not found — **verify/add** |
| Go to date / custom range | ✅ | ❌ not found — **verify/add** |
| Timezone selector (Exchange/local) | ✅ | ◐ session menu on time axis (Alpaca sessions); full TZ picker TBC |
| Gear → price-scale settings | ✅ | ✅ corner scale menu + Settings |
| Bottom docked panels (Pine/Strategy Tester/Trading) | ✅ tabs | ◐ as separate windows (Pine Studio incl. Strategy Tester ✅, Paper ✅) — parity OK, placement differs |

---

## 7. CHART SETTINGS dialog — every tab

TV tabs: **Symbol · Status line · Scales and lines · Canvas · Trading · Events**
DegenView files: `style.rs` (Symbol) · `status_line.rs` · `canvas.rs` (Scales+Canvas) · `events.rs` · `indicators.rs` · `compare.rs` · `overlay.rs` · `templates/`

| TV tab | Contents | DegenView |
|---|---|---|
| Symbol | candle colours/borders/wicks, hollow/bull-bear colours | ✅ `style.rs` (incl. wicks toggle, High-Low naming) |
| Status line | symbol name, timeframe, OHLC values, bar change, indicator titles/inputs/values | ✅ `StatusLine` switches (bar change, titles, inputs, values) + Chart values |
| Scales and lines | §2c rows | ◐ thin — main gap (§2) |
| Canvas | background, grid lines, watermark, crosshair style/colour, axis text, margins | ✅ `canvas.rs` (background, V/H grid, pane separator, crosshair, watermark, scale text, margins, buttons visibility) |
| Trading | execution marks + labels, extended order/position price lines, sounds | ◐ paper orders draw on chart; execution-mark settings TBC |
| Events | dividends, earnings, splits, economic releases on chart | ✅ `events.rs` + calendar markers |
| Compare/overlay settings | — (compare in TV toolbar) | ✅ `compare.rs` DegenView extra |

---

## 8. RIGHT-CLICK on chart (empty area) — for completeness

TV: Reset chart view · Add alert on symbol… · Buy/Sell (connected broker) · Copy price · Paste · Lock vertical cursor line by time · Object tree · Table/Data window · Financials · Remove drawings · Remove indicators · Chart template · Settings…
DegenView (`context/mod.rs`): **Reset chart view ✅ · Add alert… ✅ · Live/paper quick orders ✅ · Copy price ✅ · Paste ✅ · Lock vertical cursor line by time ✅ · Financials… ✅ · Duplicate/Remove chart ✅ · Table view ✅ · Object tree ✅ · Session statistics ✅ · Remove drawings ✅ · Remove indicators ✅ · Chart template submenu ✅ · Settings… ✅** — near-identical ✅. (This is also where "Draw horizontal line at {price}" lives when right-clicking the axis.)

---

## 9. CONSOLIDATED WORKLIST (from this inventory — basic/every-app features first)

**P0 — Right-side Labels & Lines (your flagged basics):**
1. High & low labels + lines on price scale, all chart types (§2a/2d)
2. Labels submenu completion: symbol name, prev-day-close value, indicators name/value axis tags, bid/ask labels, no-overlapping-labels
3. Lines submenu completion: prev-day-close line, bid/ask lines (+colours)
4. Settings → Scales & Lines tab: all §2c rows (Symbol mode dropdown "price+%" vs "according to scale", currency/units, A/L visibility, lock price-to-bar ratio, scales placement)

**P1 — Basic UI parity:**
5. Bottom bar: date-range presets + Go-to-date + timezone picker (verify first)
6. Left-strip Remove drawings/indicators menu (move/add tile parity)
7. Emoji/Icons tile parity (optional)
8. Sync-options audit (symbol/timeframe/cursor/drawings across charts)

**P2 — Panels:**
9. Screener panel (crypto first) · 10. Heatmap/hotlist · 11. News panel (optional) · 12. Data-window parity check

**P3 — Indicators/patterns:**
13. `ta-lib` Rust crate import (200+ indicators + 61 candle patterns) · 14. Pivot family Pine ports · 15. Licensed GitHub Pine library importer

**P4 — Chart types & markets (unchanged from previous plan):**
16. Tick/second intervals → Footprint + TPO (port from `marketcalls/openalgo-charts`, Apache-2.0) · 17. Dhan equities → Dhan F&O premiums → Deribit BTC options

**Explicitly not doing:** cloud sync/community/chat/publish (privacy), email/SMS alerts (webhook covers), Greeks UI (your choice), anything scraped from TradingView (licence/ToS).

---

*Sources: TradingView official docs — drawing tools (43000703396), Supercharts getting started (43000746464), chart types (43000703407); TV price-scale Labels/Lines lists via NinjaTrader's TV-chart settings doc (mirrors TV menus) + TV blog (bid/ask labels, 2020-07-30); DegenView code as cited per section (workspace clone). Licence rule stands: GPL-3.0 base accepts Apache-2.0/BSD/MIT ports only.*
