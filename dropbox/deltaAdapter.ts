import type { Candle, FeedState, Timeframe } from "../types";

export type DeltaOptionSide = "CE" | "PE";
export type DeltaChainFeedState = Extract<FeedState, "LIVE" | "PARTIAL" | "STALE" | "ERROR">;

export interface DeltaProduct {
  id: number | string;
  symbol: string;
  description?: string;
  contract_type: string;
  strike_price?: number | string;
  settlement_time?: string | null;
  state?: string;
  trading_status?: string;
  tick_size?: number | string;
  contract_value?: number | string;
  contract_unit_currency?: string;
  quoting_asset?: { symbol?: string };
  settling_asset?: { symbol?: string };
  underlying_asset?: { symbol?: string };
  position_size_limit?: number;
  product_specs?: Record<string, unknown>;
}

export interface DeltaTicker {
  product_id?: number | string;
  symbol?: string;
  close?: number | string | null;
  spot_price?: number | string | null;
  contract_type?: string;
  strike_price?: number | string;
  quotes?: {
    best_bid?: number | string | null;
    best_ask?: number | string | null;
    mark_iv?: number | string | null;
    bid_iv?: number | string | null;
    ask_iv?: number | string | null;
  };
  greeks?: {
    delta?: number | string | null;
    theta?: number | string | null;
    gamma?: number | string | null;
    vega?: number | string | null;
    spot?: number | string | null;
  };
  volume?: number | string | null;
  oi_contracts?: number | string | null;
  oi?: number | string | null;
  ltp_change_24h?: number | string | null;
  time?: string | null;
  timestamp?: number | string | null;
}

export interface DeltaApiEnvelope<T> {
  success: boolean;
  result?: T;
  meta?: { after?: string | null; before?: string | null; total_count?: number };
  error?: { code?: string; message?: string };
}

export interface DeltaNormalizedQuote {
  provider: "delta";
  productId: string;
  providerSymbol: string;
  underlying: "BTC";
  strike: number;
  side: DeltaOptionSide;
  expiry: string;
  quoteCurrency: string | null;
  settlementCurrency: string | null;
  contractValue: number | null;
  tickSize: number | null;
  minQuantity: number | null;
  quantityStep: number | null;
  ltp: number | null;
  bid: number | null;
  ask: number | null;
  volume: number | null;
  openInterest: number | null;
  impliedVolatility: number | null;
  delta: number | null;
  gamma: number | null;
  theta: number | null;
  vega: number | null;
  rho: number | null;
  changePct: number | null;
  spot: number | null;
  providerTimestamp: string | null;
  quoteAgeMs: number | null;
  feedState: Extract<FeedState, "LIVE" | "STALE" | "PARTIAL">;
}

export interface DeltaNormalizedRow {
  strike: number;
  atm: boolean;
  call: DeltaNormalizedQuote | null;
  put: DeltaNormalizedQuote | null;
}

export interface DeltaNormalizedChain {
  provider: "delta";
  underlying: "BTC";
  currency: string | null;
  feedState: DeltaChainFeedState;
  statusMessage: string | null;
  errorCode: string | null;
  providerTimestamp: string | null;
  receivedAt: string;
  quoteAgeMs: number | null;
  spot: number | null;
  atmStrike: number | null;
  step: number | null;
  pcr: number | null;
  maxPain: number | null;
  expiry: string | null;
  expiries: string[];
  productsDiscovered: number;
  tickersReceived: number;
  matchedTickers: number;
  rows: DeltaNormalizedRow[];
}

export class DeltaAdapterError extends Error {
  code: string;
  status: number;
  constructor(code: string, message: string, status = 502) {
    super(message);
    this.name = "DeltaAdapterError";
    this.code = code;
    this.status = status;
  }
}

export function finiteNumber(value: unknown): number | null {
  if (typeof value !== "number" && typeof value !== "string") return null;
  if (typeof value === "string" && value.trim() === "") return null;
  const parsed = typeof value === "number" ? value : Number(value);
  return Number.isFinite(parsed) ? parsed : null;
}

export function positiveNumber(value: unknown): number | null {
  const parsed = finiteNumber(value);
  return parsed !== null && parsed > 0 ? parsed : null;
}

