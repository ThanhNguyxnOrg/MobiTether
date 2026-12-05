import { useMemo, useState } from "react";
import {
  AlertOctagon,
  Apple,
  Circle,
  FileArchive,
  Link2,
  Lock,
  MonitorPlay,
  MousePointerClick,
  Network,
  Play,
  RefreshCw,
  ScrollText,
  Search,
  Send,
  ShieldCheck,
  Smartphone,
  Video,
  Zap,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import type { CapabilityStatus, LogEntry, TrafficEvent } from "../types";
import { formatElapsed, type TimelineEvent, type TimelineKind, type Workbench } from "../state/useWorkbench";
import { Badge, Button, Dot, EmptyState, Field, Segmented, Switch, cn, type Tone } from "../components/ui";

export const CAPABILITY_META: Record<CapabilityStatus, { label: string; tone: Tone }> = {
  supported: { label: "Supported", tone: "success" },
  partial: { label: "Partial", tone: "warn" },
  remote_mac_required: { label: "Needs Remote Mac", tone: "info" },
  requires_debug_build: { label: "Debug build", tone: "violet" },
  missing_toolchain: { label: "Missing tool", tone: "warn" },
  unsupported: { label: "Unsupported", tone: "danger" },
};

/* ------------------------------------------------------------------------- */
/* Device stage                                                               */
/* ------------------------------------------------------------------------- */

function PhoneFrame({ wb }: { wb: Workbench }) {
  const d = wb.selectedDevice;
  const mirroring = wb.mirror && d && wb.mirror.deviceId === d.id;
  const mirrorCap = d?.capabilities.entries.find((e) => e.key === "screen_mirror");
  const isIos = d?.platform === "ios";

  return (
    <div className="relative mx-auto aspect-[9/19] w-full max-w-[190px] rounded-[30px] bg-[#263e33] p-[6px] shadow-[0_16px_32px_-16px_rgb(25_45_39/0.4)]">
      {/* hardware buttons */}
      <span className="absolute -left-[3px] top-[22%] h-8 w-[3px] rounded-l bg-[#2a2e36]" />
      <span className="absolute -left-[3px] top-[31%] h-12 w-[3px] rounded-l bg-[#2a2e36]" />
      <span className="absolute -right-[3px] top-[27%] h-16 w-[3px] rounded-r bg-[#2a2e36]" />
      <div className="phone-screen-grid relative flex h-full flex-col overflow-hidden rounded-[24px] ring-1 ring-black/10">
        {/* status bar */}
        <div className="mono flex h-7 shrink-0 items-center justify-between px-5 text-[9.5px] font-semibold text-fg-2">
          <span>{d?.platform === "ios" ? "iOS" : "Android"}</span>
          <span className={cn("absolute left-1/2 top-1.5 h-[18px] -translate-x-1/2 rounded-full bg-black", isIos ? "w-[70px]" : "w-2.5")} />
          <span className="flex items-center gap-1">
            {wb.recording && <span className="h-1.5 w-1.5 animate-rec-pulse rounded-full bg-rec" />}
            {d?.online ? "Ready" : "Offline"}
          </span>
        </div>

        <div className="flex flex-1 flex-col items-center justify-center gap-3 px-5 text-center">
          {!d ? (
            <>
              <Smartphone className="h-8 w-8 text-faint" />
              <p className="text-[12px] font-medium text-fg-2">No target</p>
              <p className="text-[10.5px] leading-relaxed text-muted">Connect a device via USB, boot an emulator, or tether a Remote Mac.</p>
            </>
          ) : mirroring ? (
            <>
              <div className="relative">
                <span className="absolute inset-0 animate-ping rounded-full bg-success/30" />
                <span className="relative flex h-11 w-11 items-center justify-center rounded-full bg-success/15 ring-1 ring-success/40">
                  <MonitorPlay className="h-5 w-5 text-success" />
                </span>
              </div>
              <p className="text-[12px] font-semibold text-fg">Mirroring live</p>
              <p className="text-[10.5px] leading-relaxed text-muted">
                Interactive control runs in the native scrcpy window — mouse &amp; keyboard go straight to the device.
              </p>
              <div className="mono space-y-0.5 text-[9.5px] text-fg-2">
                <div>pid {wb.mirror!.pid}</div>
                {wb.mirror!.showTouches && <div className="text-accent">● show touches</div>}
                {wb.mirror!.recordPath && <div className="text-rec">● REC → {wb.mirror!.recordPath.split("/").pop()}</div>}
              </div>
            </>
          ) : isIos && mirrorCap?.status !== "supported" ? (
            <>
              <Apple className="h-8 w-8 text-fg-2" />
              <p className="text-[12px] font-semibold text-fg">{CAPABILITY_META[mirrorCap?.status ?? "unsupported"].label}</p>
              <p className="text-[10.5px] leading-relaxed text-muted">{mirrorCap?.reason}</p>
              <Button size="sm" variant="secondary" onClick={() => wb.setView("tether")}>
                Tether Remote Mac
              </Button>
            </>
          ) : (
            <>
              <span className="flex h-11 w-11 items-center justify-center rounded-full bg-accent/15 ring-1 ring-accent/40">
                <Play className="ml-0.5 h-5 w-5 text-accent" />
              </span>
              <p className="text-[12px] font-semibold text-fg">{d.name}</p>
              <p className="text-[10.5px] leading-relaxed text-muted">
                {d.platform === "android"
                  ? "Start an interactive, recordable mirror with visible touch indicators."
                  : "Deep links and device control are available over USB."}
              </p>
              {d.platform === "android" && (
                <Button size="sm" variant="primary" icon={MonitorPlay} onClick={() => void wb.launchMirror()}>
                  Start mirror
                </Button>
              )}
            </>
          )}
        </div>
        <div className="mx-auto mb-2 h-1 w-24 rounded-full bg-fg/30" />
      </div>
    </div>
  );
}

function DeviceStage({ wb }: { wb: Workbench }) {
  const d = wb.selectedDevice;
  const isAndroid = d?.platform === "android";
  return (
      <div className="device-stage flex min-h-0 shrink-0 flex-col gap-4 overflow-y-auto">
      {/* device identity */}
      <div className="flex items-start justify-between gap-2">
        <div className="min-w-0">
          <div className="flex items-center gap-1.5">
            <h2 className="truncate text-[14px] font-semibold text-fg">{d?.name ?? "No device"}</h2>
            {d && <Dot tone={d.online ? "success" : "neutral"} />}
          </div>
          <p className="mono truncate text-[10.5px] text-muted">{d ? `${d.id} · ${d.transport}` : "—"}</p>
        </div>
        {d && (
          <div className="flex shrink-0 gap-1">
            <Badge tone={d.platform === "ios" ? "neutral" : "success"}>{d.platform === "ios" ? "iOS" : "Android"}</Badge>
            <Badge tone="info">{d.kind}</Badge>
          </div>
        )}
      </div>

      <PhoneFrame wb={wb} />

      {/* quick actions */}
      <div className="grid grid-cols-3 gap-1.5">
        <StageAction icon={MonitorPlay} label="Mirror" disabled={!isAndroid} onClick={() => void wb.launchMirror()} />
        <StageAction
          icon={ScrollText}
          label="Logcat"
          disabled={!isAndroid}
          busy={wb.loadingLogs}
          onClick={() => void wb.loadLogs()}
        />
        <StageAction
          icon={Circle}
          label={wb.recording ? "Stop" : "Record"}
          active={wb.recording}
          onClick={wb.toggleRecording}
        />
      </div>

      {/* deep link */}
      <div className="rounded-lg border border-line bg-surface p-3">
        <div className="mb-2 flex items-center gap-1.5">
          <Link2 className="h-3.5 w-3.5 text-muted" />
          <span className="text-[12px] font-semibold text-fg">Deep link</span>
        </div>
        <form
          className="flex gap-1.5"
          onSubmit={(e) => {
            e.preventDefault();
            void wb.sendDeeplink();
          }}
        >
          <input
            className="input mono flex-1 text-[11.5px]"
            value={wb.deeplinkUrl}
            onChange={(e) => wb.setDeeplinkUrl(e.target.value)}
            placeholder="myapp://path?query"
            aria-label="Deep link URL"
          />
          <Button type="submit" variant="primary" size="icon" icon={Send} disabled={!d} className="h-8 w-8" aria-label="Send deep link" />
        </form>
        <div className="mt-2 flex flex-wrap gap-1">
          {wb.recentDeeplinks.slice(0, 4).map((u) => (
            <button
              key={u}
              type="button"
              onClick={() => wb.setDeeplinkUrl(u)}
              className="mono max-w-full truncate rounded border border-line bg-bg px-1.5 py-0.5 text-[10px] text-muted hover:border-line-strong hover:text-fg"
            >
              {u}
            </button>
          ))}
        </div>
      </div>

      {/* capture settings */}
      {isAndroid && (
        <div className="space-y-2 rounded-lg border border-line bg-surface p-3">
          <div className="flex items-center gap-1.5">
            <Video className="h-3.5 w-3.5 text-muted" />
            <span className="text-[12px] font-semibold text-fg">Capture</span>
          </div>
          <Switch
            checked={wb.showTouches}
            onChange={wb.setShowTouches}
            label="Show touches"
            description="Renders finger taps in the recording — reviewers can follow the real user flow."
          />
          <Field label="Uncut MP4 recording">
            <input className="input mono text-[11.5px]" value={wb.recordPath} onChange={(e) => wb.setRecordPath(e.target.value)} />
          </Field>
        </div>
      )}
    </div>
  );
}

function StageAction({
  icon: Icon,
  label,
  onClick,
  disabled,
  busy,
  active,
}: {
  icon: LucideIcon;
  label: string;
  onClick: () => void;
  disabled?: boolean;
  busy?: boolean;
  active?: boolean;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled || busy}
      className={cn(
        "flex h-14 flex-col items-center justify-center gap-1 rounded-lg border text-[11px] font-medium transition-colors disabled:cursor-not-allowed disabled:opacity-40",
        active
          ? "border-rec/40 bg-rec/10 text-rec"
          : "border-line bg-surface text-fg-2 hover:border-line-strong hover:bg-surface-2 hover:text-fg",
      )}
    >
      <Icon className={cn("h-4 w-4", busy && "animate-spin", active && "fill-rec")} strokeWidth={1.9} />
      {label}
    </button>
  );
}

