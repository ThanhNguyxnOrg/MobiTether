import { useMemo, useState } from "react";
import { Download, Link2, Lock, Network, Play, RefreshCw, Search, ShieldCheck, Terminal, Turtle, Unplug, Waves } from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { attachAndroidProxy, detachAndroidProxy, exportHarFile, startNetworkProxy } from "../api";
import type { ChaosPreset } from "../types";
import type { Workbench } from "../state/useWorkbench";
import { Badge, Button, EmptyState, PageHeader, Panel, Segmented, cn } from "../components/ui";
import { TrafficTable, splitUrl } from "./WorkbenchView";

const PRESETS: Array<{ id: ChaosPreset; title: string; body: string; icon: LucideIcon; meta: string }> = [
  { id: "clean_realistic", title: "Realistic", body: "Pass-through. No mocks, no delays, no tampering.", icon: ShieldCheck, meta: "0 rules · PoC-safe" },
  { id: "slow_3g", title: "Slow 3G", body: "Adds 800 ms latency to every request to surface spinners & timeouts.", icon: Turtle, meta: "+800 ms · all hosts" },
  { id: "flaky_backend_500", title: "Flaky backend", body: "Returns HTTP 500 for /api/ calls to exercise retry & error UI.", icon: Waves, meta: "500 on /api/*" },
  { id: "offline_drop", title: "Offline drop", body: "Kills connections to verify offline states and queues.", icon: Unplug, meta: "drop · all hosts" },
];

type TrafficFilter = "all" | "errors" | "pinned";