/** Delta's ticker timestamp is epoch microseconds in current REST responses; ISO `time` is also accepted. */
export function normalizeDeltaTimestamp(value: unknown): string | null {
  if (typeof value === "string") {
    const asNumber = finiteNumber(value);
    if (asNumber !== null && /^\d{10,17}$/.test(value.trim())) return normalizeDeltaTimestamp(asNumber);
    const parsed = Date.parse(value);
    return Number.isFinite(parsed) ? new Date(parsed).toISOString() : null;
  }
  if (typeof value !== "number" || !Number.isFinite(value) || value <= 0) return null;
  const millis = value >= 1e14 ? Math.floor(value / 1000) : value >= 1e11 ? value : Math.floor(value * 1000);
  if (millis < 1_500_000_000_000 || millis > 4_102_444_800_000) return null;
  return new Date(millis).toISOString();
}

export function settlementDate(product: DeltaProduct): string | null {
  if (!product.settlement_time) return null;
  const parsed = Date.parse(product.settlement_time);
  return Number.isFinite(parsed) ? new Date(parsed).toISOString().slice(0, 10) : null;
}

function productSide(product: DeltaProduct): DeltaOptionSide | null {
  if (product.contract_type === "call_options") return "CE";
  if (product.contract_type === "put_options") return "PE";
  return null;
}

function validBtcProduct(product: DeltaProduct, nowMs: number): boolean {
  if (!product || (typeof product.id !== "number" && typeof product.id !== "string")) return false;
  if (!product.symbol || !product.symbol.trim()) return false;
  if (!productSide(product)) return false;
  if (String(product.state ?? "").toLowerCase() !== "live") return false;
  const underlying = product.underlying_asset?.symbol?.toUpperCase();
  const symbolMatchesBtc = /^[CP]-BTC-\d+(?:\.\d+)?-\d{6}$/.test(product.symbol);
  if (underlying !== "BTC" && !symbolMatchesBtc) return false;
  const expiry = settlementDate(product);
  if (!expiry) return false;
  return Date.parse(`${expiry}T23:59:59.999Z`) >= nowMs;
}

function strikeFromProduct(product: DeltaProduct): number | null {
  const fromField = positiveNumber(product.strike_price);
  if (fromField !== null) return fromField;
  const match = product.symbol.match(/^[CP]-BTC-(\d+(?:\.\d+)?)-\d{6}$/);
  return match ? positiveNumber(match[1]) : null;
}

function quoteForProduct(
  product: DeltaProduct,
  ticker: DeltaTicker | undefined,
  spot: number | null,
  timestamp: string | null,
  nowMs: number,
  freshnessMs: number
): DeltaNormalizedQuote | null {
  const side = productSide(product);
  const strike = strikeFromProduct(product);
  const expiry = settlementDate(product);
  if (!side || strike === null || !expiry) return null;

  const tickerId = ticker?.product_id === undefined ? null : String(ticker.product_id);
  const tickerSymbol = ticker?.symbol ?? null;
  if (ticker && tickerId !== null && tickerId !== String(product.id)) return null;
  if (ticker && tickerId === null && tickerSymbol !== product.symbol) return null;
  if (tickerSymbol !== null && tickerSymbol !== product.symbol) return null;

  const rawLtp = finiteNumber(ticker?.close);
  const ltp = rawLtp !== null && rawLtp >= 0 ? rawLtp : null; // zero can be a valid expired/illiquid quote, not a tradeable price.
  const bidValue = finiteNumber(ticker?.quotes?.best_bid);
  const askValue = finiteNumber(ticker?.quotes?.best_ask);
  const bid = bidValue !== null && bidValue > 0 ? bidValue : null;
  const ask = askValue !== null && askValue > 0 ? askValue : null;
  const volumeValue = finiteNumber(ticker?.volume);
  const oiValue = finiteNumber(ticker?.oi_contracts ?? ticker?.oi);
  const ivRaw = finiteNumber(ticker?.quotes?.mark_iv);
  const iv = ivRaw !== null && ivRaw > 0 ? (ivRaw > 5 ? ivRaw / 100 : ivRaw) : null;
  const greek = (value: unknown) => finiteNumber(value);
  const quoteCurrency = product.quoting_asset?.symbol ?? product.contract_unit_currency ?? null;
  const settlementCurrency = product.settling_asset?.symbol ?? null;
  const productTick = positiveNumber(product.tick_size);
  const productContractValue = positiveNumber(product.contract_value);
  const quoteAgeMs = timestamp ? Math.max(0, nowMs - Date.parse(timestamp)) : null;
  const feedState = timestamp && quoteAgeMs !== null && quoteAgeMs <= freshnessMs ? "LIVE" : "STALE";

  return {
    provider: "delta",
    productId: String(product.id),
    providerSymbol: product.symbol,
    underlying: "BTC",
    strike,
    side,
    expiry,
    quoteCurrency,
    settlementCurrency,
    contractValue: productContractValue,
    tickSize: productTick,
    minQuantity: 1,
    quantityStep: 1,
    ltp,
    bid,
    ask,
    volume: volumeValue !== null && volumeValue >= 0 ? volumeValue : null,
    openInterest: oiValue !== null && oiValue >= 0 ? oiValue : null,
    impliedVolatility: iv,
    delta: greek(ticker?.greeks?.delta),
    gamma: greek(ticker?.greeks?.gamma),
    theta: greek(ticker?.greeks?.theta),
    vega: greek(ticker?.greeks?.vega),
    rho: null,
    changePct: finiteNumber(ticker?.ltp_change_24h),
    spot,
    providerTimestamp: timestamp,
    quoteAgeMs,
    feedState,
  };
}