/* ------------------------------------------------------------------------- */
/* Inspector dock                                                             */
/* ------------------------------------------------------------------------- */

type InspectorTab = "timeline" | "console" | "network" | "capabilities";

const KIND_ICON: Record<TimelineKind, LucideIcon> = {
  session: Circle,
  action: MousePointerClick,
  log: ScrollText,
  network: Network,
  crash: AlertOctagon,
  export: FileArchive,
};

function TimelineTab({ wb }: { wb: Workbench }) {
  const events = wb.timeline;
  if (events.length === 0) {
    return (
      <EmptyState
        icon={Circle}
        title="Your next reproduction starts here"
        body="Start a session, trigger the issue, then capture logs and traffic. Keep the evidence together on one timeline."
        action={
          <Button variant="rec" icon={Circle} onClick={wb.toggleRecording} kbd="⌘⇧R">
            Start recording
          </Button>
        }
      />
    );
  }
  const origin = wb.sessionStart ?? events[0].at;
  return (
    <ol className="relative px-4 py-3">
      <span className="absolute bottom-3 left-[27px] top-3 w-px bg-line" />
      {events.map((e: TimelineEvent) => {
        const Icon = KIND_ICON[e.kind];
        return (
          <li key={e.id} className="relative flex animate-slide-up gap-3 py-1.5">
            <span
              className={cn(
                "relative z-10 mt-0.5 flex h-6 w-6 shrink-0 items-center justify-center rounded-full bg-surface ring-1",
                e.tone === "danger" && "text-danger ring-danger/40",
                e.tone === "success" && "text-success ring-success/40",
                e.tone === "warn" && "text-warn ring-warn/40",
                e.tone === "accent" && "text-accent ring-accent/40",
                e.tone === "info" && "text-info ring-info/40",
                e.tone === "violet" && "text-violet ring-violet/40",
                e.tone === "neutral" && "text-muted ring-line-strong",
              )}
            >
              <Icon className="h-3 w-3" strokeWidth={2.2} />
            </span>
            <div className="min-w-0 flex-1 rounded-md px-2 py-1 hover:bg-surface-2">
              <div className="flex items-baseline gap-2">
                <span className="mono text-[10.5px] text-muted">+{formatElapsed(e.at - origin)}</span>
                <span className={cn("text-[12.5px] font-medium", e.tone === "danger" ? "text-danger" : "text-fg")}>{e.title}</span>
              </div>
              {e.detail && <p className="mono mt-0.5 truncate text-[11px] text-muted">{e.detail}</p>}
            </div>
          </li>
        );
      })}
    </ol>
  );
}

