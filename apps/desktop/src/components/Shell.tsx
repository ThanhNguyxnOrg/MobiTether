import { useEffect, useRef, useState } from "react";
import {
  Activity,
  Apple,
  Check,
  ChevronDown,
  CircleAlert,
  CircleCheck,
  Command,
  FileArchive,
  FlaskConical,
  Info,
  Laptop,
  LayoutPanelLeft,
  Network,
  RefreshCw,
  Search,
  ShieldCheck,
  Smartphone,
  Stethoscope,
  TriangleAlert,
  X,
  Zap,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import { version } from "../../package.json";
import { isPreviewRuntime } from "../api";
import type { Device } from "../types";
import { formatElapsed, type View, type Workbench } from "../state/useWorkbench";
import { Badge, Dot, Kbd, cn } from "./ui";

export const NAV: Array<{ id: View; label: string; icon: LucideIcon; shortcut: string }> = [
  { id: "workbench", label: "Workbench", icon: LayoutPanelLeft, shortcut: "1" },
  { id: "repro", label: "Repro & PoC Studio", icon: FileArchive, shortcut: "2" },
  { id: "network", label: "Network & Chaos Lab", icon: Network, shortcut: "3" },
  { id: "oracle", label: "Oracle & Recipe Studio", icon: FlaskConical, shortcut: "4" },
  { id: "environment", label: "Environment", icon: Stethoscope, shortcut: "5" },
  { id: "tether", label: "Remote Mac Tether", icon: Laptop, shortcut: "6" },
];

export function PlatformIcon({ device, className }: { device: Pick<Device, "platform">; className?: string }) {
  const Icon = device.platform === "ios" ? Apple : Smartphone;
  return <Icon className={cn("h-3.5 w-3.5", className)} strokeWidth={2} />;
}

export function IconRail({ wb }: { wb: Workbench }) {
  return (
    <aside className="flex w-[52px] shrink-0 flex-col items-center gap-1 border-r border-line bg-surface py-2.5">
      <div
        className="mb-2 flex h-10 w-10 items-center justify-center rounded-lg"
        title="MobiTether"
      >
        <img
          src="/logo.png"
          alt="MobiTether"
          className="h-9 w-9 object-contain drop-shadow-[0_0_8px_rgba(56,189,248,0.35)]"
        />
      </div>
      {NAV.map((n) => {
        const active = wb.view === n.id;
        const badge =
          n.id === "network" && !wb.realisticMode
            ? "warn"
            : n.id === "workbench" && wb.stats.crashes > 0
              ? "danger"
              : n.id === "tether" && wb.remoteState === "connected"
                ? "success"
                : null;
        return (
          <button
            key={n.id}
            type="button"
            onClick={() => wb.setView(n.id)}
            className={cn(
              "group relative flex h-9 w-9 items-center justify-center rounded-lg transition-colors",
              active ? "bg-surface-3 text-fg" : "text-muted hover:bg-surface-2 hover:text-fg",
            )}
            aria-label={n.label}
          >
            {active && <span className="absolute -left-2 h-5 w-[3px] rounded-r bg-gradient-to-b from-info via-accent to-violet" />}
            <n.icon className="h-[17px] w-[17px]" strokeWidth={1.9} />
            {badge && (
              <span
                className={cn(
                  "absolute right-1.5 top-1.5 h-1.5 w-1.5 rounded-full ring-2 ring-surface",
                  badge === "warn" && "bg-warn",
                  badge === "danger" && "bg-danger",
                  badge === "success" && "bg-success",
                )}
              />
            )}
            <span className="pointer-events-none absolute left-11 z-50 flex items-center gap-2 whitespace-nowrap rounded-md border border-line-strong bg-surface-3 px-2 py-1 text-[11.5px] font-medium text-fg opacity-0 shadow-xl transition-opacity group-hover:opacity-100">
              {n.label}
              <Kbd>⌘{n.shortcut}</Kbd>
            </span>
          </button>
        );
      })}
      <div className="flex-1" />
      <button
        type="button"
        onClick={() => wb.setView("environment")}
        className="flex h-9 w-9 items-center justify-center rounded-lg text-muted hover:bg-surface-2 hover:text-fg"
        title="Environment health"
      >
        <Activity className="h-4 w-4" />
      </button>
    </aside>
  );
}

function DeviceSwitcher({ wb }: { wb: Workbench }) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  const d = wb.selectedDevice;

  useEffect(() => {
    if (!open) return;
    const close = (e: MouseEvent) => {
      if (ref.current && !ref.current.contains(e.target as Node)) setOpen(false);
    };
    window.addEventListener("mousedown", close);
    return () => window.removeEventListener("mousedown", close);
  }, [open]);

  return (
    <div ref={ref} className="relative">
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        className="flex h-8 min-w-[240px] items-center gap-2 rounded-md border border-line bg-surface-2 pl-2 pr-1.5 text-left hover:border-line-strong"
      >
        {d ? (
          <>
            <span className="flex h-5 w-5 items-center justify-center rounded bg-surface-3 text-fg-2">
              <PlatformIcon device={d} className="h-3 w-3" />
            </span>
            <span className="min-w-0 flex-1">
              <span className="block truncate text-[12.5px] font-medium leading-tight text-fg">{d.name}</span>
            </span>
            <span className="mono text-[10.5px] text-muted">{d.os_version}</span>
            <Dot tone={d.online ? "success" : "neutral"} />
          </>
        ) : (
          <span className="flex-1 text-[12.5px] text-muted">No device connected</span>
        )}
        <ChevronDown className="h-3.5 w-3.5 text-muted" />
      </button>
      {open && (
        <div className="absolute left-0 top-9 z-50 w-[340px] animate-pop-in overflow-hidden rounded-lg border border-line-strong bg-surface-2 shadow-2xl shadow-black/60">
          <div className="flex items-center justify-between border-b border-line px-3 py-2">
            <span className="label">Targets · {wb.devices.length}</span>
            <button
              type="button"
              onClick={() => void wb.refreshDevices()}
              className="flex items-center gap-1 text-[11px] text-muted hover:text-fg"
            >
              <RefreshCw className={cn("h-3 w-3", wb.loadingDevices && "animate-spin")} /> Rescan
            </button>
          </div>
          <div className="max-h-72 overflow-auto p-1">
            {wb.devices.length === 0 && (
              <p className="px-3 py-6 text-center text-[12px] text-muted">
                No devices found. Plug in a device via USB, start an emulator, or tether a Remote Mac.
              </p>
            )}
            {wb.devices.map((dev) => (
              <button
                key={dev.id}
                type="button"
                onClick={() => {
                  wb.setSelectedDeviceId(dev.id);
                  setOpen(false);
                }}
                className={cn(
                  "flex w-full items-center gap-2.5 rounded-md px-2 py-2 text-left hover:bg-surface-3",
                  dev.id === d?.id && "bg-surface-3",
                )}
              >
                <span className="flex h-7 w-7 items-center justify-center rounded-md bg-bg text-fg-2 ring-1 ring-line">
                  <PlatformIcon device={dev} />
                </span>
                <span className="min-w-0 flex-1">
                  <span className="block truncate text-[12.5px] font-medium text-fg">{dev.name}</span>
                  <span className="mono block truncate text-[10.5px] text-muted">
                    {dev.id} · {dev.transport}
                  </span>
                </span>
                <Badge tone={dev.kind === "physical" ? "info" : "neutral"}>{dev.kind}</Badge>
                {dev.id === d?.id && <Check className="h-3.5 w-3.5 text-accent" />}
              </button>
            ))}
          </div>
          <button
            type="button"
            onClick={() => {
              wb.setView("tether");
              setOpen(false);
            }}
            className="flex w-full items-center gap-2 border-t border-line px-3 py-2 text-[12px] text-fg-2 hover:bg-surface-3"
          >
            <Laptop className="h-3.5 w-3.5" /> Tether a Remote Mac for iOS Simulator…
          </button>
        </div>
      )}
    </div>
  );
}

