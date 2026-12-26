import type { Candle, FeedStatus } from "../types";

/**
 * Options market-data provider layer.
 * Browser calls same-origin `/api/options/*` first (server owns Upstox/Dhan/Delta secrets).
 * Falls back to Delta India *public* BTC option endpoints, then to an explicit SIM model.
 * Yahoo options endpoints are intentionally NOT used (Unauthorized/Invalid Crumb, undocumented).
 */

export type OptionProviderId = "upstox" | "dhan" | "delta" | "sim";
export type ChainUnderlying = "NIFTY" | "BANKNIFTY" | "RELIANCE" | "BTC";

export interface NormalizedOptionQuote {
  provider: OptionProviderId;
  exchange: string;
  underlying: ChainUnderlying;
  underlyingKey: string;
  contractId: string;
  tradingSymbol: string;
  expiry: string; // YYYY-MM-DD
  strike: number;
  side: "CE" | "PE";
  lotSize: number | null;
  tickSize: number | null;
  ltp: number | null;
  bid: number | null;
  ask: number | null;
  volume: number | null;
  oi: number | null;
  iv: number | null;
  delta: number | null;
  gamma: number | null;
  theta: number | null;
  vega: number | null;
  asOf: string;
}

export interface ProviderExpiry {
  provider: OptionProviderId;
  expiry: string; // YYYY-MM-DD
  label: string;
  kind: "weekly" | "monthly" | "unknown";
  asOf: string;
  simulated?: boolean;
}

export interface ChainDiagnostics {
  tickersSeen: number;
  productsSeen: number;
  joined: number;
  droppedMissingProduct: number;
  droppedMissingFields: number;
  sampleTickerKeys: string[];
  sampleProductKeys: string[];
  notes: string[];
}

export interface ChainFetchResult {
  provider: OptionProviderId;
  feed: FeedStatus;
  asOf: string;
  expiries: ProviderExpiry[];
  quotes: NormalizedOptionQuote[];
  underlyingSpot: number | null;
  error?: string;
  errorCode?: string;
  rateLimited?: boolean;
  unauthorized?: boolean;
  diagnostics?: ChainDiagnostics;
}

const memCache = new Map<string, { at: number; data: ChainFetchResult }>();
const inflight = new Map<string, Promise<ChainFetchResult>>();
const lastCallAt = new Map<string, number>();
const backoffUntil = new Map<string, number>();

const CACHE_MS = 4000;
const MIN_INTERVAL_MS: Record<string, number> = { default: 1200, dhan: 3100, delta: 900 };
const FETCH_TIMEOUT_MS = 4500;

function cacheKey(parts: Record<string, string>): string {
  return Object.entries(parts)
    .sort(([a], [b]) => (a < b ? -1 : 1))
    .map(([k, v]) => `${k}=${v}`)
    .join("&");
}

async function fetchJson(url: string, timeoutMs = FETCH_TIMEOUT_MS): Promise<{ ok: boolean; status: number; json: unknown }> {
  const ctrl = new AbortController();
  const t = window.setTimeout(() => ctrl.abort(), timeoutMs);
  try {
    const res = await fetch(url, { signal: ctrl.signal, headers: { Accept: "application/json" } });
    const json = await res.json().catch(() => null);
    return { ok: res.ok, status: res.status, json };
  } finally {
    window.clearTimeout(t);
  }
}

function throttleKey(provider: string, scope: string): string {
  return `${provider}:${scope}`;
}

function canCall(throttle: string, provider: OptionProviderId): boolean {
  const now = Date.now();
  if ((backoffUntil.get(throttle) ?? 0) > now) return false;
  const minGap = MIN_INTERVAL_MS[provider] ?? MIN_INTERVAL_MS.default;
  return now - (lastCallAt.get(throttle) ?? 0) >= minGap;
}

function markCall(throttle: string) {
  lastCallAt.set(throttle, Date.now());
}

function markRateLimited(throttle: string) {
  backoffUntil.set(throttle, Date.now() + 15000);
}

function markUnauthorized(throttle: string) {
  backoffUntil.set(throttle, Date.now() + 30000);
}

function toNum(v: unknown): number | null {
  const n = typeof v === "string" ? Number(v) : (v as number);
  return typeof n === "number" && Number.isFinite(n) ? n : null;
}

function isoFromDelta(expiry: string): string {
  // Delta uses DD-MM-YYYY
  const m = expiry.match(/(\d{2})-(\d{2})-(\d{4})/);
  if (!m) return expiry;
  return `${m[3]}-${m[2]}-${m[1]}`;
}