const LEVEL_TONE: Record<LogEntry["level"], string> = {
  verbose: "text-faint",
  debug: "text-muted",
  info: "text-info",
  warn: "text-warn",
  error: "text-danger",
  fatal: "text-danger",
};

type LevelFilter = "all" | "warn" | "error" | "crash";

function ConsoleTab({ wb }: { wb: Workbench }) {
  const [filter, setFilter] = useState<LevelFilter>("all");
  const [q, setQ] = useState("");
  const rows = useMemo(() => {
    const needle = q.toLowerCase();
    return wb.logs.filter((l) => {
      if (filter === "crash" && !l.is_crash) return false;
      if (filter === "error" && !(l.level === "error" || l.level === "fatal")) return false;
      if (filter === "warn" && !(l.level === "warn" || l.level === "error" || l.level === "fatal")) return false;
      return !needle || `${l.tag} ${l.message}`.toLowerCase().includes(needle);
    });
  }, [wb.logs, filter, q]);

  return (
    <div className="flex h-full flex-col">
      <div className="flex items-center gap-2 border-b border-line px-3 py-2">
        <div className="relative flex-1">
          <Search className="absolute left-2 top-2 h-3.5 w-3.5 text-faint" />
          <input className="input h-7 pl-7 text-[12px]" value={q} onChange={(e) => setQ(e.target.value)} placeholder="Filter by tag or message" />
        </div>
        <Segmented<LevelFilter>
          size="sm"
          value={filter}
          onChange={setFilter}
          options={[
            { value: "all", label: "All" },
            { value: "warn", label: "Warn+" },
            { value: "error", label: "Error" },
            { value: "crash", label: <>Crash{wb.stats.crashes > 0 && <span className="text-danger">{wb.stats.crashes}</span>}</> },
          ]}
        />
        <Button size="sm" icon={RefreshCw} onClick={() => void wb.loadLogs()} disabled={wb.selectedDevice?.platform !== "android"}>
          Capture
        </Button>
      </div>
      <div className="mono min-h-0 flex-1 overflow-auto text-[11.5px]">
        {wb.logs.length === 0 ? (
          <EmptyState
            icon={ScrollText}
            title="No logs captured"
            body="Capture Logcat from the active Android target. Crashes and ANRs are detected automatically and pinned to the timeline."
            action={
              <Button variant="primary" icon={ScrollText} onClick={() => void wb.loadLogs()} disabled={wb.selectedDevice?.platform !== "android"}>
                Capture Logcat
              </Button>
            }
          />
        ) : (
          rows.map((l, i) => (
            <div
              key={i}
              className={cn(
                "grid grid-cols-[132px_44px_150px_1fr] gap-2 border-b border-line/50 px-3 py-[5px] hover:bg-surface-2",
                l.is_crash && "border-l-2 border-l-danger bg-danger/[0.07]",
              )}
            >
              <span className="text-faint">{l.timestamp ?? "—"}</span>
              <span className={cn("font-semibold uppercase", LEVEL_TONE[l.level])}>{l.level.slice(0, 1)}</span>
              <span className="truncate text-fg-2">{l.tag}</span>
              <span className={cn("break-words", l.is_crash ? "text-danger" : "text-fg")}>{l.message}</span>
            </div>
          ))
        )}
      </div>
    </div>
  );
}