function RecordButton({ wb }: { wb: Workbench }) {
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    if (!wb.recording) return;
    const t = window.setInterval(() => setNow(Date.now()), 100);
    return () => window.clearInterval(t);
  }, [wb.recording]);

  if (wb.recording && wb.sessionStart) {
    return (
      <button
        type="button"
        onClick={wb.toggleRecording}
        className="flex h-8 items-center gap-2 rounded-md bg-rec/12 pl-2.5 pr-2 text-rec ring-1 ring-inset ring-rec/40 hover:bg-rec/20"
        title="Stop Flight Recorder (⌘⇧R)"
      >
        <span className="h-2 w-2 animate-rec-pulse rounded-full bg-rec" />
        <span className="mono text-[12px] font-semibold">{formatElapsed(now - wb.sessionStart)}</span>
        <span className="rounded bg-rec px-1.5 py-px text-[10px] font-bold uppercase tracking-wider text-white">Stop</span>
      </button>
    );
  }
  return (
    <button
      type="button"
      onClick={wb.toggleRecording}
      className="flex h-8 items-center gap-2 rounded-md border border-line bg-surface-2 px-2.5 text-[12.5px] font-medium text-fg hover:border-rec/50 hover:text-rec"
      title="Start Flight Recorder (⌘⇧R)"
    >
      <span className="h-2 w-2 rounded-full bg-rec" />
      Record
    </button>
  );
}