export function parseDeltaBtcChain(params: {
  products: DeltaProduct[];
  tickers: DeltaTicker[];
  requestedExpiry?: string;
  nowMs?: number;
  receivedAt?: string;
  freshnessMs?: number;
  productsDiscovered?: number;
  tickersReceived?: number;
}): DeltaNormalizedChain {
  const nowMs = params.nowMs ?? Date.now();
  const receivedAt = params.receivedAt ?? new Date(nowMs).toISOString();
  const freshnessMs = params.freshnessMs ?? 60_000;
  const products = (params.products ?? []).filter((product) => validBtcProduct(product, nowMs));
  const expiries = Array.from(new Set(products.map(settlementDate).filter((date): date is string => date !== null))).sort();

  if (products.length === 0 || expiries.length === 0) {
    return {
      provider: "delta", underlying: "BTC", currency: null, feedState: "ERROR",
      statusMessage: "Delta returned no valid live BTC option products after filtering underlying, option type, state, expiry, and strike metadata.",
      errorCode: "NO_BTC_PRODUCTS", providerTimestamp: null, receivedAt, quoteAgeMs: null,
      spot: null, atmStrike: null, step: null, pcr: null, maxPain: null,
      expiry: params.requestedExpiry ?? null, expiries,
      productsDiscovered: params.productsDiscovered ?? params.products?.length ?? 0,
      tickersReceived: params.tickersReceived ?? params.tickers?.length ?? 0,
      matchedTickers: 0, rows: [],
    };
  }

  const expiry = params.requestedExpiry ?? expiries[0];
  if (!expiries.includes(expiry)) {
    return {
      provider: "delta", underlying: "BTC", currency: null, feedState: "ERROR",
      statusMessage: `Selected expiry ${expiry} is not present in Delta's current BTC products. Refresh expiries.`,
      errorCode: "EXPIRY_NOT_LISTED", providerTimestamp: null, receivedAt, quoteAgeMs: null,
      spot: null, atmStrike: null, step: null, pcr: null, maxPain: null,
      expiry, expiries, productsDiscovered: params.productsDiscovered ?? params.products.length,
      tickersReceived: params.tickersReceived ?? params.tickers.length, matchedTickers: 0, rows: [],
    };
  }

  const selectedProducts = products.filter((product) => settlementDate(product) === expiry);
  const selectedTickers = params.tickers ?? [];
  const tickersById = new Map<string, DeltaTicker>();
  const tickersBySymbol = new Map<string, DeltaTicker>();
  for (const ticker of selectedTickers) {
    if (ticker.product_id !== undefined && ticker.product_id !== null) {
      tickersById.set(String(ticker.product_id), ticker);
    }
    if (ticker.symbol) tickersBySymbol.set(ticker.symbol, ticker);
  }

  let newestTimestampMs = -Infinity;
  let newestTimestamp: string | null = null;
  let observedSpot: number | null = null;
  const strikeRecords = new Map<number, { call: DeltaNormalizedQuote | null; put: DeltaNormalizedQuote | null }>();
  let matchedTickers = 0;
  let validPremiums = 0;
  let missingTickerProducts = 0;

  for (const product of selectedProducts) {
    const side = productSide(product);
    const strike = strikeFromProduct(product);
    if (!side || strike === null) continue;

    const idMatch = tickersById.get(String(product.id));
    const symbolCandidate = tickersBySymbol.get(product.symbol);
    // Exact ID is authoritative. If an ID is present but mismatched, never symbol-join it.
    const ticker = idMatch ?? (symbolCandidate && (symbolCandidate.product_id === undefined || String(symbolCandidate.product_id) === String(product.id)) ? symbolCandidate : undefined);
    if (!ticker) {
      missingTickerProducts += 1;
      if (!strikeRecords.has(strike)) strikeRecords.set(strike, { call: null, put: null });
      continue;
    }
    if (ticker.symbol && ticker.symbol !== product.symbol) {
      missingTickerProducts += 1;
      if (!strikeRecords.has(strike)) strikeRecords.set(strike, { call: null, put: null });
      continue;
    }

    matchedTickers += 1;
    const ts = normalizeDeltaTimestamp(ticker.timestamp) ?? normalizeDeltaTimestamp(ticker.time);
    if (ts) {
      const tsMs = Date.parse(ts);
      if (Number.isFinite(tsMs) && tsMs > newestTimestampMs) {
        newestTimestampMs = tsMs;
        newestTimestamp = ts;
      }
    }
    if (observedSpot === null) {
      observedSpot = positiveNumber(ticker.spot_price) ?? positiveNumber(ticker.greeks?.spot);
    }

    const quote = quoteForProduct(product, ticker, observedSpot, ts, nowMs, freshnessMs);
    if (!quote) continue;
    if (quote.ltp !== null && quote.ltp > 0) validPremiums += 1;
    if (!strikeRecords.has(strike)) strikeRecords.set(strike, { call: null, put: null });
    const record = strikeRecords.get(strike)!;
    if (side === "CE") record.call = quote;
    else record.put = quote;
  }

  const spot = observedSpot;
  const sortedStrikes = Array.from(strikeRecords.keys()).sort((a, b) => a - b);
  const currencyValues = selectedProducts
    .map((product) => product.quoting_asset?.symbol ?? product.contract_unit_currency ?? null)
    .filter((value): value is string => Boolean(value));
  const currency = currencyValues[0] ?? null;
  const stale = !newestTimestamp || nowMs - newestTimestampMs < 0 || nowMs - newestTimestampMs > freshnessMs;
  const validFreshPremiums = Array.from(strikeRecords.values()).some((pair) =>
    [pair.call, pair.put].some((quote) => quote?.ltp !== null && quote?.ltp !== undefined && quote.ltp > 0 && quote.feedState === "LIVE")
  );
  const incomplete = missingTickerProducts > 0 || selectedProducts.length !== matchedTickers;
  const state: DeltaChainFeedState =
    !spot || validPremiums === 0 || !newestTimestamp
      ? "PARTIAL"
      : stale || !validFreshPremiums
        ? "STALE"
        : incomplete
          ? "PARTIAL"
          : "LIVE";

  const atmStrike = spot && sortedStrikes.length > 0
    ? sortedStrikes.reduce((prev, current) => Math.abs(current - spot) < Math.abs(prev - spot) ? current : prev)
    : null;

  const rows: DeltaNormalizedRow[] = sortedStrikes.map((strike) => {
    const record = strikeRecords.get(strike)!;
    if (record.call) record.call.spot = spot;
    if (record.put) record.put.spot = spot;
    return { strike, atm: atmStrike !== null && strike === atmStrike, call: record.call, put: record.put };
  });

  const callOi = rows.reduce((sum, row) => sum + (row.call?.openInterest ?? 0), 0);
  const putOi = rows.reduce((sum, row) => sum + (row.put?.openInterest ?? 0), 0);
  const hasAnyOi = rows.some((row) => row.call?.openInterest !== null && row.call?.openInterest !== undefined || row.put?.openInterest !== null && row.put?.openInterest !== undefined);
  const pcr = hasAnyOi && callOi > 0 ? putOi / callOi : null;

  let maxPain: number | null = null;
  if (hasAnyOi && rows.length > 0) {
    const pain = (candidate: number) => rows.reduce((sum, row) => {
      const multiplier = row.call?.contractValue ?? row.put?.contractValue ?? 1;
      const callPain = Math.max(0, candidate - row.strike) * (row.call?.openInterest ?? 0) * multiplier;
      const putPain = Math.max(0, row.strike - candidate) * (row.put?.openInterest ?? 0) * multiplier;
      return sum + callPain + putPain;
    }, 0);
    maxPain = rows.reduce((best, row) => pain(row.strike) < pain(best) ? row.strike : best, rows[0].strike);
  }

  const differences = sortedStrikes.slice(1).map((strike, index) => strike - sortedStrikes[index]).filter((diff) => diff > 0);
  const step = differences.length > 0 ? Math.min(...differences) : null;
  const providerMessage = state === "LIVE"
    ? null
    : !spot
      ? "Delta returned no valid BTC spot_price; spot, ATM, PCR, and Max Pain are unavailable."
      : validPremiums === 0
        ? "No joined Delta ticker contains a valid positive option premium for this expiry."
        : !newestTimestamp
          ? "Delta tickers contain no usable provider timestamp; live freshness cannot be verified."
          : stale
            ? `Latest Delta ticker is stale (${Math.round((nowMs - newestTimestampMs) / 1000)}s old); live quotes are disabled.`
            : `Partial chain: ${missingTickerProducts} listed products have no exact joined ticker.`;

  return {
    provider: "delta",
    underlying: "BTC",
    currency,
    feedState: state,
    statusMessage: providerMessage,
    errorCode: state === "LIVE" ? null : !spot ? "MISSING_SPOT" : validPremiums === 0 ? "NO_VALID_PREMIUM" : !newestTimestamp ? "MISSING_TIMESTAMP" : stale ? "STALE_TICKER" : "PARTIAL_CHAIN",
    providerTimestamp: newestTimestamp,
    receivedAt,
    quoteAgeMs: newestTimestamp ? Math.max(0, nowMs - newestTimestampMs) : null,
    spot,
    atmStrike,
    step,
    pcr,
    maxPain,
    expiry,
    expiries,
    productsDiscovered: params.productsDiscovered ?? params.products.length,
    tickersReceived: params.tickersReceived ?? selectedTickers.length,
    matchedTickers,
    rows,
  };
}