function statusTone(e: TrafficEvent): string {
  if (e.tls_pinned) return "text-violet";
  if (e.status === 0) return "text-muted";
  if (e.status >= 500) return "text-danger";
  if (e.status >= 400) return "text-warn";
  return "text-success";
}

export function splitUrl(url: string): { host: string; path: string } {
  try {
    const u = new URL(url);
    return { host: u.host, path: `${u.pathname}${u.search}` };
  } catch {
    return { host: url, path: "" };
  }
}

export function TrafficTable({
  events,
  selected,
  onSelect,
  compact = false,
}: {
  events: TrafficEvent[];
  selected: number | null;
  onSelect: (i: number) => void;
  compact?: boolean;
}) {
  const max = Math.max(1, ...events.map((e) => e.duration_ms));
  return (
    <div className="mono text-[11.5px]">
      <div className="sticky top-0 z-10 grid grid-cols-[56px_48px_1fr_150px] gap-2 border-b border-line bg-surface px-3 py-1.5 text-[10px] uppercase tracking-wider text-faint">
        <span>Method</span>
        <span>Status</span>
        <span>Request</span>
        <span>Waterfall</span>
      </div>
      {events.map((e, i) => {
        const { host, path } = splitUrl(e.url);
        return (
          <button
            key={i}
            type="button"
            onClick={() => onSelect(i)}
            className={cn(
              "grid w-full grid-cols-[56px_48px_1fr_150px] items-center gap-2 border-b border-line/50 px-3 text-left hover:bg-surface-2",
              compact ? "py-1" : "py-1.5",
              selected === i && "bg-accent/10 hover:bg-accent/10",
            )}
          >
            <span className="font-semibold text-fg-2">{e.method}</span>
            <span className={cn("font-semibold", statusTone(e))}>{e.tls_pinned ? <Lock className="h-3 w-3" /> : e.status || "—"}</span>
            <span className="flex min-w-0 items-center gap-1.5">
              <span className="truncate text-fg">{path || host}</span>
              <span className="hidden shrink-0 truncate text-faint xl:inline">{path ? host : ""}</span>
              {e.tls_pinned && <Badge tone="violet">TLS pinned</Badge>}
              {e.mocked && <Badge tone="warn">mock</Badge>}
              {e.chaos_applied && <Badge tone="warn">{e.chaos_applied}</Badge>}
            </span>
            <span className="flex items-center gap-2">
              <span className="relative h-1.5 flex-1 overflow-hidden rounded-full bg-surface-3">
                <span
                  className={cn(
                    "absolute inset-y-0 left-0 rounded-full",
                    e.tls_pinned ? "bg-violet" : e.status >= 400 ? "bg-warn" : "bg-info",
                  )}
                  style={{ width: `${Math.max(3, (e.duration_ms / max) * 100)}%` }}
                />
              </span>
              <span className="w-16 shrink-0 whitespace-nowrap text-right text-muted">{e.duration_ms} ms</span>
            </span>
          </button>
        );
      })}
    </div>
  );
}

