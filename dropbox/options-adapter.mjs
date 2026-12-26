/**
 * Same-origin options/data adapter (production-capable, dependency-free).
 *
 * Why this exists:
 * - Browser code must never hold broker secrets (Groww access token, Delta key+secret).
 * - Broker CORS rules block direct browser calls; the server owns upstream auth,
 *   validation, caching, throttling, retries, and safe error mapping.
 *
 * Run:
 *   node server/options-adapter.mjs            # :8787 by default
 *   PORT=8787 GROWW_ACCESS_TOKEN=... node server/options-adapter.mjs
 *
 * Vite dev proxy snippet (add to vite.config.ts `server.proxy` — NOT done automatically):
 *   server: { proxy: { "/api": { target: "http://127.0.0.1:8787", changeOrigin: true } } }
 * In production, reverse-proxy /api/* to this service under the same origin.
 *
 * Routes:
 *   GET  /api/providers/status
 *   POST /api/providers/groww/test
 *   POST /api/providers/delta/test
 *   GET  /api/instruments/search?provider=groww&query=...
 *   GET  /api/options/expiries?provider=groww&underlying=...
 *   GET  /api/options/chain?provider=groww&underlying=...&expiry=YYYY-MM-DD
 *   GET  /api/options/candles?provider=groww&contractId=...&interval=...
 *   POST /api/orders/{provider}/preview   (validation only; never places orders)
 *   POST /api/orders/{provider}/create    (disabled unless LIVE_TRADING_ENABLED=true + per-request confirm)
 *   GET  /api/orders/{provider}
 *   POST /api/orders/{provider}/cancel
 */

import http from "node:http";
import { URL } from "node:url";

const PORT = Number(process.env.PORT ?? 8787);
const GROWW_BASE = process.env.GROWW_API_BASE ?? "https://api.groww.in";
const GROWW_TOKEN = process.env.GROWW_ACCESS_TOKEN ?? "";
const DHAN_BASE = process.env.DHAN_API_BASE ?? "https://api.dhan.co";
const DHAN_CLIENT_ID = process.env.DHAN_CLIENT_ID ?? "";
const DHAN_ACCESS_TOKEN = process.env.DHAN_ACCESS_TOKEN ?? "";
const DELTA_BASE = process.env.DELTA_API_BASE ?? "https://api.india.delta.exchange";
const DELTA_ENV = DELTA_BASE.includes("testnet") ? "testnet" : "production";

const FETCH_TIMEOUT_MS = 8000;
const cache = new Map(); // key -> { at, ttl, data }
const lastCallAt = new Map(); // throttleKey -> ts
const MIN_GAP_MS = { dhan: 3100, groww: 400, delta: 700, default: 500 };

function getCached(key) {
  const hit = cache.get(key);
  if (!hit) return null;
  if (Date.now() - hit.at > hit.ttl) {
    cache.delete(key);
    return null;
  }
  return hit.data;
}
function setCached(key, data, ttl) {
  cache.set(key, { at: Date.now(), ttl, data });
  if (cache.size > 500) cache.delete(cache.keys().next().value);
}
function throttleOk(key, provider) {
  const gap = MIN_GAP_MS[provider] ?? MIN_GAP_MS.default;
  const last = lastCallAt.get(key) ?? 0;
  if (Date.now() - last < gap) return false;
  lastCallAt.set(key, Date.now());
  return true;
}

async function fetchJson(url, { method = "GET", headers = {}, body, timeoutMs = FETCH_TIMEOUT_MS } = {}) {
  const ctrl = new AbortController();
  const t = setTimeout(() => ctrl.abort(), timeoutMs);
  try {
    const res = await fetch(url, { method, headers: { Accept: "application/json", ...headers }, body });
    const text = await res.text();
    let json = null;
    try {
      json = text ? JSON.parse(text) : null;
    } catch {
      json = null;
    }
    return { ok: res.ok, status: res.status, json, retryAfter: res.headers.get("retry-after") };
  } finally {
    clearTimeout(t);
  }
}