/** Fetch products with documented cursor pagination; filter underlyings locally. */
export async function fetchAllDeltaBtcProducts(options: {
  fetchImpl?: typeof fetch;
  baseUrl?: string;
  signal?: AbortSignal;
  maxPages?: number;
} = {}): Promise<DeltaProduct[]> {
  const fetchImpl = options.fetchImpl ?? fetch;
  const baseUrl = options.baseUrl ?? "https://api.india.delta.exchange";
  const maxPages = options.maxPages ?? 30;
  const products: DeltaProduct[] = [];
  const seenCursors = new Set<string>();
  let after: string | null = null;

  for (let page = 0; page < maxPages; page++) {
    const url = new URL("/v2/products", baseUrl);
    url.searchParams.set("contract_types", "call_options,put_options");
    url.searchParams.set("states", "live");
    url.searchParams.set("page_size", "1000");
    if (after) url.searchParams.set("after", after);
    const response = await fetchImpl(url, {
      headers: { Accept: "application/json", "User-Agent": "DegenScope-market-data/1.0" },
      signal: options.signal,
    });
    if (!response.ok) throw new DeltaAdapterError("DELTA_PRODUCTS_HTTP", `Delta products returned HTTP ${response.status}.`, 502);
    let body: DeltaApiEnvelope<DeltaProduct[]>;
    try { body = await response.json() as DeltaApiEnvelope<DeltaProduct[]>; }
    catch { throw new DeltaAdapterError("DELTA_PRODUCTS_JSON", "Delta products returned malformed JSON.", 502); }
    if (body.success !== true || !Array.isArray(body.result)) {
      throw new DeltaAdapterError("DELTA_PRODUCTS_SCHEMA", "Delta products response did not contain success=true and a result array.", 502);
    }
    products.push(...body.result);
    const next = body.meta?.after ?? null;
    if (!next || next === after || seenCursors.has(next)) break;
    seenCursors.add(next);
    after = next;
    if (page === maxPages - 1) throw new DeltaAdapterError("DELTA_PRODUCTS_PAGINATION_LIMIT", "Delta product pagination exceeded its safety limit.", 502);
  }
  return products;
}