function NetworkTab({ wb }: { wb: Workbench }) {
  const [selected, setSelected] = useState<number | null>(null);
  const ev = selected !== null ? wb.trafficEvents[selected] : null;
  return (
    <div className="flex h-full flex-col">
      <div className="flex items-center gap-2 border-b border-line px-3 py-2">
        {wb.realisticMode ? (
          <Badge tone="success" icon={ShieldCheck}>Realistic · no mocks</Badge>
        ) : (
          <Badge tone="warn" icon={Zap}>Chaos · {wb.activePreset.replaceAll("_", " ")}</Badge>
        )}
        {wb.stats.pinned > 0 && <Badge tone="violet" icon={Lock}>{wb.stats.pinned} pinned, not decrypted</Badge>}
        <div className="flex-1" />
        <Button size="sm" icon={RefreshCw} onClick={() => void wb.refreshTraffic()}>
          Refresh
        </Button>
      </div>
      <div className="min-h-0 flex-1 overflow-auto">
        {wb.trafficEvents.length === 0 ? (
          <EmptyState
            icon={Network}
            title="No traffic captured"
            body="Start the mitmproxy sidecar (`mobitether network start`) and route the device through it. Pinned or MTProto connections are reported honestly, never faked."
            action={<Button icon={RefreshCw} onClick={() => void wb.refreshTraffic()}>Load events</Button>}
          />
        ) : (
          <TrafficTable events={wb.trafficEvents} selected={selected} onSelect={setSelected} compact />
        )}
      </div>
      {ev && (
        <div className="max-h-40 shrink-0 overflow-auto border-t border-line bg-surface-2 px-3 py-2.5 text-[11.5px]">
          <p className="mono break-all text-fg">
            <span className="font-semibold text-accent">{ev.method}</span> {ev.url}
          </p>
          <p className="mt-1 text-muted">
            {ev.timestamp} · {ev.kind} · {ev.duration_ms} ms {ev.status ? `· HTTP ${ev.status}` : ""}
          </p>
          {ev.note && <p className="mt-1.5 rounded border border-violet/30 bg-violet/10 px-2 py-1.5 text-violet">{ev.note}</p>}
        </div>
      )}
    </div>
  );
}

