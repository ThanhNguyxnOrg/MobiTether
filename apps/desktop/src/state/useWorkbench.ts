import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  applyChaosPreset,
  evaluateCapabilities,
  exportPocBundle,
  isPreviewRuntime,
  listDevices,
  openDeeplink,
  probeRemoteAgent,
  readAndroidLogs,
  readNetworkEvents,
  runDoctor,
  spawnAndroidMirror,
} from "../api";
import type {
  CapabilityMatrix,
  ChaosPreset,
  Device,
  DeviceKind,
  DoctorReport,
  LogEntry,
  Platform,
  TrafficEvent,
} from "../types";

export type View = "workbench" | "repro" | "network" | "oracle" | "environment" | "tether";

export type TimelineKind = "session" | "action" | "log" | "network" | "crash" | "export";

export interface TimelineEvent {
  id: number;
  at: number; // epoch ms
  kind: TimelineKind;
  title: string;
  detail?: string;
  tone: "neutral" | "accent" | "success" | "warn" | "danger" | "info" | "violet";
}

export interface Toast {
  id: number;
  tone: "success" | "danger" | "info" | "warn";
  message: string;
}

export interface MirrorState {
  pid: number;
  deviceId: string;
  showTouches: boolean;
  recordPath: string | null;
  startedAt: number;
}

let seq = 1;