function labelFromIso(iso: string): string {
  const d = new Date(`${iso}T00:00:00Z`);
  if (Number.isNaN(d.getTime())) return iso;
  return d.toLocaleDateString("en-GB", { day: "2-digit", month: "short", year: "2-digit" });
}

/** Same-origin server adapter (Upstox/Dhan/Delta secrets stay server-side). */
async function fetchViaServerAdapter(
  underlying: ChainUnderlying,
  expiry?: string
): Promise<ChainFetchResult | null> {
  const q = new URLSearchParams({ underlying });
  if (expiry) q.set("expiry", expiry);
  // Probe expiries + chain; any non-OK means no adapter configured in this static build
  const expRes = await fetchJson(`/api/options/expiries?${q.toString()}`, 2500);
  if (!expRes.ok) {
    if (expRes.status === 401) markUnauthorized("server:expiries");
    if (expRes.status === 429) markRateLimited("server:expiries");
    return null;
  }
  const chainRes = await fetchJson(`/api/options/chain?${q.toString()}`, 4000);
  if (!chainRes.ok) {
    if (chainRes.status === 401) markUnauthorized("server:chain");
    if (chainRes.status === 429) markRateLimited("server:chain");
    return null;
  }
  const payload = chainRes.json as {
    provider?: string;
    feed?: FeedStatus;
    asOf?: string;
    spot?: number | null;
    expiries?: ProviderExpiry[];
    quotes?: NormalizedOptionQuote[];
  };
  if (!payload || !Array.isArray(payload.quotes)) return null;
  return {
    provider: (payload.provider as OptionProviderId) ?? "upstox",
    feed: payload.feed ?? "delayed",
    asOf: payload.asOf ?? new Date().toISOString(),
    expiries: Array.isArray(payload.expiries) ? payload.expiries : [],
    quotes: payload.quotes,
    underlyingSpot: payload.spot ?? null,
  };
}

export interface DeltaProductRecord {
  id: string;
  symbol: string;
  strike: number | null;
  side: "CE" | "PE" | null;
  expiryIso: string | null;
  tickSize: number | null;
  contractValue: number | null;
  quoteCurrency: string | null;
  settlementCurrency: string | null;
  state: string | null;
  parsedFromSymbol: boolean;
}

/**
 * Parse a documented Delta-style option symbol only as a validated fallback, e.g.
 * `BTC-27DEC24-100000-C` / `BTC-27DEC24-100000-P`. Returns null when it does not match.
 */
export function parseDeltaOptionSymbol(symbol: string): { strike: number; side: "CE" | "PE"; expiryLabel: string } | null {
  const m = /BTC-(\d{1,2})(JAN|FEB|MAR|APR|MAY|JUN|JUL|AUG|SEP|OCT|NOV|DEC)(\d{2,4})-(\d+(?:\.\d+)?)-([CP])\b/i.exec(symbol.trim());
  if (!m) return null;
  const strike = Number(m[4]);
  if (!Number.isFinite(strike) || strike <= 0) return null;
  return { strike, side: m[5].toUpperCase() === "C" ? "CE" : "PE", expiryLabel: `${m[1]}${m[2]}${m[3]}`.toUpperCase() };
}

async function fetchDeltaProductsPage(page: number, pageSize: number): Promise<{ products: unknown[]; hasMore: boolean }> {
  const base = "https://api.india.delta.exchange";
  const url = `${base}/v2/products?contract_types=call_options,put_options&underlying_asset_symbols=BTC&page_size=${pageSize}&page=${page}`;
  const res = await fetchJson(url, 6000);
  if (!res.ok) {
    if (res.status === 429) markRateLimited(throttleKey("delta", "products"));
    throw Object.assign(new Error(`Delta products HTTP ${res.status}`), { code: res.status });
  }
  const payload = res.json as { result?: unknown[]; meta?: { total_count?: number; page_count?: number } };
  const products = Array.isArray(payload.result) ? payload.result : [];
  const total = Number(payload.meta?.total_count ?? 0);
  const hasMore = total > 0 ? page * pageSize < total : products.length >= pageSize;
  return { products, hasMore };
}