function CapabilitiesTab({ wb }: { wb: Workbench }) {
  const entries = wb.selectedDevice?.capabilities.entries ?? [];
  if (!entries.length) {
    return <EmptyState icon={ShieldCheck} title="Select a device" body="The Honest Capability Matrix explains exactly what works on this target and why." />;
  }
  return (
    <div className="divide-y divide-line">
      {entries.map((e) => (
        <div key={e.key} className="flex gap-3 px-4 py-3">
          <div className="min-w-0 flex-1">
            <p className="text-[12.5px] font-medium text-fg">{e.label}</p>
            <p className="mt-0.5 text-[11.5px] leading-relaxed text-muted">{e.reason}</p>
            {e.remediation && <p className="mt-1 text-[11.5px] text-accent">→ {e.remediation}</p>}
          </div>
          <Badge tone={CAPABILITY_META[e.status].tone} dot>
            {CAPABILITY_META[e.status].label}
          </Badge>
        </div>
      ))}
    </div>
  );
}

function InspectorDock({ wb }: { wb: Workbench }) {
  const [tab, setTab] = useState<InspectorTab>("timeline");
  const tabs: Array<{ id: InspectorTab; label: string; icon: LucideIcon; count?: number; alert?: boolean }> = [
    { id: "timeline", label: "Timeline", icon: Circle, count: wb.timeline.length },
    { id: "console", label: "Console", icon: ScrollText, count: wb.logs.length, alert: wb.stats.crashes > 0 },
    { id: "network", label: "Network", icon: Network, count: wb.trafficEvents.length, alert: wb.stats.pinned > 0 },
    { id: "capabilities", label: "Capabilities", icon: ShieldCheck },
  ];
  return (
    <div className="inspector-panel flex min-h-0 min-w-0 flex-1 flex-col bg-surface">
      <div role="tablist" aria-label="Device inspector" className="inspector-tabs flex h-12 shrink-0 items-end gap-0.5 border-b border-line bg-surface px-2">
        {tabs.map((t) => (
          <button
            key={t.id}
            type="button"
            role="tab"
            id={`inspector-tab-${t.id}`}
            aria-selected={tab === t.id}
            aria-controls="inspector-content"
            tabIndex={tab === t.id ? 0 : -1}
            onKeyDown={(e) => {
              const index = tabs.findIndex((item) => item.id === t.id);
              const next = e.key === "ArrowRight" ? (index + 1) % tabs.length
                : e.key === "ArrowLeft" ? (index + tabs.length - 1) % tabs.length
                : e.key === "Home" ? 0 : e.key === "End" ? tabs.length - 1 : -1;
              if (next < 0) return;
              e.preventDefault();
              setTab(tabs[next].id);
              document.getElementById(`inspector-tab-${tabs[next].id}`)?.focus();
            }}
            onClick={() => setTab(t.id)}
            className={cn(
              "relative flex h-9 items-center gap-1.5 px-3 text-[12.5px] font-medium transition-colors",
              tab === t.id ? "text-fg" : "text-muted hover:text-fg-2",
            )}
          >
            <t.icon className="h-3.5 w-3.5" strokeWidth={2} />
            {t.label}
            {t.count !== undefined && t.count > 0 && (
              <span className={cn("mono rounded px-1 text-[10px]", t.alert ? "bg-danger/15 text-danger" : "bg-surface-3 text-muted")}>
                {t.count}
              </span>
            )}
            {tab === t.id && <span className="absolute inset-x-2 -bottom-px h-[2px] rounded-full bg-accent" />}
          </button>
        ))}
      </div>
      <div id="inspector-content" role="tabpanel" tabIndex={0} aria-labelledby={`inspector-tab-${tab}`} className="min-h-0 flex-1 overflow-auto bg-surface">
        {tab === "timeline" && <TimelineTab wb={wb} />}
        {tab === "console" && <ConsoleTab wb={wb} />}
        {tab === "network" && <NetworkTab wb={wb} />}
        {tab === "capabilities" && <CapabilitiesTab wb={wb} />}
      </div>
    </div>
  );
}

