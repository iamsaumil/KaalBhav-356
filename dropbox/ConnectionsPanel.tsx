import React, { useCallback, useEffect, useState } from "react";
import { KeyRound, PlugZap, ShieldAlert, Trash2 } from "lucide-react";

interface ProviderStatus {
  providers?: {
    groww?: { configured?: boolean; env?: string; tradingEnabled?: boolean };
    dhan?: { configured?: boolean; env?: string; tradingEnabled?: boolean };
    delta?: { configured?: boolean; env?: string; tradingEnabled?: boolean; publicMarketData?: boolean };
  };
  asOf?: string;
}

interface ConnectionsPanelProps {
  open: boolean;
  onClose: () => void;
  onToast: (t: { title: string; body?: string; tone: "info" | "success" | "warn" | "danger" }) => void;
}

async function postJson(url: string, body: Record<string, unknown>) {
  const ctrl = new AbortController();
  const t = window.setTimeout(() => ctrl.abort(), 8000);
  try {
    const res = await fetch(url, {
      method: "POST",
      headers: { "Content-Type": "application/json", Accept: "application/json" },
      body: JSON.stringify(body),
    });
    const json = (await res.json().catch(() => null)) as Record<string, unknown> | null;
    return { ok: res.ok, status: res.status, json };
  } finally {
    window.clearTimeout(t);
  }
}