function normalizeDeltaProduct(p: Record<string, unknown>): DeltaProductRecord | null {
  const symbol = String(p.symbol ?? p.product_symbol ?? "").trim();
  const id = String(p.id ?? p.product_id ?? symbol).trim();
  if (!symbol && !id) return null;
  const strike = toNum(p.strike_price ?? p.strike);
  const ct = String(p.contract_type ?? p.option_type ?? "").toLowerCase();
  let side: "CE" | "PE" | null = null;
  if (ct.includes("call")) side = "CE";
  else if (ct.includes("put")) side = "PE";
  const expiryRaw = String(p.expiry_date ?? p.expiry_time ?? p.settlement_time ?? "");
  let expiryIso: string | null = null;
  if (/^\d{2}-\d{2}-\d{4}/.test(expiryRaw)) expiryIso = isoFromDelta(expiryRaw.slice(0, 10));
  else if (/^\d{4}-\d{2}-\d{2}/.test(expiryRaw)) expiryIso = expiryRaw.slice(0, 10);
  else if (expiryRaw && !Number.isNaN(Date.parse(expiryRaw))) expiryIso = new Date(expiryRaw).toISOString().slice(0, 10);
  let parsedFromSymbol = false;
  let finalStrike = strike;
  let finalSide = side;
  if ((finalStrike == null || finalSide == null || !expiryIso) && symbol) {
    const parsed = parseDeltaOptionSymbol(symbol);
    if (parsed) {
      parsedFromSymbol = true;
      if (finalStrike == null) finalStrike = parsed.strike;
      if (finalSide == null) finalSide = parsed.side;
    }
  }
  return {
    id: id || symbol,
    symbol: symbol || id,
    strike: finalStrike,
    side: finalSide,
    expiryIso,
    tickSize: toNum(p.tick_size ?? p.price_tick),
    contractValue: toNum(p.contract_value ?? p.contract_size ?? p.multiplier),
    quoteCurrency: typeof p.quote_currency === "string" ? (p.quote_currency as string) : typeof p.quoting_asset_symbol === "string" ? (p.quoting_asset_symbol as string) : null,
    settlementCurrency: typeof p.settling_asset_symbol === "string" ? (p.settling_asset_symbol as string) : typeof p.settlement_currency === "string" ? (p.settlement_currency as string) : null,
    state: typeof p.state === "string" ? (p.state as string) : typeof p.product_state === "string" ? (p.product_state as string) : null,
    parsedFromSymbol,
  };
}

async function fetchDeltaProductMap(): Promise<{ bySymbol: Map<string, DeltaProductRecord>; byId: Map<string, DeltaProductRecord>; productsSeen: number; sampleKeys: string[] }> {
  const bySymbol = new Map<string, DeltaProductRecord>();
  const byId = new Map<string, DeltaProductRecord>();
  const sampleKeys: string[] = [];
  let page = 1;
  let productsSeen = 0;
  for (let i = 0; i < 6; i++) {
    const { products, hasMore } = await fetchDeltaProductsPage(page, 500);
    productsSeen += products.length;
    for (const raw of products) {
      if (!raw || typeof raw !== "object") continue;
      const rec = normalizeDeltaProduct(raw as Record<string, unknown>);
      if (!rec) continue;
      bySymbol.set(rec.symbol, rec);
      byId.set(rec.id, rec);
      if (sampleKeys.length < 6) sampleKeys.push(rec.symbol);
    }
    if (!hasMore) break;
    page += 1;
  }
  return { bySymbol, byId, productsSeen, sampleKeys };
}