export function NetworkView({ wb }: { wb: Workbench }) {
  const [selected, setSelected] = useState<number | null>(null);
  const [filter, setFilter] = useState<TrafficFilter>("all");
  const [q, setQ] = useState("");
  const [proxyPid, setProxyPid] = useState<number | null>(null);
  const [busyProxy, setBusyProxy] = useState(false);
  const [androidAttached, setAndroidAttached] = useState(false);

  const handleStartProxy = async () => {
    setBusyProxy(true);
    try {
      const pid = await startNetworkProxy(8888);
      setProxyPid(pid);
      wb.notify("success", `mitmdump sidecar running on :8888 (pid ${pid}).`);
    } catch (err) {
      wb.notify("danger", `Failed to start proxy: ${String(err)}`);
    } finally {
      setBusyProxy(false);
    }
  };

  const handleToggleAndroidProxy = async () => {
    const dev = wb.selectedDevice;
    if (!dev || dev.platform !== "android") {
      wb.notify("info", "Select an Android device first to attach ADB reverse proxy.");
      return;
    }
    try {
      if (androidAttached) {
        const msg = await detachAndroidProxy(dev.id, 8888);
        setAndroidAttached(false);
        wb.notify("info", msg);
      } else {
        const msg = await attachAndroidProxy(dev.id, 8888);
        setAndroidAttached(true);
        wb.notify("success", msg);
      }
    } catch (err) {
      wb.notify("danger", `Android proxy error: ${String(err)}`);
    }
  };

  const handleExportHar = async () => {
    try {
      const count = await exportHarFile("./mobitether-session.har", true);
      wb.notify("success", `Exported ${count} redacted event(s) → ./mobitether-session.har`);
    } catch (err) {
      wb.notify("danger", `HAR export failed: ${String(err)}`);
    }
  };

  const events = useMemo(
    () =>
      wb.trafficEvents.filter((e) => {
        if (filter === "errors" && !(e.status >= 400)) return false;
        if (filter === "pinned" && !e.tls_pinned) return false;
        return !q || e.url.toLowerCase().includes(q.toLowerCase());
      }),
    [wb.trafficEvents, filter, q],
  );
  const ev = selected !== null ? events[selected] : null;

  return (
    <div className="flex h-full min-h-0 flex-col p-5">
      <PageHeader
        title="Network & Chaos Lab"
        description="mitmproxy-powered inspection with one-click chaos presets. TLS-pinned and MTProto connections are reported as not decrypted — never faked."
        actions={
          <>
            {proxyPid ? (
              <Badge tone="success" dot>Proxy :8888 · pid {proxyPid}</Badge>
            ) : (
              <Button icon={Play} onClick={() => void handleStartProxy()} disabled={busyProxy}>
                {busyProxy ? "Starting…" : "Start Proxy :8888"}
              </Button>
            )}
            <Button
              icon={Link2}
              variant={androidAttached ? "danger" : "secondary"}
              onClick={() => void handleToggleAndroidProxy()}
              disabled={wb.selectedDevice?.platform !== "android"}
            >
              {androidAttached ? "Detach ADB Proxy" : "Attach ADB Proxy"}
            </Button>
            <Button icon={Download} onClick={() => void handleExportHar()}>
              Export HAR
            </Button>
            <Button icon={RefreshCw} variant="primary" onClick={() => void wb.refreshTraffic()} disabled={wb.loadingTraffic}>
              Refresh traffic
            </Button>
          </>
        }
      />

      <div className="grid shrink-0 grid-cols-2 gap-3 xl:grid-cols-4">
        {PRESETS.map((p) => {
          const active = wb.activePreset === p.id;
          const safe = p.id === "clean_realistic";
          return (
            <button
              key={p.id}
              type="button"
              onClick={() => void wb.applyPreset(p.id)}
              className={cn(
                "group relative flex flex-col gap-2 rounded-lg border p-3.5 text-left transition-colors",
                active
                  ? safe
                    ? "border-success/50 bg-success/[0.07]"
                    : "border-warn/50 bg-warn/[0.07]"
                  : "border-line bg-surface hover:border-line-strong hover:bg-surface-2",
              )}
            >
              <div className="flex items-center justify-between">
                <span
                  className={cn(
                    "flex h-8 w-8 items-center justify-center rounded-lg",
                    active ? (safe ? "bg-success/15 text-success" : "bg-warn/15 text-warn") : "bg-surface-3 text-muted group-hover:text-fg",
                  )}
                >
                  <p.icon className="h-4 w-4" />
                </span>
                {active ? (
                  <Badge tone={safe ? "success" : "warn"} dot pulse={!safe}>
                    active
                  </Badge>
                ) : (
                  <span className="mono text-[10.5px] text-faint">{p.meta}</span>
                )}
              </div>
              <div>
                <p className="text-[13px] font-semibold text-fg">{p.title}</p>
                <p className="mt-0.5 text-[11.5px] leading-relaxed text-muted">{p.body}</p>
              </div>
            </button>
          );
        })}
      </div>

      {!wb.realisticMode && (
        <div className="mt-3 flex shrink-0 items-center gap-2 rounded-md border border-warn/30 bg-warn/[0.07] px-3 py-2 text-[12px] text-warn">
          <Waves className="h-4 w-4" />
          Chaos is active ({wb.activeRules} rule{wb.activeRules === 1 ? "" : "s"}). Recordings made now are labeled <span className="mono">standard</span>, not
          <span className="mono">realistic_poc</span>.
          <button type="button" className="ml-auto font-medium underline-offset-2 hover:underline" onClick={() => void wb.applyPreset("clean_realistic")}>
            Restore realistic
          </button>
        </div>
      )}

      <div className="network-results mt-4 flex min-h-0 flex-1 gap-4">
        <Panel
          className="min-w-0 flex-1"
          bodyClassName="min-h-0 overflow-auto"
          title={
            <span className="flex items-center gap-2">
              Traffic <span className="mono text-[11px] font-normal text-muted">{events.length}</span>
            </span>
          }
          icon={Network}
          actions={
            <>
              <div className="relative">
                <Search className="absolute left-2 top-1.5 h-3.5 w-3.5 text-faint" />
                <input aria-label="Filter traffic by URL" className="input h-6 w-40 pl-7 text-[11.5px]" placeholder="Filter URL" value={q} onChange={(e) => { setQ(e.target.value); setSelected(null); }} />
              </div>
              <Segmented<TrafficFilter>
                size="sm"
                value={filter}
                onChange={(v) => {
                  setFilter(v);
                  setSelected(null);
                }}
                options={[
                  { value: "all", label: "All" },
                  { value: "errors", label: "4xx/5xx" },
                  { value: "pinned", label: <><Lock className="h-3 w-3" />Pinned</> },
                ]}
              />
            </>
          }
        >
          {wb.trafficEvents.length === 0 ? (
            <EmptyState
              icon={Terminal}
              title="Sidecar not streaming yet"
              body={
                <>
                  Start <span className="mono text-fg-2">mobitether network start --port 8888</span>, point the device proxy at your machine, then refresh.
                </>
              }
              action={<Button icon={RefreshCw} onClick={() => void wb.refreshTraffic()}>Refresh</Button>}
            />
          ) : (
            <TrafficTable events={events} selected={selected} onSelect={setSelected} />
          )}
        </Panel>

        <Panel className="network-detail w-[280px] shrink-0" title="Request detail" bodyClassName="overflow-auto p-3.5">
          {!ev ? (
            <EmptyState icon={Network} title="Select a request" body="Inspect timing, status and honest TLS notes." />
          ) : (
            <div className="space-y-3 text-[12px]">
              <div>
                <p className="label">Request</p>
                <p className="mono mt-1 break-all text-fg">
                  <span className="font-semibold text-accent">{ev.method}</span> {splitUrl(ev.url).path || ev.url}
                </p>
                <p className="mono mt-0.5 text-muted">{splitUrl(ev.url).host}</p>
              </div>
              <dl className="grid grid-cols-2 gap-2">
                <DetailCell k="Status" v={ev.tls_pinned ? "not decrypted" : String(ev.status || "—")} />
                <DetailCell k="Duration" v={`${ev.duration_ms} ms`} />
                <DetailCell k="Kind" v={ev.kind} />
                <DetailCell k="Time" v={ev.timestamp ?? "—"} />
                <DetailCell k="Mocked" v={ev.mocked ? "yes" : "no"} />
                <DetailCell k="Chaos" v={ev.chaos_applied ?? "none"} />
              </dl>
              {ev.tls_pinned && (
                <div className="rounded-md border border-violet/30 bg-violet/10 p-2.5 text-violet">
                  <p className="flex items-center gap-1.5 font-semibold">
                    <Lock className="h-3.5 w-3.5" /> TLS pinning detected
                  </p>
                  <p className="mt-1 leading-relaxed">{ev.note}</p>
                </div>
              )}
              {!ev.tls_pinned && ev.note && <p className="text-muted">{ev.note}</p>}
            </div>
          )}
        </Panel>
      </div>
    </div>
  );
}

function DetailCell({ k, v }: { k: string; v: string }) {
  return (
    <div className="rounded-md border border-line bg-surface-2 px-2.5 py-1.5">
      <dt className="label text-[10px]">{k}</dt>
      <dd className="mono mt-0.5 truncate text-fg">{v}</dd>
    </div>
  );
}
