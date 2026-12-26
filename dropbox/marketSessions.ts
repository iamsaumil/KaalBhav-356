import type { Candle, FeedStatus, MarketSymbol, SessionQuote, Timeframe } from "../types";

export const IST_OFFSET_MS = 5.5 * 60 * 60 * 1000;
const NSE_OPEN_MIN = 9 * 60 + 15;
const NSE_CLOSE_MIN = 15 * 60 + 30;

export interface BarCountdownState {
  kind: "countdown" | "closed" | "delayed" | "stale" | "replay" | "hidden";
  text: string | null;
  remainingMs: number | null;
}

function istParts(ms: number) {
  const d = new Date(ms + IST_OFFSET_MS);
  return {
    y: d.getUTCFullYear(),
    m: d.getUTCMonth() + 1,
    day: d.getUTCDate(),
    dow: d.getUTCDay(),
    mins: d.getUTCHours() * 60 + d.getUTCMinutes(),
  };
}

export function istDayKey(ms: number): string {
  const p = istParts(ms);
  return `${p.y}-${String(p.m).padStart(2, "0")}-${String(p.day).padStart(2, "0")}`;
}

export function isNseTradingSessionNow(nowMs = Date.now()): boolean {
  const p = istParts(nowMs);
  if (p.dow < 1 || p.dow > 5) return false;
  return p.mins >= NSE_OPEN_MIN && p.mins < NSE_CLOSE_MIN;
}

export function isCryptoSymbol(m: MarketSymbol): boolean {
  return m.category === "crypto" || m.category === "perp" || m.id.startsWith("BINANCE:") || m.id.startsWith("CRYPTO:");
}

/** Previous *session* close: previous IST trading day for NSE, previous UTC day for crypto/others. */
export function getPreviousSessionClose(
  market: MarketSymbol,
  candles: Candle[]
): { price: number | null; time: number | null; source: "derived-sim" | null } {
  if (!candles || candles.length < 2) return { price: null, time: null, source: null };
  const last = candles[candles.length - 1];
  const useIst = Boolean(market.istSession || market.currency === "INR");
  const keyOf = (t: number) =>
    useIst ? istDayKey(t) : new Date(t).toISOString().slice(0, 10);
  const lastKey = keyOf(last.time);
  for (let i = candles.length - 2; i >= 0; i--) {
    if (keyOf(candles[i].time) !== lastKey) {
      const targetKey = keyOf(candles[i].time);
      // i is already the latest bar of the previous session when scanning backwards
      let end = i;
      while (end + 1 < candles.length && keyOf(candles[end + 1].time) === targetKey) end++;
      return { price: candles[end].close, time: candles[end].time, source: "derived-sim" };
    }
  }
  void last;
  // Fallback: prior candle is NOT a session close; return null to avoid mislabeling
  return { price: null, time: null, source: null };
}

export function getCurrentSessionHighLow(
  market: MarketSymbol,
  candles: Candle[]
): { high: number | null; low: number | null; sessionKey: string | null } {
  if (!candles || candles.length === 0) return { high: null, low: null, sessionKey: null };
  const useIst = Boolean(market.istSession || market.currency === "INR");
  const last = candles[candles.length - 1];
  const keyOf = (t: number) =>
    useIst ? istDayKey(t) : new Date(t).toISOString().slice(0, 10);
  const key = keyOf(last.time);
  let hi = -Infinity;
  let lo = Infinity;
  for (const c of candles) {
    if (keyOf(c.time) !== key) continue;
    if (c.high > hi) hi = c.high;
    if (c.low < lo) lo = c.low;
  }
  if (!Number.isFinite(hi) || !Number.isFinite(lo)) return { high: null, low: null, sessionKey: key };
  return { high: hi, low: lo, sessionKey: key };
}

const TF_MS: Record<Timeframe, number> = {
  "1m": 60_000,
  "5m": 300_000,
  "15m": 900_000,
  "1h": 3_600_000,
  "4h": 14_400_000,
  "1D": 86_400_000,
  "1W": 604_800_000,
};

export function getBarCountdownState(args: {
  market: MarketSymbol;
  timeframe: Timeframe;
  lastCandle: Candle | undefined;
  feedStatus: FeedStatus;
  quoteAsOf: number | null;
  replayActive: boolean;
  nowMs?: number;
}): BarCountdownState {
  const { market, timeframe, lastCandle, feedStatus, quoteAsOf, replayActive, nowMs = Date.now() } = args;
  if (replayActive) return { kind: "replay", text: "REPLAY", remainingMs: null };
  if (!lastCandle) return { kind: "hidden", text: null, remainingMs: null };
  // Stale: provider quote far behind bar close (SIM data older than 3 bars)
  const step = TF_MS[timeframe];
  const barEnd = lastCandle.time + step;
  const quoteAge = quoteAsOf != null ? nowMs - quoteAsOf : nowMs - lastCandle.time;
  if (feedStatus === "stale" || quoteAge > step * 4) {
    return { kind: "stale", text: "STALE", remainingMs: null };
  }
  // NSE closed -> no countdown (TradingView behavior)
  const isNse = Boolean(market.istSession);
  if (isNse && !isNseTradingSessionNow(nowMs)) {
    return { kind: "closed", text: "CLOSED", remainingMs: null };
  }
  if (feedStatus === "delayed") {
    return { kind: "delayed", text: "DELAYED", remainingMs: Math.max(0, barEnd - nowMs) };
  }
  const remaining = barEnd - nowMs;
  if (remaining <= 0) return { kind: "closed", text: "CLOSED", remainingMs: 0 };
  const s = Math.floor(remaining / 1000);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  const sec = s % 60;
  const text =
    h > 0
      ? `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(sec).padStart(2, "0")}`
      : `${String(m).padStart(2, "0")}:${String(sec).padStart(2, "0")}`;
  return { kind: "countdown", text, remainingMs: remaining };
}

export function buildSessionQuote(args: {
  market: MarketSymbol;
  candles: Candle[];
  bidAsk: { bid: number | null; ask: number | null; asOf: number | null } | null;
}): SessionQuote {
  const prev = getPreviousSessionClose(args.market, args.candles);
  const sess = getCurrentSessionHighLow(args.market, args.candles);
  return {
    prevClose: prev.price,
    prevCloseTime: prev.time,
    prevCloseSource: prev.price != null ? "derived-sim" : null,
    dayHigh: sess.high,
    dayLow: sess.low,
    daySessionKey: sess.sessionKey,
    bid: args.bidAsk?.bid ?? null,
    ask: args.bidAsk?.ask ?? null,
    bidAskTime: args.bidAsk?.asOf ?? null,
    bidAskSource: args.bidAsk?.bid != null && args.bidAsk?.ask != null ? "provider" : null,
  };
}

export function feedBadge(feed: FeedStatus): { label: string; tone: "live" | "delayed" | "sim" | "stale" } {
  if (feed === "live") return { label: "LIVE", tone: "live" };
  if (feed === "delayed") return { label: "DELAYED", tone: "delayed" };
  if (feed === "stale") return { label: "STALE", tone: "stale" };
  return { label: "SIM", tone: "sim" };
}