export async function fetchDeltaBtcChain(options: {
  expiry?: string;
  fetchImpl?: typeof fetch;
  baseUrl?: string;
  nowMs?: number;
  freshnessMs?: number;
  signal?: AbortSignal;
} = {}): Promise<DeltaNormalizedChain> {
  const fetchImpl = options.fetchImpl ?? fetch;
  const baseUrl = options.baseUrl ?? "https://api.india.delta.exchange";
  const nowMs = options.nowMs ?? Date.now();
  const receivedAt = new Date(nowMs).toISOString();
  try {
    const products = await fetchAllDeltaBtcProducts({
      fetchImpl,
      baseUrl,
      signal: options.signal,
    });
    const validProducts = products.filter((product) => validBtcProduct(product, nowMs));
    const expiries = Array.from(new Set(validProducts.map(settlementDate).filter((date): date is string => date !== null))).sort();
    if (validProducts.length === 0 || expiries.length === 0) {
      throw new DeltaAdapterError("NO_BTC_PRODUCTS", "Delta returned no active BTC option products after local underlying/type/state/expiry validation.", 404);
    }
    const selectedExpiry = options.expiry ?? expiries[0];
    if (!expiries.includes(selectedExpiry)) {
      throw new DeltaAdapterError("EXPIRY_NOT_LISTED", `Expiry ${selectedExpiry} is absent from the current Delta BTC product master.`, 404);
    }
    const expiryDate = new Date(`${selectedExpiry}T00:00:00.000Z`);
    const deltaExpiry = `${String(expiryDate.getUTCDate()).padStart(2, "0")}-${String(expiryDate.getUTCMonth() + 1).padStart(2, "0")}-${expiryDate.getUTCFullYear()}`;
    const tickUrl = new URL("/v2/tickers", baseUrl);
    tickUrl.searchParams.set("contract_types", "call_options,put_options");
    tickUrl.searchParams.set("underlying_asset_symbols", "BTC");
    tickUrl.searchParams.set("expiry_date", deltaExpiry);
    const tickerResponse = await fetchImpl(tickUrl, {
      headers: { Accept: "application/json", "User-Agent": "DegenScope-market-data/1.0" },
      signal: options.signal,
    });
    if (!tickerResponse.ok) throw new DeltaAdapterError("DELTA_TICKERS_HTTP", `Delta tickers returned HTTP ${tickerResponse.status}.`, 502);
    let tickerBody: DeltaApiEnvelope<DeltaTicker[]>;
    try { tickerBody = await tickerResponse.json() as DeltaApiEnvelope<DeltaTicker[]>; }
    catch { throw new DeltaAdapterError("DELTA_TICKERS_JSON", "Delta tickers returned malformed JSON.", 502); }
    if (tickerBody.success !== true || !Array.isArray(tickerBody.result)) {
      throw new DeltaAdapterError("DELTA_TICKERS_SCHEMA", "Delta tickers response did not contain success=true and a result array.", 502);
    }
    return parseDeltaBtcChain({
      products: validProducts,
      tickers: tickerBody.result,
      requestedExpiry: selectedExpiry,
      nowMs,
      receivedAt,
      freshnessMs: options.freshnessMs,
      productsDiscovered: products.length,
      tickersReceived: tickerBody.result.length,
    });
  } catch (error) {
    if (error instanceof DeltaAdapterError) throw error;
    if (error instanceof DOMException && error.name === "AbortError") {
      throw new DeltaAdapterError("DELTA_TIMEOUT", "Delta public market-data request timed out.", 504);
    }
    throw new DeltaAdapterError("DELTA_NETWORK", error instanceof Error ? `Delta network request failed: ${error.message}` : "Delta network request failed.", 502);
  }
}

