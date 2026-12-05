import { useEffect, useMemo, useRef, useState } from "react";
import {
  CornerDownLeft,
  FileArchive,
  Link2,
  MonitorPlay,
  RefreshCw,
  ScrollText,
  Search,
  ShieldCheck,
  Smartphone,
  Turtle,
  Unplug,
  Waves,
  Circle,
} from "lucide-react";
import type { LucideIcon } from "lucide-react";
import type { Workbench } from "../state/useWorkbench";
import { NAV } from "./Shell";
import { Kbd, cn } from "./ui";
import { isPreviewRuntime } from "../api";

interface PaletteCommand {
  id: string;
  group: string;
  label: string;
  hint?: string;
  icon: LucideIcon;
  shortcut?: string;
  disabled?: boolean;
  run: () => void;
}

export function CommandPalette({ wb, open, onClose }: { wb: Workbench; open: boolean; onClose: () => void }) {
  const [query, setQuery] = useState("");
  const [index, setIndex] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (open) {
      const previousFocus = document.activeElement as HTMLElement | null;
      setQuery("");
      setIndex(0);
      const timer = window.setTimeout(() => inputRef.current?.focus(), 10);
      return () => { window.clearTimeout(timer); previousFocus?.focus(); };
    }
  }, [open]);

  const isAndroid = wb.selectedDevice?.platform === "android";

  const commands = useMemo<PaletteCommand[]>(() => {
    const q = query.trim();
    const looksLikeUrl = /^[a-z][a-z0-9+.-]*:\/\//i.test(q);
    const list: PaletteCommand[] = [];
    if (looksLikeUrl) {
      list.push({
        id: "send-typed-link",
        group: "Deep link",
        label: `Open ${q}`,
        hint: wb.selectedDevice ? `on ${wb.selectedDevice.name}` : "no device",
        icon: Link2,
        disabled: !wb.selectedDevice,
        run: () => {
          wb.setDeeplinkUrl(q);
          void wb.sendDeeplink(q);
        },
      });
    }
    list.push(
      {
        id: "record",
        group: "Session",
        label: wb.recording ? "Stop Flight Recorder" : "Start Flight Recorder",
        icon: Circle,
        shortcut: "⌘⇧R",
        run: wb.toggleRecording,
      },
      {
        id: "mirror",
        group: "Device",
        label: "Launch interactive mirror (scrcpy)",
        hint: isAndroid ? undefined : "Android only",
        icon: MonitorPlay,
        disabled: !isAndroid,
        run: () => void wb.launchMirror(),
      },
      {
        id: "logs",
        group: "Device",
        label: "Capture Logcat",
        hint: isAndroid ? undefined : "Android only",
        icon: ScrollText,
        disabled: !isAndroid,
        run: () => void wb.loadLogs(),
      },
      {
        id: "deeplink",
        group: "Device",
        label: `Send deep link · ${wb.deeplinkUrl}`,
        icon: Link2,
        disabled: !wb.selectedDevice,
        run: () => void wb.sendDeeplink(),
      },
      {
        id: "rescan",
        group: "Device",
        label: "Rescan devices",
        icon: RefreshCw,
        run: () => void wb.refreshDevices(),
      },
      ...wb.devices.map((d) => ({
        id: `switch-${d.id}`,
        group: "Switch target",
        label: d.name,
        hint: `${d.platform} · ${d.kind} · ${d.transport}`,
        icon: Smartphone,
        run: () => wb.setSelectedDeviceId(d.id),
      })),
      {
        id: "realistic",
        group: "Network",
        label: "Switch to Realistic PoC mode (Mock OFF)",
        icon: ShieldCheck,
        run: () => void wb.applyPreset("clean_realistic"),
      },
      { id: "slow3g", group: "Network", label: "Apply Slow 3G", icon: Turtle, run: () => void wb.applyPreset("slow_3g") },
      {
        id: "flaky",
        group: "Network",
        label: "Apply Flaky backend (HTTP 500)",
        icon: Waves,
        run: () => void wb.applyPreset("flaky_backend_500"),
      },
      { id: "offline", group: "Network", label: "Apply Offline drop", icon: Unplug, run: () => void wb.applyPreset("offline_drop") },
      {
        id: "export",
        group: "PoC",
        label: isPreviewRuntime ? "Preview PoC report" : "Export PoC bundle (.zip)",
        icon: FileArchive,
        run: () => void wb.exportBundle(),
      },
      ...NAV.map((n) => ({
        id: `nav-${n.id}`,
        group: "Go to",
        label: n.label,
        icon: n.icon,
        shortcut: `⌘${n.shortcut}`,
        run: () => wb.setView(n.id),
      })),
    );
    if (!q || looksLikeUrl) return list;
    const needle = q.toLowerCase();
    return list.filter((c) => `${c.group} ${c.label} ${c.hint ?? ""}`.toLowerCase().includes(needle));
  }, [query, wb, isAndroid]);

  useEffect(() => setIndex(0), [query]);

  useEffect(() => {
    listRef.current?.querySelector(`[data-idx="${index}"]`)?.scrollIntoView({ block: "nearest" });
  }, [index]);

  if (!open) return null;

  const run = (c: PaletteCommand | undefined) => {
    if (!c || c.disabled) return;
    onClose();
    c.run();
  };

  let lastGroup = "";

  return (
    <div className="fixed inset-0 z-[70] flex animate-fade-in items-start justify-center bg-black/55 pt-[12vh] backdrop-blur-[2px]" onMouseDown={onClose}>
      <div
        role="dialog"
        aria-modal="true"
        aria-label="Command palette"
        className="w-[600px] max-w-[92vw] animate-pop-in overflow-hidden rounded-xl border border-line-strong bg-surface shadow-2xl shadow-black/15"
        onMouseDown={(e) => e.stopPropagation()}
        onKeyDown={(e) => {
          if (e.key === "Escape") onClose();
          if (e.key !== "Tab") return;
          const controls = e.currentTarget.querySelectorAll<HTMLElement>('input, button:not(:disabled)');
          const first = controls[0];
          const last = controls[controls.length - 1];
          if (e.shiftKey && document.activeElement === first) { e.preventDefault(); last?.focus(); }
          else if (!e.shiftKey && document.activeElement === last) { e.preventDefault(); first?.focus(); }
        }}
      >
        <div className="flex items-center gap-2.5 border-b border-line px-4">
          <Search className="h-4 w-4 text-muted" />
          <input
            ref={inputRef}
            aria-label="Search commands or enter a deep link"
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "ArrowDown") {
                e.preventDefault();
                setIndex((i) => Math.min(i + 1, commands.length - 1));
              } else if (e.key === "ArrowUp") {
                e.preventDefault();
                setIndex((i) => Math.max(i - 1, 0));
              } else if (e.key === "Enter") {
                e.preventDefault();
                run(commands[index]);
              } else if (e.key === "Escape") {
                onClose();
              }
            }}
            placeholder="Type a command, or paste a deep link (tg://, myapp://)…"
            className="h-12 flex-1 bg-transparent text-[14px] text-fg placeholder:text-faint outline-none"
          />
          <Kbd>esc</Kbd>
        </div>
        <div ref={listRef} className="max-h-[52vh] overflow-auto p-1.5">
          {commands.length === 0 && <p className="px-3 py-8 text-center text-[12.5px] text-muted">No matching commands</p>}
          {commands.map((c, i) => {
            const header = c.group !== lastGroup ? c.group : null;
            lastGroup = c.group;
            return (
              <div key={c.id}>
                {header && <div className="label px-2.5 pb-1 pt-2.5 text-[10px]">{header}</div>}
                <button
                  type="button"
                  data-idx={i}
                  onMouseMove={() => setIndex(i)}
                  onClick={() => run(c)}
                  disabled={c.disabled}
                  className={cn(
                    "flex h-9 w-full items-center gap-2.5 rounded-md px-2.5 text-left text-[13px]",
                    i === index ? "bg-surface-3 text-fg" : "text-fg-2",
                    c.disabled && "opacity-40",
                  )}
                >
                  <c.icon className={cn("h-4 w-4 shrink-0", i === index ? "text-accent" : "text-muted")} strokeWidth={1.9} />
                  <span className="min-w-0 flex-1 truncate">{c.label}</span>
                  {c.hint && <span className="truncate text-[11.5px] text-muted">{c.hint}</span>}
                  {c.shortcut && <Kbd>{c.shortcut}</Kbd>}
                  {i === index && !c.disabled && <CornerDownLeft className="h-3.5 w-3.5 text-muted" />}
                </button>
              </div>
            );
          })}
        </div>
        <div className="flex items-center gap-3 border-t border-line px-3 py-2 text-[11px] text-muted">
          <span className="flex items-center gap-1"><Kbd>↑</Kbd><Kbd>↓</Kbd> navigate</span>
          <span className="flex items-center gap-1"><Kbd>↵</Kbd> run</span>
          <span className="ml-auto">Paste any URL scheme to fire it at the active device</span>
        </div>
      </div>
    </div>
  );
}