export function useWorkbench() {
  const [view, setView] = useState<View>("workbench");

  // Environment
  const [doctor, setDoctor] = useState<DoctorReport | null>(null);
  const [loadingDoctor, setLoadingDoctor] = useState(false);

  // Devices
  const [devices, setDevices] = useState<Device[]>([]);
  const [selectedDeviceId, setSelectedDeviceId] = useState("");
  const [loadingDevices, setLoadingDevices] = useState(false);
  const [deeplinkUrl, setDeeplinkUrl] = useState("tg://resolve?domain=telegram");
  const [recentDeeplinks, setRecentDeeplinks] = useState<string[]>([
    "tg://resolve?domain=telegram",
    "tg://login?token=<redacted>",
  ]);
  const [showTouches, setShowTouches] = useState(true);
  const [recordPath, setRecordPath] = useState("./recordings/poc-session.mp4");
  const [mirror, setMirror] = useState<MirrorState | null>(null);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [loadingLogs, setLoadingLogs] = useState(false);

  // Capability explorer
  const [platform, setPlatform] = useState<Platform>("ios");
  const [deviceKind, setDeviceKind] = useState<DeviceKind>("simulator");
  const [remoteMac, setRemoteMac] = useState(false);
  const [matrix, setMatrix] = useState<CapabilityMatrix | null>(null);

  // Remote tether
  const [remoteUrl, setRemoteUrl] = useState("http://127.0.0.1:9470");
  const [remoteToken, setRemoteToken] = useState("");
  const [remoteState, setRemoteState] = useState<"idle" | "connecting" | "connected" | "failed">("idle");
  const [remoteReport, setRemoteReport] = useState<DoctorReport | null>(null);
  const [remoteError, setRemoteError] = useState<string | null>(null);

  // Repro & PoC
  const [pocTitle, setPocTitle] = useState("");
  const [pocAppId, setPocAppId] = useState("");
  const [pocAppVersion, setPocAppVersion] = useState("");
  const [pocExpected, setPocExpected] = useState("");
  const [pocImpact, setPocImpact] = useState("");
  const [pocSteps, setPocSteps] = useState<string[]>([""]);
  const [pocOutZip, setPocOutZip] = useState("./mobitether-poc-bundle.zip");
  const [pocRedact, setPocRedact] = useState(true);
  const [pocPreview, setPocPreview] = useState<string | null>(null);
  const [exporting, setExporting] = useState(false);
  const [lastExport, setLastExport] = useState<{ path: string; bytes: number } | null>(null);

  // Network & Chaos
  const [activePreset, setActivePreset] = useState<ChaosPreset>("clean_realistic");
  const [activeRules, setActiveRules] = useState(0);
  const [trafficEvents, setTrafficEvents] = useState<TrafficEvent[]>([]);
  const [loadingTraffic, setLoadingTraffic] = useState(false);

  // Flight recorder session
  const [recording, setRecording] = useState(false);
  const [sessionStart, setSessionStart] = useState<number | null>(null);
  const [timeline, setTimeline] = useState<TimelineEvent[]>([]);

  // Feedback
  const [toasts, setToasts] = useState<Toast[]>([]);
  const toastTimers = useRef<number[]>([]);

  const realisticMode = activePreset === "clean_realistic";
  const selectedDevice = devices.find((d) => d.id === selectedDeviceId) ?? devices[0] ?? null;

  useEffect(() => {
    setPocPreview(null);
    setLastExport(null);
  }, [pocTitle, pocAppId, pocAppVersion, pocExpected, pocImpact, pocSteps, pocOutZip, pocRedact, realisticMode, selectedDevice, logs]);

  const notify = useCallback((tone: Toast["tone"], message: string) => {
    const id = seq++;
    setToasts((t) => [...t.slice(-3), { id, tone, message }]);
    toastTimers.current.push(window.setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), 4200));
  }, []);

  const dismissToast = useCallback((id: number) => setToasts((t) => t.filter((x) => x.id !== id)), []);

  const record = useCallback((e: Omit<TimelineEvent, "id" | "at">) => {
    setTimeline((t) => [...t, { ...e, id: seq++, at: Date.now() }].slice(-500));
  }, []);

  useEffect(() => () => toastTimers.current.forEach((t) => window.clearTimeout(t)), []);

  const refreshDoctor = useCallback(async () => {
    setLoadingDoctor(true);
    try {
      setDoctor(await runDoctor());
    } catch (err) {
      notify("danger", `Doctor failed: ${String(err)}`);
    } finally {
      setLoadingDoctor(false);
    }
  }, [notify]);

  const refreshDevices = useCallback(async () => {
    setLoadingDevices(true);
    try {
      const list = await listDevices(remoteUrl, remoteToken);
      setDevices(list);
      setSelectedDeviceId((cur) => (list.some((d) => d.id === cur) ? cur : (list[0]?.id ?? "")));
    } catch (err) {
      notify("danger", `Device scan failed: ${String(err)}`);
    } finally {
      setLoadingDevices(false);
    }
  }, [remoteUrl, remoteToken, notify]);

  useEffect(() => {
    void refreshDoctor();
    void refreshDevices();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    let current = true;
    void evaluateCapabilities(platform, deviceKind, remoteMac)
      .then((result) => { if (current) setMatrix(result); })
      .catch((err) => { if (current) notify("danger", `Capability check failed: ${String(err)}`); });
    return () => { current = false; };
  }, [platform, deviceKind, remoteMac, notify]);

  const toggleRecording = useCallback(() => {
    if (recording) {
      record({ kind: "session", title: "Flight Recorder stopped", tone: "neutral" });
      notify("info", "Flight Recorder session stopped. Timeline is ready to attach to a PoC bundle.");
      setRecording(false);
      return;
    }
    const now = Date.now();
    setSessionStart(now);
    setTimeline([
      {
        id: seq++,
        at: now,
        kind: "session",
        title: "Flight Recorder started",
        detail: realisticMode ? "Realistic PoC · Mock OFF · Proxy tampering OFF" : `Chaos preset: ${activePreset}`,
        tone: "accent",
      },
    ]);
    setRecording(true);
  }, [recording, record, notify, realisticMode, activePreset]);

  const sendDeeplink = useCallback(
    async (url = deeplinkUrl) => {
      const target = url.trim();
      if (!selectedDevice || !target) return;
      try {
        const res = await openDeeplink(selectedDevice.platform, selectedDevice.id, target);
        setRecentDeeplinks((r) => [target, ...r.filter((x) => x !== target)].slice(0, 6));
        record({ kind: "action", title: "Deep link dispatched", detail: target, tone: "accent" });
        notify("success", res || `Deep link sent to ${selectedDevice.name}`);
      } catch (err) {
        record({ kind: "action", title: "Deep link failed", detail: String(err), tone: "danger" });
        notify("danger", `Deep link error: ${String(err)}`);
      }
    },
    [deeplinkUrl, selectedDevice, record, notify],
  );

  const launchMirror = useCallback(async () => {
    if (!selectedDevice || selectedDevice.platform !== "android") return;
    try {
      const path = recordPath.trim() || null;
      const pid = await spawnAndroidMirror(selectedDevice.id, showTouches, path ?? undefined);
      setMirror({ pid, deviceId: selectedDevice.id, showTouches, recordPath: path, startedAt: Date.now() });
      record({
        kind: "action",
        title: "Interactive mirror started",
        detail: `scrcpy pid ${pid}${showTouches ? " · show touches" : ""}${path ? ` · recording → ${path}` : ""}`,
        tone: "success",
      });
      notify("success", `scrcpy mirror running (pid ${pid}) in a native window.`);
    } catch (err) {
      notify("danger", `Mirror error: ${String(err)}`);
    }
  }, [selectedDevice, recordPath, showTouches, record, notify]);

  const loadLogs = useCallback(async () => {
    if (!selectedDevice || selectedDevice.platform !== "android") {
      notify("info", "Logcat is available for Android targets. iOS unified logs stream via the Remote Mac agent.");
      return;
    }
    setLoadingLogs(true);
    try {
      const entries = await readAndroidLogs(selectedDevice.id, 200);
      setLogs(entries);
      const crashes = entries.filter((e) => e.is_crash);
      record({ kind: "log", title: `Captured ${entries.length} log lines`, tone: "info" });
      crashes.forEach((c) =>
        record({ kind: "crash", title: `Crash detected · ${c.tag}`, detail: c.message.slice(0, 140), tone: "danger" }),
      );
    } catch (err) {
      notify("danger", `Logcat error: ${String(err)}`);
    } finally {
      setLoadingLogs(false);
    }
  }, [selectedDevice, record, notify]);

  const probeRemote = useCallback(async () => {
    setRemoteState("connecting");
    setRemoteError(null);
    try {
      const report = await probeRemoteAgent(remoteUrl, remoteToken);
      setRemoteReport(report);
      setRemoteState("connected");
      setRemoteMac(true);
      record({ kind: "action", title: "Remote Mac tethered", detail: remoteUrl, tone: "success" });
      notify("success", `Remote Mac connected · iOS ready: ${report.ios_local_ready ? "yes" : "no"}`);
      await refreshDevices();
    } catch (err) {
      setRemoteState("failed");
      setRemoteMac(false);
      setRemoteReport(null);
      setRemoteError(String(err));
      notify("danger", "Could not reach the Remote Mac agent.");
    }
  }, [remoteUrl, remoteToken, record, notify, refreshDevices]);

  const exportBundle = useCallback(async () => {
    if (isPreviewRuntime) {
      record({ kind: "action", title: "PoC draft previewed", detail: "Browser preview only · no ZIP written", tone: "info" });
      notify("info", "Live draft preview only. Use the desktop app to export a ZIP with redacted evidence.");
      return;
    }
    setExporting(true);
    try {
      const steps = pocSteps.map((s) => s.trim()).filter(Boolean);
      const res = await exportPocBundle(
        {
          title: pocTitle.trim() || "Untitled PoC",
          summary: "Generated by MobiTether. Review the recorded conditions and evidence before sharing.",
          expected: pocExpected.trim() || null,
          actual_impact: pocImpact.trim() || null,
          mode: realisticMode ? "realistic_poc" : "standard",
          network_mock_active: !realisticMode,
          proxy_tampering_active: false,
          device_name: selectedDevice?.name ?? "Target Mobile Device",
          platform: selectedDevice?.platform ?? platform,
          device_kind: selectedDevice?.kind ?? deviceKind,
          os_version: selectedDevice?.os_version ?? null,
          app_identifier: pocAppId.trim() || null,
          app_version: pocAppVersion.trim() || null,
          steps,
          logs,
          artifact_paths: mirror?.recordPath ? [mirror.recordPath] : [],
          redact_secrets: pocRedact,
        },
        pocOutZip.trim() || "./mobitether-poc-bundle.zip",
      );
      setPocPreview(res.markdown_preview);
      setLastExport({ path: res.bundle_path, bytes: res.bytes });
      record({ kind: "export", title: "PoC bundle exported", detail: res.bundle_path, tone: "violet" });
      notify("success", `Exported ${formatBytes(res.bytes)} → ${res.bundle_path}`);
    } catch (err) {
      notify("danger", `Export failed: ${String(err)}`);
    } finally {
      setExporting(false);
    }
  }, [
    pocSteps, pocTitle, pocExpected, pocImpact, realisticMode, selectedDevice, platform, deviceKind,
    pocAppId, pocAppVersion, logs, mirror, pocRedact, pocOutZip, record, notify,
  ]);

  const applyPreset = useCallback(
    async (preset: ChaosPreset) => {
      try {
        const count = await applyChaosPreset(preset);
        setActivePreset(preset);
        setActiveRules(count);
        record({
          kind: "network",
          title: preset === "clean_realistic" ? "Realistic mode restored" : `Chaos preset applied · ${preset.replaceAll("_", " ")}`,
          detail: `${count} active rule(s)`,
          tone: preset === "clean_realistic" ? "success" : "warn",
        });
        notify(preset === "clean_realistic" ? "success" : "warn",
          preset === "clean_realistic"
            ? "Realistic PoC mode: no mocks, no tampering."
            : `Chaos active (${count} rule${count === 1 ? "" : "s"}). Do not use for triage PoC videos.`);
      } catch (err) {
        notify("danger", `Failed to write rules: ${String(err)}`);
      }
    },
    [record, notify],
  );

  const refreshTraffic = useCallback(async () => {
    setLoadingTraffic(true);
    try {
      const events = await readNetworkEvents(200);
      setTrafficEvents(events);
      const pinned = events.filter((e) => e.tls_pinned).length;
      record({
        kind: "network",
        title: `Loaded ${events.length} network events`,
        detail: pinned ? `${pinned} TLS-pinned connection(s) not decrypted` : undefined,
        tone: pinned ? "warn" : "info",
      });
    } catch (err) {
      notify("danger", `Failed to read traffic log: ${String(err)}`);
    } finally {
      setLoadingTraffic(false);
    }
  }, [record, notify]);

  const stats = useMemo(
    () => ({
      crashes: logs.filter((l) => l.is_crash).length,
      errors: logs.filter((l) => l.level === "error" || l.level === "fatal").length,
      pinned: trafficEvents.filter((t) => t.tls_pinned).length,
      failedRequests: trafficEvents.filter((t) => t.status >= 400).length,
    }),
    [logs, trafficEvents],
  );

  return {
    view, setView,
    doctor, loadingDoctor, refreshDoctor,
    devices, selectedDevice, setSelectedDeviceId, loadingDevices, refreshDevices,
    deeplinkUrl, setDeeplinkUrl, recentDeeplinks, sendDeeplink,
    showTouches, setShowTouches, recordPath, setRecordPath, mirror, launchMirror,
    logs, loadingLogs, loadLogs,
    platform, setPlatform, deviceKind, setDeviceKind, remoteMac, setRemoteMac, matrix,
    remoteUrl, setRemoteUrl, remoteToken, setRemoteToken, remoteState, remoteReport, remoteError, probeRemote,
    pocTitle, setPocTitle, pocAppId, setPocAppId, pocAppVersion, setPocAppVersion,
    pocExpected, setPocExpected, pocImpact, setPocImpact, pocSteps, setPocSteps,
    pocOutZip, setPocOutZip, pocRedact, setPocRedact, pocPreview, exporting, lastExport, exportBundle,
    activePreset, activeRules, applyPreset, realisticMode, trafficEvents, loadingTraffic, refreshTraffic,
    recording, sessionStart, timeline, toggleRecording,
    toasts, dismissToast, notify, stats,
  };
}

export type Workbench = ReturnType<typeof useWorkbench>;

export function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / 1024 / 1024).toFixed(1)} MB`;
}

export function formatElapsed(ms: number): string {
  const total = Math.max(0, ms);
  const m = Math.floor(total / 60000);
  const s = Math.floor((total % 60000) / 1000);
  const d = Math.floor((total % 1000) / 100);
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}.${d}`;
}