export function TopBar({ wb, onOpenPalette }: { wb: Workbench; onOpenPalette: () => void }) {
  return (
    <header className="flex h-12 shrink-0 items-center gap-2.5 border-b border-line bg-surface px-3">
      <DeviceSwitcher wb={wb} />

      <button
        type="button"
        onClick={() => wb.setView("network")}
        className={cn(
          "flex h-8 items-center gap-1.5 rounded-md px-2.5 text-[12px] font-medium ring-1 ring-inset transition-colors",
          wb.realisticMode
            ? "bg-success/10 text-success ring-success/30 hover:bg-success/15"
            : "bg-warn/10 text-warn ring-warn/35 hover:bg-warn/15",
        )}
        title={wb.realisticMode ? "No mocks, no proxy tampering — safe for triage PoC" : "Chaos/mock rules are active"}
      >
        {wb.realisticMode ? <ShieldCheck className="h-3.5 w-3.5" /> : <Zap className="h-3.5 w-3.5" />}
        {wb.realisticMode ? "Realistic PoC" : `Chaos · ${wb.activePreset.replaceAll("_", " ")}`}
      </button>

      <div className="flex-1" />

      <button
        type="button"
        onClick={onOpenPalette}
        className="hidden h-8 w-[280px] items-center gap-2 rounded-md border border-line bg-bg px-2.5 text-[12.5px] text-faint hover:border-line-strong hover:text-muted md:flex"
      >
        <Search className="h-3.5 w-3.5" />
        <span className="flex-1 text-left">Search commands…</span>
        <Kbd>
          <Command className="h-2.5 w-2.5" />K
        </Kbd>
      </button>

      <RecordButton wb={wb} />
    </header>
  );
}

export function StatusBar({ wb }: { wb: Workbench }) {
  const d = wb.doctor;
  const item = (ok: boolean | undefined, label: string) => (
    <span className="flex items-center gap-1.5">
      <Dot tone={ok === undefined ? "neutral" : ok ? "success" : "warn"} />
      {label}
    </span>
  );
  return (
    <footer className="mono flex h-6 shrink-0 items-center gap-4 border-t border-line bg-surface px-3 text-[10.5px] text-muted">
      <span className="text-fg-2">{d ? d.host_os.replace("_", "") : "…"}</span>
      {item(d?.android_ready, "Android")}
      {item(d?.ios_usb_ready, "iOS USB")}
      {item(d?.network_lab_ready, "Network Lab")}
      {item(wb.remoteState === "connected", wb.remoteState === "connected" ? "Remote Mac" : "No Remote Mac")}
      <div className="flex-1" />
      {wb.mirror && <span className="text-success">scrcpy pid {wb.mirror.pid}</span>}
      <span>{wb.timeline.length} events</span>
      <span>{wb.logs.length} logs</span>
      <span>{wb.trafficEvents.length} requests</span>
      {isPreviewRuntime && <span className="rounded bg-violet/15 px-1.5 text-violet">Browser preview · mock data</span>}
      <span>v{version}</span>
    </footer>
  );
}

const TOAST_ICON = { success: CircleCheck, danger: CircleAlert, info: Info, warn: TriangleAlert };
const TOAST_TONE = { success: "text-success", danger: "text-danger", info: "text-info", warn: "text-warn" };

export function Toasts({ wb }: { wb: Workbench }) {
  return (
    <div className="pointer-events-none fixed bottom-9 right-4 z-[60] flex w-[360px] flex-col gap-2">
      {wb.toasts.map((t) => {
        const Icon = TOAST_ICON[t.tone];
        return (
          <div
            key={t.id}
            className="pointer-events-auto flex animate-slide-up items-start gap-2.5 rounded-lg border border-line-strong bg-surface-3/95 px-3 py-2.5 shadow-2xl shadow-black/50 backdrop-blur"
          >
            <Icon className={cn("mt-px h-4 w-4 shrink-0", TOAST_TONE[t.tone])} />
            <p className="flex-1 text-[12px] leading-relaxed text-fg">{t.message}</p>
            <button type="button" onClick={() => wb.dismissToast(t.id)} className="text-muted hover:text-fg">
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        );
      })}
    </div>
  );
}