export const ConnectionsPanel: React.FC<ConnectionsPanelProps> = ({ open, onClose, onToast }) => {
  const [status, setStatus] = useState<ProviderStatus | null>(null);
  const [statusError, setStatusError] = useState<string | null>(null);
  const [growwToken, setGrowwToken] = useState("");
  const [showGroww, setShowGroww] = useState(false);
  const [deltaKey, setDeltaKey] = useState("");
  const [deltaSecret, setDeltaSecret] = useState("");
  const [showDelta, setShowDelta] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [lastChecked, setLastChecked] = useState<Record<string, string>>({});

  const refreshStatus = useCallback(async () => {
    try {
      const ctrl = new AbortController();
      const t = window.setTimeout(() => ctrl.abort(), 6000);
      const res = await fetch("/api/providers/status", { signal: ctrl.signal, headers: { Accept: "application/json" } });
      window.clearTimeout(t);
      if (!res.ok) throw new Error(`status HTTP ${res.status}`);
      setStatus((await res.json()) as ProviderStatus);
      setStatusError(null);
    } catch {
      setStatus(null);
      setStatusError("Backend adapter unreachable. Start `node server/options-adapter.mjs` and proxy /api to it.");
    }
  }, []);

  useEffect(() => {
    if (!open) return;
    void refreshStatus();
    setGrowwToken("");
    setDeltaKey("");
    setDeltaSecret("");
    setShowGroww(false);
    setShowDelta(false);
  }, [open, refreshStatus]);

  if (!open) return null;

  const testGroww = async () => {
    setBusy("groww");
    const r = await postJson("/api/providers/groww/test", {});
    setBusy(null);
    if (r.ok) {
      setLastChecked((p) => ({ ...p, groww: new Date().toISOString() }));
      onToast({ title: "Groww connection OK", body: "Server-side token accepted.", tone: "success" });
    } else {
      const j = (r.json ?? {}) as { message?: string };
      onToast({ title: "Groww test failed", body: j.message ?? `HTTP ${r.status}`, tone: "danger" });
    }
    void refreshStatus();
  };

  const testDelta = async () => {
    setBusy("delta");
    const r = await postJson("/api/providers/delta/test", {});
    setBusy(null);
    if (r.ok) {
      setLastChecked((p) => ({ ...p, delta: new Date().toISOString() }));
      onToast({ title: "Delta connection OK", body: "Public market-data path verified.", tone: "success" });
    } else {
      const j = (r.json ?? {}) as { message?: string };
      onToast({ title: "Delta test failed", body: j.message ?? `HTTP ${r.status}`, tone: "danger" });
    }
    void refreshStatus();
  };

  const card = "rounded-xl border border-[var(--border-strong)] bg-[var(--bg-panel)] p-3";

  return (
    <div className="fixed inset-0 z-50 flex items-start justify-center overflow-y-auto bg-black/60 p-4" onClick={onClose}>
      <section
        className="flex max-h-[90vh] w-full max-w-[640px] flex-col overflow-hidden rounded-xl border border-[var(--border-strong)] bg-[var(--bg-canvas)] shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <header className="flex items-center justify-between border-b border-[var(--border-subtle)] px-4 py-3">
          <div>
            <h2 className="text-[14px] font-semibold text-[var(--text-primary)]">Settings → Data &amp; Broker Connections</h2>
            <p className="text-[10.5px] text-[var(--text-muted)]">
              Market-data connection and live-trading permission are separate. Trading stays OFF by default.
            </p>
          </div>
          <button type="button" onClick={onClose} className="rounded px-2 py-1 text-[11px] text-[var(--text-secondary)] hover:bg-[var(--bg-hover)]">
            Close
          </button>
        </header>

        <div className="flex-1 space-y-3 overflow-y-auto p-3">
          <div className="flex items-start gap-2 rounded-lg border border-[var(--warn)]/40 bg-[var(--warn-soft)]/30 p-2.5 text-[11px] text-[var(--text-secondary)]">
            <ShieldAlert className="mt-0.5 h-4 w-4 shrink-0 text-[var(--warn)]" />
            <span>
              Create API keys only at the provider (Groww / Delta India). Enter them here for the
              <b> server-side adapter only</b> — this app never stores secrets in browser storage,
              logs, bundles, or chat. Never paste credentials into the AI conversation.
            </span>
          </div>

          {statusError && (
            <div className="rounded-lg border border-[var(--bear)]/40 bg-[var(--bear-soft)]/20 p-2.5 text-[11px] text-[var(--text-secondary)]">
              {statusError}
            </div>
          )}

          <div className={card}>
            <div className="flex items-center justify-between">
              <h3 className="text-[12px] font-semibold text-[var(--text-primary)]">Groww (NSE/BSE options, stocks, indices)</h3>
              <span className="rounded bg-[var(--bg-elevated)] px-1.5 py-0.5 font-mono-num text-[9px] text-[var(--text-muted)]">
                {status?.providers?.groww?.configured ? "TOKEN SET (server)" : "NO TOKEN"}
              </span>
            </div>
            <label className="mt-2 block text-[10.5px] text-[var(--text-secondary)]">
              Current access token (session entry only — cleared on close)
              <div className="mt-1 flex gap-1.5">
                <input
                  type={showGroww ? "text" : "password"}
                  value={growwToken}
                  onChange={(e) => setGrowwToken(e.target.value)}
                  placeholder="Paste current Groww access token"
                  autoComplete="off"
                  className="w-full rounded border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-2 py-1.5 font-mono-num text-[11px]"
                />
                <button type="button" onClick={() => setShowGroww((v) => !v)} className="rounded border border-[var(--border-subtle)] px-2 text-[10px]">
                  {showGroww ? "Hide" : "Show"}
                </button>
              </div>
            </label>
            <div className="mt-2 flex flex-wrap items-center gap-1.5">
              <button
                type="button"
                disabled={busy === "groww"}
                onClick={testGroww}
                className="inline-flex items-center gap-1 rounded bg-[var(--accent)] px-2.5 py-1.5 text-[11px] font-semibold text-white disabled:opacity-50"
              >
                <PlugZap className="h-3 w-3" /> Test connection
              </button>
              <button
                type="button"
                onClick={() => {
                  setGrowwToken("");
                  onToast({ title: "Groww entry cleared", body: "Nothing is stored in the browser.", tone: "info" });
                }}
                className="inline-flex items-center gap-1 rounded border border-[var(--border-strong)] px-2.5 py-1.5 text-[11px] text-[var(--text-secondary)]"
              >
                <Trash2 className="h-3 w-3" /> Clear entry
              </button>
              {lastChecked.groww && (
                <span className="font-mono-num text-[9.5px] text-[var(--text-muted)]">last check {lastChecked.groww}</span>
              )}
            </div>
            <p className="mt-2 text-[10px] text-[var(--text-muted)]">
              Market data: option discovery/chain/quotes/premium candles when the server token is valid.
              Live trading permission: <b>OFF</b> (separate enablement + per-order confirmation required).
              If daily renewal applies to your auth method, reconnect here when expired.
            </p>
          </div>

          <div className={card}>
            <div className="flex items-center justify-between">
              <h3 className="text-[12px] font-semibold text-[var(--text-primary)]">Delta Exchange India (BTC options)</h3>
              <span className="rounded bg-[var(--bg-elevated)] px-1.5 py-0.5 font-mono-num text-[9px] text-[var(--text-muted)]">
                env: {status?.providers?.delta?.env ?? "production"}
              </span>
            </div>
            <p className="mt-1 text-[10.5px] text-[var(--text-secondary)]">
              Public market data works without account credentials. Account/order access additionally
              requires API key + secret with the right permissions, signed server-side.
            </p>
            <div className="mt-2 grid gap-1.5 sm:grid-cols-2">
              <label className="block text-[10.5px] text-[var(--text-secondary)]">
                API key (account features only)
                <input
                  type={showDelta ? "text" : "password"}
                  value={deltaKey}
                  onChange={(e) => setDeltaKey(e.target.value)}
                  autoComplete="off"
                  className="mt-1 w-full rounded border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-2 py-1.5 font-mono-num text-[11px]"
                />
              </label>
              <label className="block text-[10.5px] text-[var(--text-secondary)]">
                API secret (account features only)
                <input
                  type={showDelta ? "text" : "password"}
                  value={deltaSecret}
                  onChange={(e) => setDeltaSecret(e.target.value)}
                  autoComplete="off"
                  className="mt-1 w-full rounded border border-[var(--border-strong)] bg-[var(--bg-canvas)] px-2 py-1.5 font-mono-num text-[11px]"
                />
              </label>
            </div>
            <div className="mt-2 flex flex-wrap items-center gap-1.5">
              <button type="button" onClick={() => setShowDelta((v) => !v)} className="rounded border border-[var(--border-subtle)] px-2 py-1.5 text-[10.5px]">
                {showDelta ? "Hide" : "Show"}
              </button>
              <button
                type="button"
                disabled={busy === "delta"}
                onClick={testDelta}
                className="inline-flex items-center gap-1 rounded bg-[var(--accent)] px-2.5 py-1.5 text-[11px] font-semibold text-white disabled:opacity-50"
              >
                <PlugZap className="h-3 w-3" /> Test connection
              </button>
              <button
                type="button"
                onClick={() => {
                  setDeltaKey("");
                  setDeltaSecret("");
                  onToast({ title: "Delta entry cleared", body: "Nothing is stored in the browser.", tone: "info" });
                }}
                className="inline-flex items-center gap-1 rounded border border-[var(--border-strong)] px-2.5 py-1.5 text-[11px] text-[var(--text-secondary)]"
              >
                <Trash2 className="h-3 w-3" /> Clear entry
              </button>
              {lastChecked.delta && (
                <span className="font-mono-num text-[9.5px] text-[var(--text-muted)]">last check {lastChecked.delta}</span>
              )}
            </div>
            <p className="mt-2 flex items-center gap-1 text-[10px] text-[var(--text-muted)]">
              <KeyRound className="h-3 w-3" /> Never mix testnet and production credentials/hosts. Live trading permission: <b>OFF</b>.
            </p>
          </div>
        </div>
      </section>
    </div>
  );
};