export interface DeltaHistoryResult {
  candles: Candle[];
  provider: "delta";
  providerSymbol: string;
  feedState: "LIVE" | "ERROR";
  providerTimestamp: string | null;
  receivedAt: string;
  statusMessage: string | null;
}

export async function fetchDeltaContractCandles(options: {
  providerSymbol: string;
  timeframe: Timeframe;
  fetchImpl?: typeof fetch;
  baseUrl?: string;
  nowMs?: number;
  signal?: AbortSignal;
}): Promise<DeltaHistoryResult> {
  const fetchImpl = options.fetchImpl ?? fetch;
  const baseUrl = options.baseUrl ?? "https://api.india.delta.exchange";
  const receivedAt = new Date(options.nowMs ?? Date.now()).toISOString();
  if (!/^[CP]-BTC-\d+(?:\.\d+)?-\d{6}$/.test(options.providerSymbol)) {
    return {
      candles: [], provider: "delta", providerSymbol: options.providerSymbol,
      feedState: "ERROR", providerTimestamp: null, receivedAt,
      statusMessage: "Refusing candle request: Delta provider symbol did not match a validated BTC option contract.",
    };
  }
  const intervalMap: Record<Timeframe, string> = {
    "1m": "1", "5m": "5", "15m": "15", "1h": "60", "4h": "240", "1D": "D", "1W": "W",
  };
  const to = Math.floor((options.nowMs ?? Date.now()) / 1000);
  const duration = options.timeframe === "1m" || options.timeframe === "5m" || options.timeframe === "15m"
    ? 7 * 86_400
    : 180 * 86_400;
  const url = new URL("/v2/chart/history", baseUrl);
  url.searchParams.set("symbol", options.providerSymbol);
  url.searchParams.set("resolution", intervalMap[options.timeframe]);
  url.searchParams.set("from", String(to - duration));
  url.searchParams.set("to", String(to));
  try {
    const response = await fetchImpl(url, {
      headers: { Accept: "application/json", "User-Agent": "DegenScope-market-data/1.0" },
      signal: options.signal,
    });
    if (!response.ok) throw new DeltaAdapterError("DELTA_HISTORY_HTTP", `Delta candle history returned HTTP ${response.status}.`, response.status);
    const body = await response.json() as {
      success?: boolean;
      error?: { code?: string; message?: string };
      result?: { t?: number[]; o?: number[]; h?: number[]; l?: number[]; c?: number[]; v?: number[]; s?: string };
    };
    const series = body.result;
    if (body.success !== true || !series || series.s !== "ok" || !Array.isArray(series.t) || !Array.isArray(series.o) || !Array.isArray(series.h) || !Array.isArray(series.l) || !Array.isArray(series.c)) {
      throw new DeltaAdapterError("DELTA_HISTORY_SCHEMA", body.error?.message ?? "Delta candle response was empty or did not match the documented OHLC series schema.", 502);
    }
    const candles: Candle[] = [];
    for (let i = 0; i < series.t.length; i++) {
      const values = [series.o[i], series.h[i], series.l[i], series.c[i]];
      if (!values.every((value) => typeof value === "number" && Number.isFinite(value))) continue;
      candles.push({
        time: series.t[i] * 1000,
        open: series.o[i], high: series.h[i], low: series.l[i], close: series.c[i], volume: series.v?.[i] ?? 0,
      });
    }
    if (candles.length === 0) throw new DeltaAdapterError("DELTA_HISTORY_EMPTY", "Delta returned no valid premium candles for this contract and interval.", 404);
    return {
      candles, provider: "delta", providerSymbol: options.providerSymbol, feedState: "LIVE",
      providerTimestamp: new Date(candles[candles.length - 1].time).toISOString(), receivedAt, statusMessage: null,
    };
  } catch (error) {
    const message = error instanceof Error ? error.message : "Delta candle history request failed.";
    return {
      candles: [], provider: "delta", providerSymbol: options.providerSymbol, feedState: "ERROR",
      providerTimestamp: null, receivedAt, statusMessage: message,
    };
  }
}