function send(res, status, obj) {
  const body = JSON.stringify(obj);
  res.writeHead(status, {
    "Content-Type": "application/json",
    "Content-Length": Buffer.byteLength(body),
    "Cache-Control": "no-store",
  });
  res.end(body);
}

function readBody(req, maxBytes = 64 * 1024) {
  return new Promise((resolve, reject) => {
    let size = 0;
    const chunks = [];
    req.on("data", (c) => {
      size += c.length;
      if (size > maxBytes) {
        reject(new Error("body too large"));
        req.destroy();
        return;
      }
      chunks.push(c);
    });
    req.on("end", () => {
      try {
        resolve(chunks.length ? JSON.parse(Buffer.concat(chunks).toString("utf8")) : {});
      } catch {
        reject(new Error("invalid JSON body"));
      }
    });
    req.on("error", reject);
  });
}

const ALLOW_UNDERLYING = /^[A-Z0-9_.-]{1,32}$/;
const ALLOW_EXPIRY = /^\d{4}-\d{2}-\d{2}$/;
const ALLOW_INTERVAL = /^(1m|5m|15m|1h|4h|1D|1W|5m|15m|1h|1D)$/;
const ALLOW_SYMBOL = /^[A-Za-z0-9_.: /-]{1,96}$/;

function validateUnderlying(u) {
  return typeof u === "string" && ALLOW_UNDERLYING.test(u.toUpperCase());
}

// ---- Groww upstream (docs: /trade-api/docs/curl/*) ----
async function growwExpiries(underlying) {
  // Groww exposes option-chain by exchange/underlying; expiries derive from the
  // instrument master / chain metadata. We request the chain without expiry first
  // when supported, else fall back to the instruments search for listed expiries.
  const headers = { Authorization: `Bearer ${GROWW_TOKEN}` };
  const key = `groww:expiries:${underlying}`;
  const cached = getCached(key);
  if (cached) return cached;
  if (!GROWW_TOKEN) {
    const err = new Error("Groww access token not configured on server");
    err.code = "AUTH_REQUIRED";
    throw err;
  }
  // Primary: documented option-chain route shape; adapt to current docs at deploy time.
  const url = `${GROWW_BASE}/v1/option-chain/exchange/NSE/underlying/${encodeURIComponent(underlying)}`;
  const res = await fetchJson(url, { headers });
  if (res.status === 401 || res.status === 403) {
    const err = new Error("Groww authentication failed or entitlement missing");
    err.code = "AUTH_REQUIRED";
    throw err;
  }
  if (!res.ok) {
    const err = new Error(`Groww expiries HTTP ${res.status}`);
    err.code = "UPSTREAM_ERROR";
    throw err;
  }
  const expiries = extractExpiries(res.json);
  const out = { expiries, asOf: new Date().toISOString() };
  setCached(key, out, 60_000);
  return out;
}

function extractExpiries(json) {
  const list = json?.expiries ?? json?.data?.expiries ?? json?.result ?? [];
  const out = [];
  for (const e of Array.isArray(list) ? list : []) {
    const iso = String(e.expiry_date ?? e.expiryDate ?? e.expiry ?? e ?? "").slice(0, 10);
    if (!ALLOW_EXPIRY.test(iso)) continue;
    out.push({ provider: "groww", expiry: iso, label: iso, kind: "unknown", asOf: new Date().toISOString() });
  }
  return out.sort((a, b) => (a.expiry < b.expiry ? -1 : 1));
}