/** Delta Exchange India public BTC options (no trading secret needed for market data). */
async function fetchDeltaBtcChain(expiry?: string): Promise<ChainFetchResult> {
  const throttle = throttleKey("delta", "chain");
  const base = "https://api.india.delta.exchange";
  const fail = (error: string, extra?: Partial<ChainFetchResult>): ChainFetchResult => ({
    provider: "delta",
    feed: "stale",
    asOf: new Date().toISOString(),
    expiries: [],
    quotes: [],
    underlyingSpot: null,
    error,
    errorCode: "DELTA_CHAIN_UNAVAILABLE",
    ...extra,
  });
  if (!canCall(throttle, "delta")) {
    return fail("Delta request throttled locally; retry shortly.", { errorCode: "RATE_LIMITED", rateLimited: true });
  }
  markCall(throttle);
  let products: { bySymbol: Map<string, DeltaProductRecord>; byId: Map<string, DeltaProductRecord>; productsSeen: number; sampleKeys: string[] };
  try {
    products = await fetchDeltaProductMap();
  } catch (e) {
    const code = (e as { code?: number })?.code;
    if (code === 429) {
      markRateLimited(throttle);
      return fail("Delta rate-limited the products request.", { errorCode: "RATE_LIMITED", rateLimited: true });
    }
    return fail(e instanceof Error ? e.message : "Delta products request failed.", { errorCode: "DELTA_PRODUCTS_ERROR" });
  }
  const tickersUrl = expiry
    ? `${base}/v2/tickers?contract_types=call_options,put_options&underlying_asset_symbols=BTC&expiry_date=${expiry.split("-").reverse().join("-")}`
    : `${base}/v2/tickers?contract_types=call_options,put_options&underlying_asset_symbols=BTC`;
  const res = await fetchJson(tickersUrl, 6000);
  if (!res.ok) {
    if (res.status === 429) {
      markRateLimited(throttle);
      return fail("Delta rate-limited the tickers request.", { errorCode: "RATE_LIMITED", rateLimited: true });
    }
    if (res.status === 401) {
      markUnauthorized(throttle);
      return fail("Delta rejected the public tickers request.", { errorCode: "DELTA_AUTH", unauthorized: true });
    }
    return fail(`Delta tickers HTTP ${res.status}.`, { errorCode: "DELTA_TICKERS_ERROR" });
  }
  const payload = res.json as {
    result?: Array<{
      symbol?: string;
      product_symbol?: string;
      product_id?: number | string;
      mark_price?: string | number;
      last_price?: string | number;
      mark_iv?: string | number;
      greeks?: { delta?: string | number; gamma?: string | number; theta?: string | number; vega?: string | number };
      quotes?: { best_bid?: string | number; best_ask?: string | number };
      volume?: string | number;
      oi?: string | number;
      timestamp?: number | string;
    }>;
  };
  const rows = Array.isArray(payload.result) ? payload.result : [];
  const byExpiry = new Map<string, ProviderExpiry>();
  const quotes: NormalizedOptionQuote[] = [];
  const nowIso = new Date().toISOString();
  const sampleTickerKeys: string[] = [];
  let droppedMissingProduct = 0;
  let droppedMissingFields = 0;
  const notes: string[] = [];
  for (const r of rows) {
    const tickerSymbol = String(r.symbol ?? r.product_symbol ?? "").trim();
    const tickerId = String(r.product_id ?? "").trim();
    if (sampleTickerKeys.length < 6 && tickerSymbol) sampleTickerKeys.push(tickerSymbol);
    // Exact join only: ticker -> product by provider symbol/product ID.
    const product = (tickerSymbol && products.bySymbol.get(tickerSymbol)) || (tickerId && products.byId.get(tickerId)) || null;
    if (!product) {
      droppedMissingProduct += 1;
      continue;
    }
    const iso = product.expiryIso ?? "";
    if (!iso || product.strike == null || !product.side) {
      droppedMissingFields += 1;
      continue;
    }
    if (expiry && iso !== expiry) continue;
    if (!byExpiry.has(iso)) {
      byExpiry.set(iso, { provider: "delta", expiry: iso, label: labelFromIso(iso), kind: "unknown", asOf: nowIso });
    }
    const ltp = toNum(r.last_price) ?? toNum(r.mark_price);
    const ts = r.timestamp;
    quotes.push({
      provider: "delta",
      exchange: "DeltaIndia",
      underlying: "BTC",
      underlyingKey: "BINANCE:BTCUSDT",
      contractId: product.id,
      tradingSymbol: product.symbol,
      expiry: iso,
      strike: product.strike,
      side: product.side,
      lotSize: null,
      tickSize: product.tickSize,
      ltp,
      bid: toNum(r.quotes?.best_bid),
      ask: toNum(r.quotes?.best_ask),
      volume: toNum(r.volume),
      oi: toNum(r.oi),
      iv: toNum(r.mark_iv),
      delta: toNum(r.greeks?.delta),
      gamma: toNum(r.greeks?.gamma),
      theta: toNum(r.greeks?.theta),
      vega: toNum(r.greeks?.vega),
      asOf: typeof ts === "number" ? new Date(ts > 1e12 ? ts : ts * 1000).toISOString() : typeof ts === "string" ? ts : nowIso,
    });
  }
  if (products.productsSeen > 0 && products.bySymbol.size === 0) {
    notes.push("Delta products payload did not include usable symbol/id fields.");
  }
  if (droppedMissingProduct > 0) {
    notes.push(`${droppedMissingProduct} ticker(s) had no matching Delta product by exact symbol/product ID.`);
  }
  if (droppedMissingFields > 0) {
    notes.push(`${droppedMissingFields} product(s) lacked strike/side/expiry after validated parsing.`);
  }
  const diagnostics = {
    tickersSeen: rows.length,
    productsSeen: products.productsSeen,
    joined: quotes.length,
    droppedMissingProduct,
    droppedMissingFields,
    sampleTickerKeys,
    sampleProductKeys: products.sampleKeys,
    notes,
  };
  if (quotes.length === 0) {
    return fail(
      rows.length === 0
        ? "Delta returned no BTC option tickers for this expiry."
        : "Delta tickers could not be joined to product metadata by exact symbol/product ID.",
      { errorCode: "DELTA_JOIN_FAILED", diagnostics }
    );
  }
  return {
    provider: "delta",
    feed: "delayed",
    asOf: nowIso,
    expiries: [...byExpiry.values()].sort((a, b) => (a.expiry < b.expiry ? -1 : 1)),
    quotes,
    underlyingSpot: null,
    diagnostics,
  };
}