export function WorkbenchView({ wb }: { wb: Workbench }) {
  return (
    <div className="workbench-page flex min-h-full flex-col">
      <div className="workspace-heading flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="mb-2 text-[10px] font-semibold uppercase tracking-[.16em] text-accent">Device workspace</p>
          <h1 className="text-[28px] font-semibold leading-tight tracking-[-.035em]">Workbench</h1>
          <p className="mt-2 text-[13px] text-muted">One device. Every signal. A reproducible result.</p>
        </div>
        <Button variant="secondary" icon={FileArchive} onClick={() => wb.setView("repro")}>Build PoC bundle</Button>
      </div>
      <div className="workbench-layout flex min-h-0 flex-1">
        <DeviceStage wb={wb} />
        <div className="workbench-inspector flex min-w-0 flex-1 flex-col">
          <StatsStrip wb={wb} />
          <InspectorDock wb={wb} />
          <div className="mt-4 flex items-center gap-2 text-[11px] leading-relaxed text-muted"><ShieldCheck className="h-3.5 w-3.5 shrink-0" />{wb.realisticMode ? "Realistic mode · no mocks or proxy tampering configured." : "Chaos mode · injected conditions are included in your evidence."}</div>
        </div>
      </div>
    </div>
  );
}

function StatsStrip({ wb }: { wb: Workbench }) {
  const items: Array<{ label: string; value: string | number; tone?: string; onClick?: () => void }> = [
    { label: "Session", value: wb.recording ? "Recording" : wb.timeline.length ? "Captured" : "Idle", tone: wb.recording ? "text-rec" : undefined },
    { label: "Crashes", value: wb.stats.crashes, tone: wb.stats.crashes ? "text-danger" : undefined },
    { label: "Errors", value: wb.stats.errors, tone: wb.stats.errors ? "text-warn" : undefined },
    { label: "Failed requests", value: wb.stats.failedRequests, tone: wb.stats.failedRequests ? "text-warn" : undefined },
    { label: "TLS pinned", value: wb.stats.pinned, tone: wb.stats.pinned ? "text-violet" : undefined },
  ];
  return (
    <div className="stats-strip shrink-0">
      {items.map((it) => (
        <div key={it.label} className="stat-card">
          <p className="text-[11px] text-muted">{it.label}</p>
          <p className={cn("mono mt-2 text-[22px] font-medium tracking-tight text-fg", it.tone)}>{it.value}</p>
        </div>
      ))}
    </div>
  );
}