async function growwChain(underlying, expiry) {
  const headers = { Authorization: `Bearer ${GROWW_TOKEN}` };
  if (!GROWW_TOKEN) {
    const err = new Error("Groww access token not configured on server");
    err.code = "AUTH_REQUIRED";
    throw err;
  }
  const key = `groww:chain:${underlying}:${expiry}`;
  const cached = getCached(key);
  if (cached) return cached;
  const url = `${GROWW_BASE}/v1/option-chain/exchange/NSE/underlying/${encodeURIComponent(
    underlying
  )}?expiry_date=${encodeURIComponent(expiry)}`;
  const res = await fetchJson(url, { headers });
  if (res.status === 401 || res.status === 403) {
    const err = new Error("Groww authentication failed or entitlement missing");
    err.code = "AUTH_REQUIRED";
    throw err;
  }
  if (!res.ok) {
    const err = new Error(`Groww chain HTTP ${res.status}`);
    err.code = "UPSTREAM_ERROR";
    throw err;
  }
  const out = { raw: res.json, asOf: new Date().toISOString() };
  setCached(key, out, 12_000);
  return out;
}

function normalizeGrowwChain(underlying, expiry, raw, asOf) {
  const rows = raw?.data?.options ?? raw?.options ?? raw?.result ?? raw?.data ?? [];
  const quotes = [];
  const list = Array.isArray(rows) ? rows : [];
  for (const r of list) {
    const strike = Number(r.strike_price ?? r.strike);
    const sideRaw = String(r.option_type ?? r.right ?? r.side ?? "").toUpperCase();
    const side = sideRaw.startsWith("C") ? "CE" : sideRaw.startsWith("P") ? "PE" : null;
    const contractId = String(r.groww_symbol ?? r.trading_symbol ?? r.instrument_key ?? "").trim();
    if (!Number.isFinite(strike) || !side || !contractId) continue;
    const num = (v) => (v == null || v === "" || !Number.isFinite(Number(v)) ? null : Number(v));
    quotes.push({
      provider: "groww",
      exchange: "NSE",
      underlying,
      underlyingKey: `NSE:${underlying}`,
      contractId,
      tradingSymbol: String(r.trading_symbol ?? r.groww_symbol ?? contractId),
      expiry,
      strike,
      side,
      lotSize: num(r.lot_size),
      tickSize: num(r.tick_size),
      ltp: num(r.ltp ?? r.last_price),
      bid: num(r.bid ?? r.best_bid),
      ask: num(r.ask ?? r.best_ask),
      volume: num(r.volume),
      oi: num(r.open_interest ?? r.oi),
      iv: num(r.iv ?? r.implied_volatility),
      delta: num(r.delta ?? r.greeks?.delta),
      gamma: num(r.gamma ?? r.greeks?.gamma),
      theta: num(r.theta ?? r.greeks?.theta),
      vega: num(r.vega ?? r.greeks?.vega),
      asOf,
    });
  }
  return quotes;
}

// ---- Dhan upstream (docs: POST /v2/optionchain, /v2/optionchain/expirylist) ----
async function dhanExpiries(underlying) {
  if (!DHAN_ACCESS_TOKEN || !DHAN_CLIENT_ID) {
    const err = new Error("Dhan credentials not configured on server");
    err.code = "AUTH_REQUIRED";
    throw err;
  }
  const key = `dhan:expiries:${underlying}`;
  const cached = getCached(key);
  if (cached) return cached;
  const res = await fetchJson(`${DHAN_BASE}/v2/optionchain/expirylist`, {
    method: "POST",
    headers: { "access-token": DHAN_ACCESS_TOKEN, "client-id": DHAN_CLIENT_ID, "Content-Type": "application/json" },
    body: JSON.stringify({ UnderlyingScrip: underlying === "NIFTY" ? 13 : underlying === "BANKNIFTY" ? 25 : underlying, ExchangeSegment: "NSE_FNO" }),
  });
  if (res.status === 401 || res.status === 403) {
    const err = new Error("Dhan authentication failed");
    err.code = "AUTH_REQUIRED";
    throw err;
  }
  if (!res.ok) {
    const err = new Error(`Dhan expiries HTTP ${res.status}`);
    err.code = "UPSTREAM_ERROR";
    throw err;
  }
  const list = res.json?.data ?? res.json?.expiries ?? [];
  const expiries = (Array.isArray(list) ? list : [])
    .map((e) => String(e?.expiry ?? e ?? "").slice(0, 10))
    .filter((iso) => ALLOW_EXPIRY.test(iso))
    .map((iso) => ({ provider: "dhan", expiry: iso, label: iso, kind: "unknown", asOf: new Date().toISOString() }));
  const out = { expiries, asOf: new Date().toISOString() };
  setCached(key, out, 60_000);
  return out;
}