export async function fetchDeltaOptionCandles(
  contractSymbol: string,
  resolution: "5m" | "15m" | "1h" | "1D" = "15m"
): Promise<{ candles: Candle[]; asOf: string } | null> {
  const throttle = throttleKey("delta", `candles:${contractSymbol}:${resolution}`);
  if (!canCall(throttle, "delta")) return null;
  markCall(throttle);
  const resMap: Record<string, string> = { "5m": "5m", "15m": "15m", "1h": "1h", "1D": "1D" };
  const url = `https://api.india.delta.exchange/v2/history/candles?symbol=${encodeURIComponent(
    contractSymbol
  )}&resolution=${resMap[resolution]}&limit=200`;
  const res = await fetchJson(url, 5000);
  if (!res.ok) {
    if (res.status === 429) markRateLimited(throttle);
    return null;
  }
  const payload = res.json as { result?: Array<{ time?: number; open?: number | string; high?: number | string; low?: number | string; close?: number | string; volume?: number | string }> };
  const rows = Array.isArray(payload.result) ? payload.result : [];
  const candles: Candle[] = [];
  for (const r of rows) {
    const t = Number(r.time);
    const o = Number(r.open);
    const h = Number(r.high);
    const l = Number(r.low);
    const c = Number(r.close);
    if (![t, o, h, l, c].every((v) => Number.isFinite(v))) continue;
    candles.push({
      time: t > 1e12 ? t : t * 1000,
      open: o,
      high: h,
      low: l,
      close: c,
      volume: Number(r.volume ?? 0) || 0,
    });
  }
  if (candles.length < 5) return null;
  candles.sort((a, b) => a.time - b.time);
  return { candles, asOf: new Date().toISOString() };
}

/**
 * Main entry: server adapter first, Delta public for BTC, else a fail-closed
 * error result with diagnostics. Never throws; never invents bid/ask/OI.
 * Callers must NOT render SIM data unless the user explicitly enters SIM sandbox.
 */
export async function fetchOptionChainSnapshot(args: {
  underlying: ChainUnderlying;
  expiry?: string;
  allowDeltaBtc?: boolean;
}): Promise<ChainFetchResult> {
  const key = cacheKey({ u: args.underlying, e: args.expiry ?? "", d: args.allowDeltaBtc === false ? "0" : "1" });
  const cached = memCache.get(key);
  if (cached && Date.now() - cached.at < CACHE_MS) return cached.data;
  const flying = inflight.get(key);
  if (flying) return flying;

  const job = (async (): Promise<ChainFetchResult> => {
    // 1) Same-origin server adapter (Upstox/Dhan/Groww-backed routes)
    try {
      const viaServer = await fetchViaServerAdapter(args.underlying, args.expiry);
      if (viaServer && viaServer.quotes.length > 0) {
        const out: ChainFetchResult = { ...viaServer };
        memCache.set(key, { at: Date.now(), data: out });
        return out;
      }
    } catch {
      /* no adapter in static build */
    }
    // 2) Delta public BTC options
    if (args.underlying === "BTC" && args.allowDeltaBtc !== false) {
      const delta = await fetchDeltaBtcChain(args.expiry);
      if (delta.quotes.length > 0) {
        memCache.set(key, { at: Date.now(), data: delta });
        return delta;
      }
      return delta;
    }
    return {
      provider: "upstox",
      feed: "stale",
      asOf: new Date().toISOString(),
      expiries: [],
      quotes: [],
      underlyingSpot: null,
      error:
        args.underlying === "BTC"
          ? "Delta BTC chain unavailable."
          : "No broker adapter configured (/api/options/* unreachable). Connect Groww/Upstox/Dhan via Settings → Data & Broker Connections.",
      errorCode: "NO_ADAPTER",
    };
  })();
  inflight.set(key, job as Promise<ChainFetchResult>);
  try {
    return await job;
  } finally {
    inflight.delete(key);
  }
}

export function clearOptionProviderCache(): void {
  memCache.clear();
  inflight.clear();
}