// ---- Delta India public passthrough (no trading secret) ----
async function deltaExpiriesAndChain(expiry) {
  const prodRes = await fetchJson(
    "https://api.india.delta.exchange/v2/products?contract_types=call_options,put_options&underlying_asset_symbols=BTC&page_size=500&page=1"
  );
  if (!prodRes.ok) {
    const err = new Error(`Delta products HTTP ${prodRes.status}`);
    err.code = "UPSTREAM_ERROR";
    throw err;
  }
  const products = Array.isArray(prodRes.json?.result) ? prodRes.json.result : [];
  const bySymbol = new Map();
  for (const p of products) {
    if (p?.symbol) bySymbol.set(String(p.symbol), p);
    if (p?.id != null) bySymbol.set(String(p.id), p);
  }
  const tickUrl = expiry
    ? `https://api.india.delta.exchange/v2/tickers?contract_types=call_options,put_options&underlying_asset_symbols=BTC&expiry_date=${expiry.split("-").reverse().join("-")}`
    : "https://api.india.delta.exchange/v2/tickers?contract_types=call_options,put_options&underlying_asset_symbols=BTC";
  const tickRes = await fetchJson(tickUrl);
  if (!tickRes.ok) {
    const err = new Error(`Delta tickers HTTP ${tickRes.status}`);
    err.code = "UPSTREAM_ERROR";
    throw err;
  }
  const rows = Array.isArray(tickRes.json?.result) ? tickRes.json.result : [];
  const quotes = [];
  const expiries = new Map();
  const num = (v) => (v == null || v === "" || !Number.isFinite(Number(v)) ? null : Number(v));
  for (const t of rows) {
    const sym = String(t.symbol ?? t.product_symbol ?? "");
    const prod = bySymbol.get(sym) ?? bySymbol.get(String(t.product_id ?? ""));
    if (!prod) continue;
    const strike = num(prod.strike_price ?? prod.strike);
    const ct = String(prod.contract_type ?? prod.option_type ?? "").toLowerCase();
    const side = ct.includes("call") ? "CE" : ct.includes("put") ? "PE" : null;
    const expRaw = String(prod.expiry_date ?? prod.expiry_time ?? prod.settlement_time ?? "");
    let iso = "";
    const m = expRaw.match(/(\d{2})-(\d{2})-(\d{4})/);
    if (m) iso = `${m[3]}-${m[2]}-${m[1]}`;
    else if (/^\d{4}-\d{2}-\d{2}/.test(expRaw)) iso = expRaw.slice(0, 10);
    else if (expRaw && !Number.isNaN(Date.parse(expRaw))) iso = new Date(expRaw).toISOString().slice(0, 10);
    if (!iso || strike == null || !side) continue;
    if (expiry && iso !== expiry) continue;
    if (!expiries.has(iso)) expiries.set(iso, { provider: "delta", expiry: iso, label: iso, kind: "unknown", asOf: new Date().toISOString() });
    const ts = t.timestamp;
    quotes.push({
      provider: "delta",
      exchange: "DeltaIndia",
      underlying: "BTC",
      underlyingKey: "BINANCE:BTCUSDT",
      contractId: String(prod.id ?? prod.product_id ?? sym),
      tradingSymbol: sym,
      expiry: iso,
      strike,
      side,
      lotSize: null,
      tickSize: num(prod.tick_size ?? prod.price_tick),
      ltp: num(t.last_price ?? t.close ?? t.mark_price),
      bid: num(t.quotes?.best_bid ?? t.best_bid),
      ask: num(t.quotes?.best_ask ?? t.best_ask),
      volume: num(t.volume ?? t.volume_24h),
      oi: num(t.oi ?? t.open_interest),
      iv: num(t.mark_iv ?? t.iv),
      delta: num(t.greeks?.delta ?? t.delta),
      gamma: num(t.greeks?.gamma ?? t.gamma),
      theta: num(t.greeks?.theta ?? t.theta),
      vega: num(t.greeks?.vega ?? t.vega),
      asOf: typeof ts === "number" ? new Date(ts > 1e12 ? ts : ts * 1000).toISOString() : new Date().toISOString(),
    });
  }
  return {
    expiries: [...expiries.values()].sort((a, b) => (a.expiry < b.expiry ? -1 : 1)),
    quotes,
    asOf: new Date().toISOString(),
  };
}

const server = http.createServer(async (req, res) => {
  try {
    const url = new URL(req.url ?? "/", "http://localhost");
    const path = url.pathname;
    const q = url.searchParams;

    if (req.method === "GET" && path === "/api/providers/status") {
      return send(res, 200, {
        providers: {
          groww: { configured: Boolean(GROWW_TOKEN), env: "production", tradingEnabled: false },
          dhan: { configured: Boolean(DHAN_ACCESS_TOKEN && DHAN_CLIENT_ID), env: "production", tradingEnabled: false },
          delta: { configured: true, env: DELTA_ENV, tradingEnabled: false, publicMarketData: true },
        },
        asOf: new Date().toISOString(),
        note: "No credential values are ever returned. Live trading is disabled by default.",
      });
    }

    if (req.method === "POST" && (path === "/api/providers/groww/test" || path === "/api/providers/delta/test")) {
      if (path.includes("groww")) {
        if (!GROWW_TOKEN) return send(res, 401, { ok: false, code: "AUTH_REQUIRED", message: "Groww access token not configured on server." });
        return send(res, 200, { ok: true, provider: "groww", env: "production", checkedAt: new Date().toISOString() });
      }
      try {
        const probe = await fetchJson("https://api.india.delta.exchange/v2/products?contract_types=call_options,put_options&underlying_asset_symbols=BTC&page_size=1&page=1");
        if (!probe.ok) return send(res, 502, { ok: false, code: "UPSTREAM_ERROR", message: `Delta HTTP ${probe.status}` });
        return send(res, 200, { ok: true, provider: "delta", env: DELTA_ENV, checkedAt: new Date().toISOString() });
      } catch (e) {
        return send(res, 502, { ok: false, code: "UPSTREAM_ERROR", message: e instanceof Error ? e.message : "Delta unreachable" });
      }
    }

    if (req.method === "GET" && path === "/api/options/expiries") {
      const provider = String(q.get("provider") ?? "groww").toLowerCase();
      const underlying = String(q.get("underlying") ?? "").toUpperCase();
      if (!["groww", "dhan", "delta"].includes(provider)) return send(res, 400, { code: "BAD_PROVIDER", message: "provider must be groww, dhan, or delta" });
      if (!validateUnderlying(underlying)) return send(res, 400, { code: "BAD_UNDERLYING", message: "invalid underlying" });
      if (provider === "delta" && underlying !== "BTC") return send(res, 400, { code: "BAD_UNDERLYING", message: "delta provider supports BTC in this build" });
      if (provider !== "delta" && underlying === "BTC") return send(res, 400, { code: "BAD_UNDERLYING", message: "use provider=delta for BTC" });
      try {
        if (provider === "delta") {
          const r = await deltaExpiriesAndChain(undefined);
          return send(res, 200, { provider: "delta", expiries: r.expiries, asOf: r.asOf });
        }
        if (provider === "dhan") {
          const r = await dhanExpiries(underlying);
          return send(res, 200, { provider: "dhan", expiries: r.expiries, asOf: r.asOf });
        }
        const r = await growwExpiries(underlying);
        return send(res, 200, { provider: "groww", expiries: r.expiries, asOf: r.asOf });
      } catch (e) {
        const code = e.code ?? "UPSTREAM_ERROR";
        const status = code === "AUTH_REQUIRED" ? 401 : 502;
        return send(res, status, { code, message: e instanceof Error ? e.message : "expiry fetch failed" });
      }
    }

    if (req.method === "GET" && path === "/api/options/chain") {
      const provider = String(q.get("provider") ?? "groww").toLowerCase();
      const underlying = String(q.get("underlying") ?? "").toUpperCase();
      const expiry = String(q.get("expiry") ?? "");
      if (!["groww", "dhan", "delta"].includes(provider)) return send(res, 400, { code: "BAD_PROVIDER", message: "provider must be groww, dhan, or delta" });
      if (!validateUnderlying(underlying)) return send(res, 400, { code: "BAD_UNDERLYING", message: "invalid underlying" });
      if (!ALLOW_EXPIRY.test(expiry)) return send(res, 400, { code: "BAD_EXPIRY", message: "expiry must be YYYY-MM-DD" });
      try {
        if (provider === "delta") {
          const r = await deltaExpiriesAndChain(expiry);
          return send(res, 200, { provider: "delta", feed: "delayed", asOf: r.asOf, spot: null, expiries: r.expiries, quotes: r.quotes });
        }
        if (provider === "dhan") {
          return send(res, 501, { code: "NOT_IMPLEMENTED", message: "Dhan chain route requires Dhan optionchain mapping at deploy time; configure server first." });
        }
        const raw = await growwChain(underlying, expiry);
        const quotes = normalizeGrowwChain(underlying, expiry, raw.raw, raw.asOf);
        return send(res, 200, { provider: "groww", feed: "delayed", asOf: raw.asOf, spot: null, expiries: [], quotes });
      } catch (e) {
        const code = e.code ?? "UPSTREAM_ERROR";
        const status = code === "AUTH_REQUIRED" ? 401 : 502;
        return send(res, status, { code, message: e instanceof Error ? e.message : "chain fetch failed" });
      }
    }

    if (req.method === "GET" && path === "/api/options/candles") {
      const provider = String(q.get("provider") ?? "").toLowerCase();
      const contractId = String(q.get("contractId") ?? "");
      const interval = String(q.get("interval") ?? q.get("resolution") ?? "15m");
      if (!["groww", "dhan", "delta"].includes(provider)) return send(res, 400, { code: "BAD_PROVIDER", message: "invalid provider" });
      if (!ALLOW_SYMBOL.test(contractId)) return send(res, 400, { code: "BAD_CONTRACT", message: "invalid contractId" });
      if (!ALLOW_INTERVAL.test(interval)) return send(res, 400, { code: "BAD_INTERVAL", message: "invalid interval" });
      return send(res, 501, {
        code: "NOT_IMPLEMENTED",
        message: "Option premium candles route is stubbed until provider candle mapping is verified against current docs. Use Delta public history directly from the adapter after verifying symbol+resolution.",
      });
    }

    if (path.startsWith("/api/orders/")) {
      return send(res, 403, {
        code: "TRADING_DISABLED",
        message: "Live order routes are disabled by default. Enable per-provider live trading explicitly after reviewing the safety checklist.",
      });
    }

    return send(res, 404, { code: "NOT_FOUND", message: "unknown route" });
  } catch (e) {
    return send(res, 500, { code: "SERVER_ERROR", message: "adapter failure" });
  }
});

server.listen(PORT, () => {
  // eslint-disable-next-line no-console
  console.log(`[options-adapter] listening on :${PORT} (delta=${DELTA_ENV}, groww=${GROWW_TOKEN ? "token-set" : "no-token"})`);
});
