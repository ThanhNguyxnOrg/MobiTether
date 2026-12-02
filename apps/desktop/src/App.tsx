import { useEffect, useState } from "react";
import {
  Activity,
  CheckCircle2,
  Cpu,
  ExternalLink,
  FileArchive,
  Laptop,
  MonitorPlay,
  Network,
  RefreshCw,
  ShieldAlert,
  ShieldCheck,
  Smartphone,
  Terminal,
  Wifi,
  XCircle,
} from "lucide-react";
import {
  applyChaosPreset,
  evaluateCapabilities,
  exportPocBundle,
  listDevices,
  openDeeplink,
  probeRemoteAgent,
  readAndroidLogs,
  readNetworkEvents,
  runDoctor,
  spawnAndroidMirror,
} from "./api";
import type {
  CapabilityMatrix,
  CapabilityStatus,
  ChaosPreset,
  Device,
  DeviceKind,
  DoctorReport,
  LogEntry,
  Platform,
  TrafficEvent,
} from "./types";

type NavSection = "devices" | "repro" | "network" | "doctor" | "matrix" | "tether";

const REMOTE_METHODS = [
  {
    name: "Same LAN (Bonjour / mDNS)",
    badge: "Easy",
    when: "PC and Mac on the same Wi-Fi / LAN",
    req: "Auto-discovered over local network with one-time pairing token",
  },
  {
    name: "Tailscale",
    badge: "Recommended",
    when: "Mac at home, PC at office or school",
    req: "User's own tailnet + Tailscale Access Grants (no public ports)",
  },
  {
    name: "WireGuard",
    badge: "Private VPN",
    when: "Self-managed VPN infrastructure",
    req: "User-managed WireGuard endpoint",
  },
  {
    name: "SSH / Custom Agent",
    badge: "Server",
    when: "Dedicated Mac mini / Mac Studio server",
    req: "SSH tunnel (`ssh -L 9470:127.0.0.1:9470`) + pairing token",
  },
  {
    name: "My Cloud Mac",
    badge: "BYO Cloud",
    when: "User-rented Mac instance",
    req: "User installs `mobitether-agent` on their own rented Mac",
  },
];

function statusStyle(status: CapabilityStatus): string {
  switch (status) {
    case "supported":
      return "bg-emerald-500/15 text-emerald-300 border-emerald-500/30";
    case "partial":
      return "bg-amber-500/15 text-amber-300 border-amber-500/30";
    case "remote_mac_required":
      return "bg-sky-500/15 text-sky-300 border-sky-500/30";
    case "requires_debug_build":
      return "bg-violet-500/15 text-violet-300 border-violet-500/30";
    case "missing_toolchain":
      return "bg-orange-500/15 text-orange-300 border-orange-500/30";
    case "unsupported":
      return "bg-rose-500/15 text-rose-300 border-rose-500/30";
  }
}

export function App() {
  const [section, setSection] = useState<NavSection>("devices");
  const [doctor, setDoctor] = useState<DoctorReport | null>(null);
  const [loadingDoctor, setLoadingDoctor] = useState(false);

  // Dual-platform devices & PoC control state
  const [devices, setDevices] = useState<Device[]>([]);
  const [selectedDeviceId, setSelectedDeviceId] = useState<string>("");
  const [deeplinkUrl, setDeeplinkUrl] = useState("tg://resolve?domain=telegram");
  const [pocRealisticMode, setPocRealisticMode] = useState(true);
  const [pocRecordPath, setPocRecordPath] = useState("");
  const [actionBanner, setActionBanner] = useState<string | null>(null);
  const [logs, setLogs] = useState<LogEntry[]>([]);

  // Capability Matrix Explorer
  const [platform, setPlatform] = useState<Platform>("ios");
  const [deviceKind, setDeviceKind] = useState<DeviceKind>("simulator");
  const [remoteMac, setRemoteMac] = useState(false);
  const [matrix, setMatrix] = useState<CapabilityMatrix | null>(null);

  // BYOI Remote Mac Tether state
  const [remoteUrl, setRemoteUrl] = useState("http://127.0.0.1:9470");
  const [remoteToken, setRemoteToken] = useState("");
  const [remoteStatus, setRemoteStatus] = useState<string | null>(null);

  // Repro & PoC Lab state
  const [pocTitle, setPocTitle] = useState("Auth Flow Client Behavior PoC");
  const [pocAppId, setPocAppId] = useState("com.example.client");
  const [pocAppVersion, setPocAppVersion] = useState("1.0.0");
  const [pocStepsText, setPocStepsText] = useState(
    "Launch affected client from clean state\nTrigger auth deep link / user flow\nObserve resulting state impact in client",
  );
  const [pocOutZip, setPocOutZip] = useState("./mobitether-poc-bundle.zip");
  const [pocRedact, setPocRedact] = useState(true);
  const [pocPreview, setPocPreview] = useState<string | null>(null);
  const [pocStatus, setPocStatus] = useState<string | null>(null);

  // Network & Chaos Lab state
  const [activePreset, setActivePreset] = useState<ChaosPreset>("clean_realistic");
  const [networkStatus, setNetworkStatus] = useState<string | null>(null);
  const [trafficEvents, setTrafficEvents] = useState<TrafficEvent[]>([]);

  const selectedDevice = devices.find((d) => d.id === selectedDeviceId) ?? devices[0] ?? null;

  const refreshDoctor = async () => {
    setLoadingDoctor(true);
    try {
      setDoctor(await runDoctor());
    } finally {
      setLoadingDoctor(false);
    }
  };

  const refreshDevices = async () => {
    const list = await listDevices(remoteUrl, remoteToken);
    setDevices(list);
    if (list.length > 0 && !list.some((d) => d.id === selectedDeviceId)) {
      setSelectedDeviceId(list[0].id);
    }
  };

  useEffect(() => {
    void refreshDoctor();
    void refreshDevices();
  }, []);

  useEffect(() => {
    void evaluateCapabilities(platform, deviceKind, remoteMac).then(setMatrix);
  }, [platform, deviceKind, remoteMac]);

  const handleOpenDeeplink = async () => {
    if (!selectedDevice || !deeplinkUrl.trim()) return;
    try {
      const res = await openDeeplink(selectedDevice.platform, selectedDevice.id, deeplinkUrl.trim());
      setActionBanner(`Deep link sent: ${res || "OK"}`);
    } catch (err) {
      setActionBanner(`Deep link error: ${String(err)}`);
    }
  };

  const handleLaunchMirror = async () => {
    if (!selectedDevice || selectedDevice.platform !== "android") return;
    try {
      const pid = await spawnAndroidMirror(
        selectedDevice.id,
        pocRealisticMode,
        pocRecordPath.trim() || undefined,
      );
      setActionBanner(
        `Started interactive scrcpy control (pid=${pid}) — Show Touches=${pocRealisticMode ? "ON" : "OFF"}`,
      );
    } catch (err) {
      setActionBanner(`Mirror error: ${String(err)}`);
    }
  };

  const handleLoadLogs = async () => {
    if (!selectedDevice || selectedDevice.platform !== "android") return;
    try {
      const entries = await readAndroidLogs(selectedDevice.id, 120);
      setLogs(entries);
    } catch (err) {
      setActionBanner(`Logcat error: ${String(err)}`);
    }
  };

  const handleProbeRemote = async () => {
    setRemoteStatus("Connecting to BYOI Remote Mac Agent...");
    try {
      const report = await probeRemoteAgent(remoteUrl, remoteToken);
      setRemoteStatus(
        `Connected (${report.host_os}) — iOS Local Ready: ${report.ios_local_ready ? "YES" : "NO"}`,
      );
      setRemoteMac(true);
      await refreshDevices();
    } catch (err) {
      setRemoteStatus(`Connection failed: ${String(err)}`);
    }
  };

  const handleExportBundle = async () => {
    setPocStatus("Building portable .zip Reproduction / PoC Bundle...");
    try {
      const steps = pocStepsText
        .split("\n")
        .map((s) => s.trim())
        .filter(Boolean);
      const res = await exportPocBundle(
        {
          title: pocTitle.trim() || "Untitled PoC",
          summary: "Generated by MobiTether Repro Lab under verified conditions.",
          expected: null,
          actual_impact: null,
          mode: pocRealisticMode ? "realistic_poc" : "standard",
          network_mock_active: !pocRealisticMode,
          proxy_tampering_active: false,
          device_name: selectedDevice?.name ?? "Target Mobile Device",
          platform: selectedDevice?.platform ?? platform,
          device_kind: selectedDevice?.kind ?? deviceKind,
          os_version: selectedDevice?.os_version ?? null,
          app_identifier: pocAppId.trim() || null,
          app_version: pocAppVersion.trim() || null,
          steps,
          logs,
          artifact_paths: pocRecordPath.trim() ? [pocRecordPath.trim()] : [],
          redact_secrets: pocRedact,
        },
        pocOutZip.trim() || "./mobitether-poc-bundle.zip",
      );
      setPocPreview(res.markdown_preview);
      setPocStatus(`Exported ${res.bytes} bytes -> ${res.bundle_path}`);
    } catch (err) {
      setPocStatus(`Export failed: ${String(err)}`);
    }
  };

  const handleApplyPreset = async (preset: ChaosPreset) => {
    setActivePreset(preset);
    if (preset === "clean_realistic") {
      setPocRealisticMode(true);
    } else {
      setPocRealisticMode(false);
    }
    try {
      const rulesCount = await applyChaosPreset(preset);
      setNetworkStatus(
        `Preset "${preset.replaceAll("_", " ")}" applied (${rulesCount} active rule(s)).`,
      );
    } catch (err) {
      setNetworkStatus(`Failed to write rules: ${String(err)}`);
    }
  };

  const handleRefreshTraffic = async () => {
    try {
      setTrafficEvents(await readNetworkEvents(100));
    } catch (err) {
      setNetworkStatus(`Failed to read traffic log: ${String(err)}`);
    }
  };

  return (
    <div className="flex h-screen overflow-hidden bg-slate-950 text-slate-100">
      {/* Sidebar */}
      <aside className="flex w-64 flex-col border-r border-slate-800/80 bg-slate-900/50 p-4">
        <div className="mb-6 flex items-center gap-2.5 px-2">
          <div className="flex h-9 w-9 items-center justify-center rounded-lg bg-sky-500/20 text-sky-400 ring-1 ring-sky-500/40">
            <Smartphone className="h-5 w-5" />
          </div>
          <div>
            <h1 className="text-sm font-semibold tracking-tight text-white">MobiTether</h1>
            <p className="text-[11px] text-slate-400">Dual-OS BYOI Workbench</p>
          </div>
        </div>

        <nav className="space-y-1">
          <NavButton
            active={section === "devices"}
            onClick={() => setSection("devices")}
            icon={<MonitorPlay className="h-4 w-4" />}
            label="Devices & PoC Control"
          />
          <NavButton
            active={section === "repro"}
            onClick={() => setSection("repro")}
            icon={<FileArchive className="h-4 w-4" />}
            label="Repro & PoC Lab"
          />
          <NavButton
            active={section === "network"}
            onClick={() => setSection("network")}
            icon={<Network className="h-4 w-4" />}
            label="Network & Chaos Lab"
          />
          <NavButton
            active={section === "doctor"}
            onClick={() => setSection("doctor")}
            icon={<Activity className="h-4 w-4" />}
            label="Environment Doctor"
          />
          <NavButton
            active={section === "matrix"}
            onClick={() => setSection("matrix")}
            icon={<ShieldAlert className="h-4 w-4" />}
            label="Capability Matrix"
          />
          <NavButton
            active={section === "tether"}
            onClick={() => setSection("tether")}
            icon={<Laptop className="h-4 w-4" />}
            label="BYOI Remote Tether"
          />
        </nav>

        <div className="mt-auto space-y-2 rounded-lg border border-slate-800 bg-slate-900/80 p-3 text-xs text-slate-400">
          <div className="flex items-center gap-1.5 font-medium text-slate-200">
            <Cpu className="h-3.5 w-3.5 text-sky-400" />
            CLI + MCP Ready
          </div>
          <code className="block rounded bg-slate-950 px-2 py-1 text-[11px] text-sky-300">
            mobitether mcp
          </code>
        </div>
      </aside>

      {/* Main Content */}
      <main className="flex-1 overflow-y-auto p-6">
        {section === "devices" && (
          <div className="mx-auto max-w-4xl space-y-6">
            <div className="flex items-center justify-between">
              <div>
                <h2 className="text-xl font-semibold text-white">
                  Dual-Platform Devices &amp; PoC Control
                </h2>
                <p className="text-sm text-slate-400">
                  Manage Android (ADB/scrcpy), No-Mac USB iPhones (go-ios), and tethered macOS iOS
                  Simulators from one workspace.
                </p>
              </div>
              <button
                onClick={() => void refreshDevices()}
                className="inline-flex items-center gap-2 rounded-lg border border-slate-700 bg-slate-800 px-3.5 py-2 text-xs font-medium text-slate-100 hover:bg-slate-700"
              >
                <RefreshCw className="h-3.5 w-3.5" />
                Refresh Devices
              </button>
            </div>

            {pocRealisticMode && (
              <div className="flex items-center justify-between rounded-xl border border-emerald-500/30 bg-emerald-500/10 px-4 py-3 text-xs text-emerald-200">
                <div className="flex items-center gap-2">
                  <ShieldCheck className="h-4 w-4 text-emerald-400" />
                  <span>
                    <strong>Realistic PoC Mode Active:</strong> Network Mock OFF · Proxy Tampering
                    OFF · Touch Indicators ON (suitable for security triage PoC videos).
                  </span>
                </div>
                <button
                  onClick={() => setPocRealisticMode(false)}
                  className="text-emerald-300 underline hover:text-white"
                >
                  Disable
                </button>
              </div>
            )}

            {actionBanner && (
              <div className="rounded-lg border border-sky-500/30 bg-sky-500/10 px-4 py-2.5 text-xs text-sky-200">
                {actionBanner}
              </div>
            )}

            {devices.length === 0 ? (
              <div className="rounded-xl border border-dashed border-slate-800 bg-slate-900/40 p-8 text-center">
                <p className="text-sm font-medium text-slate-200">No active devices detected yet</p>
                <p className="mt-1 text-xs text-slate-400">
                  Plug in an Android phone, boot an Emulator, connect a USB iPhone with{" "}
                  <code className="text-sky-300">go-ios</code>, or pair a BYOI Remote Mac in the{" "}
                  <strong>BYOI Remote Tether</strong> tab.
                </p>
              </div>
            ) : (
              <div className="grid gap-4 md:grid-cols-3">
                <div className="space-y-2">
                  {devices.map((d) => (
                    <button
                      key={d.id}
                      onClick={() => setSelectedDeviceId(d.id)}
                      className={`w-full rounded-xl border p-3 text-left transition ${
                        selectedDevice?.id === d.id
                          ? "border-sky-500/50 bg-sky-500/10"
                          : "border-slate-800 bg-slate-900/60 hover:border-slate-700"
                      }`}
                    >
                      <div className="flex items-center justify-between">
                        <span className="text-sm font-medium text-white">{d.name}</span>
                        <span className="rounded bg-slate-800 px-1.5 py-0.5 text-[10px] uppercase text-sky-300">
                          {d.platform}
                        </span>
                      </div>
                      <p className="mt-1 truncate font-mono text-[11px] text-slate-400">{d.id}</p>
                    </button>
                  ))}
                </div>

                {selectedDevice && (
                  <div className="space-y-4 rounded-xl border border-slate-800 bg-slate-900/60 p-4 md:col-span-2">
                    <div className="flex items-center justify-between">
                      <div>
                        <h3 className="font-semibold text-white">{selectedDevice.name}</h3>
                        <p className="text-xs text-slate-400">
                          {selectedDevice.platform.toUpperCase()} · {selectedDevice.kind} ·{" "}
                          {selectedDevice.transport}
                        </p>
                      </div>
                      {selectedDevice.platform === "android" && (
                        <button
                          onClick={() => void handleLaunchMirror()}
                          className="inline-flex items-center gap-1.5 rounded-lg bg-sky-500 px-3 py-1.5 text-xs font-semibold text-slate-950 hover:bg-sky-400"
                        >
                          <MonitorPlay className="h-3.5 w-3.5" />
                          Mirror &amp; Control (scrcpy)
                        </button>
                      )}
                    </div>

                    <div className="space-y-2">
                      <label className="block text-xs text-slate-400">
                        Optional Uncut PoC MP4 Recording Path
                      </label>
                      <input
                        value={pocRecordPath}
                        onChange={(e) => setPocRecordPath(e.target.value)}
                        placeholder="e.g. ./poc-auth-flow.mp4"
                        className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-slate-100"
                      />
                    </div>

                    <div className="flex gap-2">
                      <input
                        value={deeplinkUrl}
                        onChange={(e) => setDeeplinkUrl(e.target.value)}
                        placeholder="Enter deep link (e.g. tg://... or myapp://...)"
                        className="flex-1 rounded-lg border border-slate-700 bg-slate-950 px-3 py-1.5 text-xs text-slate-100"
                      />
                      <button
                        onClick={() => void handleOpenDeeplink()}
                        className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-800 px-3 py-1.5 text-xs font-medium text-slate-100 hover:bg-slate-700"
                      >
                        <ExternalLink className="h-3.5 w-3.5" />
                        Open Deep Link
                      </button>
                    </div>

                    {selectedDevice.platform === "android" && (
                      <div className="space-y-2">
                        <div className="flex items-center justify-between">
                          <span className="flex items-center gap-1.5 text-xs font-medium text-slate-300">
                            <Terminal className="h-3.5 w-3.5 text-sky-400" />
                            Recent Logcat &amp; Crash Highlights
                          </span>
                          <button
                            onClick={() => void handleLoadLogs()}
                            className="text-xs text-sky-400 hover:underline"
                          >
                            Pull Logs
                          </button>
                        </div>
                        <div className="max-h-48 overflow-y-auto rounded-lg border border-slate-800 bg-slate-950 p-2 font-mono text-[11px]">
                          {logs.length === 0 ? (
                            <p className="text-slate-500">Click "Pull Logs" to inspect Logcat.</p>
                          ) : (
                            logs.map((l, idx) => (
                              <div
                                key={idx}
                                className={
                                  l.is_crash
                                    ? "rounded bg-rose-500/20 px-1 text-rose-300"
                                    : "text-slate-300"
                                }
                              >
                                [{l.level.toUpperCase()}/{l.tag}] {l.message}
                              </div>
                            ))
                          )}
                        </div>
                      </div>
                    )}
                  </div>
                )}
              </div>
            )}
          </div>
        )}

        {section === "repro" && (
          <div className="mx-auto max-w-4xl space-y-6">
            <div>
              <h2 className="text-xl font-semibold text-white">
                Repro Lab — 1-Click PoC &amp; Bug Bundle
              </h2>
              <p className="text-sm text-slate-400">
                Package uncut video, synchronized user-flow steps, device/app metadata, and
                auto-redacted logs into a portable <code>.zip</code> bundle for security triage or
                engineering teams.
              </p>
            </div>

            <div className="space-y-4 rounded-xl border border-slate-800 bg-slate-900/60 p-4">
              <div className="grid gap-3 sm:grid-cols-2">
                <div className="sm:col-span-2">
                  <label className="mb-1 block text-xs text-slate-400">Report / PoC Title</label>
                  <input
                    value={pocTitle}
                    onChange={(e) => setPocTitle(e.target.value)}
                    className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
                  />
                </div>
                <div>
                  <label className="mb-1 block text-xs text-slate-400">App Identifier</label>
                  <input
                    value={pocAppId}
                    onChange={(e) => setPocAppId(e.target.value)}
                    className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
                  />
                </div>
                <div>
                  <label className="mb-1 block text-xs text-slate-400">App Version / Build</label>
                  <input
                    value={pocAppVersion}
                    onChange={(e) => setPocAppVersion(e.target.value)}
                    className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
                  />
                </div>
              </div>

              <div>
                <label className="mb-1 block text-xs text-slate-400">
                  User Flow Steps (1 step per line — synced to video offset)
                </label>
                <textarea
                  rows={4}
                  value={pocStepsText}
                  onChange={(e) => setPocStepsText(e.target.value)}
                  className="w-full rounded-lg border border-slate-700 bg-slate-950 p-3 font-mono text-xs text-slate-100"
                />
              </div>

              <div className="grid gap-3 sm:grid-cols-2">
                <div>
                  <label className="mb-1 block text-xs text-slate-400">Output Bundle Path</label>
                  <input
                    value={pocOutZip}
                    onChange={(e) => setPocOutZip(e.target.value)}
                    className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
                  />
                </div>
                <div className="flex items-end gap-4 pb-1.5 text-xs text-slate-300">
                  <label className="flex cursor-pointer items-center gap-2">
                    <input
                      type="checkbox"
                      checked={pocRealisticMode}
                      onChange={(e) => setPocRealisticMode(e.target.checked)}
                      className="accent-emerald-500"
                    />
                    Realistic PoC (Mock OFF)
                  </label>
                  <label className="flex cursor-pointer items-center gap-2">
                    <input
                      type="checkbox"
                      checked={pocRedact}
                      onChange={(e) => setPocRedact(e.target.checked)}
                      className="accent-sky-500"
                    />
                    Auto-Redact Tokens
                  </label>
                </div>
              </div>

              <div className="flex items-center justify-between pt-1">
                <span className="text-xs text-slate-400">
                  {pocStatus ?? "Includes manifest.json, poc-report.md, timeline.jsonl, logs & video."}
                </span>
                <button
                  onClick={() => void handleExportBundle()}
                  className="inline-flex items-center gap-2 rounded-lg bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-sky-400"
                >
                  <FileArchive className="h-3.5 w-3.5" />
                  Export PoC Bundle (.zip)
                </button>
              </div>
            </div>

            {pocPreview && (
              <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-4">
                <p className="mb-2 text-xs font-medium text-sky-300">
                  Generated poc-report.md Preview
                </p>
                <pre className="max-h-72 overflow-y-auto whitespace-pre-wrap rounded-lg bg-slate-950 p-3 font-mono text-[11px] text-slate-200">
                  {pocPreview}
                </pre>
              </div>
            )}
          </div>
        )}

        {section === "network" && (
          <div className="mx-auto max-w-4xl space-y-6">
            <div className="flex items-center justify-between">
              <div>
                <h2 className="text-xl font-semibold text-white">Network &amp; Chaos Lab</h2>
                <p className="text-sm text-slate-400">
                  OS-agnostic HTTP/HTTPS capture, 1-click fault injection, and Honest TLS Pinning
                  detection powered by the <code>mitmproxy</code> sidecar.
                </p>
              </div>
              <button
                onClick={() => void handleRefreshTraffic()}
                className="inline-flex items-center gap-2 rounded-lg border border-slate-700 bg-slate-800 px-3.5 py-2 text-xs font-medium text-slate-100 hover:bg-slate-700"
              >
                <RefreshCw className="h-3.5 w-3.5" />
                Refresh Traffic
              </button>
            </div>

            <div className="grid gap-3 sm:grid-cols-4">
              {(
                [
                  ["clean_realistic", "Clean Realistic", "Mock OFF · PoC safe"],
                  ["slow_3g", "Slow 3G", "+800ms latency"],
                  ["flaky_backend_500", "Backend 500", "Inject 500 on /api/"],
                  ["offline_drop", "Offline Drop", "Kill connections"],
                ] as [ChaosPreset, string, string][]
              ).map(([key, title, desc]) => (
                <button
                  key={key}
                  onClick={() => void handleApplyPreset(key)}
                  className={`rounded-xl border p-3.5 text-left transition ${
                    activePreset === key
                      ? "border-sky-500/60 bg-sky-500/15"
                      : "border-slate-800 bg-slate-900/60 hover:border-slate-700"
                  }`}
                >
                  <p className="text-sm font-semibold text-white">{title}</p>
                  <p className="mt-1 text-xs text-slate-400">{desc}</p>
                </button>
              ))}
            </div>

            {networkStatus && (
              <div className="rounded-lg border border-sky-500/30 bg-sky-500/10 px-4 py-2.5 text-xs text-sky-200">
                {networkStatus}
              </div>
            )}

            <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-4">
              <div className="mb-3 flex items-center justify-between">
                <span className="text-xs font-medium text-slate-200">
                  Captured HTTP/HTTPS &amp; Honest TLS Pinning Events
                </span>
                <code className="text-[11px] text-slate-400">
                  mobitether network start --port 8888
                </code>
              </div>
              {trafficEvents.length === 0 ? (
                <p className="text-xs text-slate-500">
                  No captured traffic events yet. Start the mitmproxy sidecar to stream HTTP/HTTPS
                  requests and TLS pinning alerts here.
                </p>
              ) : (
                <div className="max-h-72 space-y-1.5 overflow-y-auto font-mono text-[11px]">
                  {trafficEvents.map((ev, idx) => (
                    <div
                      key={idx}
                      className={`rounded border px-2.5 py-1.5 ${
                        ev.tls_pinned
                          ? "border-amber-500/40 bg-amber-500/10 text-amber-200"
                          : ev.status >= 500 || ev.kind === "chaos_dropped"
                            ? "border-rose-500/40 bg-rose-500/10 text-rose-200"
                            : "border-slate-800 bg-slate-950 text-slate-300"
                      }`}
                    >
                      <span className="font-semibold">
                        [{ev.tls_pinned ? "TLS PINNED" : ev.status || "DROP"}] {ev.method}
                      </span>{" "}
                      {ev.url} <span className="text-slate-500">({ev.duration_ms}ms)</span>
                      {ev.note && <div className="mt-0.5 text-[10px] opacity-80">{ev.note}</div>}
                    </div>
                  ))}
                </div>
              )}
            </div>
          </div>
        )}

        {section === "doctor" && (
          <div className="mx-auto max-w-4xl space-y-6">
            <div className="flex items-center justify-between">
              <div>
                <h2 className="text-xl font-semibold text-white">Environment Doctor</h2>
                <p className="text-sm text-slate-400">
                  Pre-flight diagnostics separating environment/toolchain issues from real app bugs.
                </p>
              </div>
              <button
                onClick={() => void refreshDoctor()}
                disabled={loadingDoctor}
                className="inline-flex items-center gap-2 rounded-lg border border-slate-700 bg-slate-800 px-3.5 py-2 text-xs font-medium text-slate-100 hover:bg-slate-700 disabled:opacity-50"
              >
                <RefreshCw className={`h-3.5 w-3.5 ${loadingDoctor ? "animate-spin" : ""}`} />
                Re-scan Host
              </button>
            </div>

            {doctor && (
              <>
                <div className="grid grid-cols-2 gap-3 sm:grid-cols-5">
                  <ReadinessCard label="Android Local" ready={doctor.android_ready} />
                  <ReadinessCard label="iOS Local" ready={doctor.ios_local_ready} />
                  <ReadinessCard label="iOS USB (No-Mac)" ready={doctor.ios_usb_ready} />
                  <ReadinessCard label="Network Lab" ready={doctor.network_lab_ready} />
                  <ReadinessCard label="Remote Tether" ready={doctor.remote_tether_ready} />
                </div>

                <div className="space-y-2.5">
                  {doctor.checks.map((check) => (
                    <div
                      key={check.id}
                      className="rounded-xl border border-slate-800 bg-slate-900/60 p-4"
                    >
                      <div className="flex items-start justify-between gap-4">
                        <div>
                          <div className="flex items-center gap-2">
                            <span className="font-medium text-slate-100">{check.name}</span>
                            <span className="rounded bg-slate-800 px-2 py-0.5 text-[11px] text-slate-400">
                              {check.category}
                            </span>
                          </div>
                          {check.version && (
                            <p className="mt-1 font-mono text-xs text-slate-400">{check.version}</p>
                          )}
                          {check.remediation && (
                            <p className="mt-1.5 text-xs text-amber-300/90">{check.remediation}</p>
                          )}
                        </div>
                        <span
                          className={`inline-flex items-center gap-1 rounded-full border px-2.5 py-0.5 text-xs font-medium ${
                            check.status === "available"
                              ? "border-emerald-500/30 bg-emerald-500/15 text-emerald-300"
                              : check.status === "not_applicable"
                                ? "border-slate-700 bg-slate-800 text-slate-400"
                                : "border-amber-500/30 bg-amber-500/15 text-amber-300"
                          }`}
                        >
                          {check.status === "available" ? (
                            <CheckCircle2 className="h-3.5 w-3.5" />
                          ) : (
                            <XCircle className="h-3.5 w-3.5" />
                          )}
                          {check.status.replace("_", " ")}
                        </span>
                      </div>
                    </div>
                  ))}
                </div>
              </>
            )}
          </div>
        )}

        {section === "matrix" && (
          <div className="mx-auto max-w-4xl space-y-6">
            <div>
              <h2 className="text-xl font-semibold text-white">Honest Capability Matrix</h2>
              <p className="text-sm text-slate-400">
                Explicit per-capability support status — MobiTether never claims unsupported iOS or
                TLS-pinned features will silently succeed.
              </p>
            </div>

            <div className="flex flex-wrap items-center gap-3 rounded-xl border border-slate-800 bg-slate-900/60 p-4">
              <div className="flex items-center gap-2">
                <span className="text-xs text-slate-400">Platform:</span>
                {(["android", "ios"] as Platform[]).map((p) => (
                  <button
                    key={p}
                    onClick={() => {
                      setPlatform(p);
                      setDeviceKind(p === "android" ? "emulator" : "simulator");
                    }}
                    className={`rounded-md px-3 py-1 text-xs font-medium capitalize ${
                      platform === p
                        ? "bg-sky-500 text-slate-950"
                        : "bg-slate-800 text-slate-300 hover:bg-slate-700"
                    }`}
                  >
                    {p}
                  </button>
                ))}
              </div>

              <div className="flex items-center gap-2">
                <span className="text-xs text-slate-400">Target:</span>
                {(["emulator", "simulator", "physical"] as DeviceKind[]).map((k) => (
                  <button
                    key={k}
                    onClick={() => setDeviceKind(k)}
                    className={`rounded-md px-3 py-1 text-xs font-medium capitalize ${
                      deviceKind === k
                        ? "bg-sky-500 text-slate-950"
                        : "bg-slate-800 text-slate-300 hover:bg-slate-700"
                    }`}
                  >
                    {k}
                  </button>
                ))}
              </div>

              <label className="ml-auto flex cursor-pointer items-center gap-2 text-xs text-slate-300">
                <input
                  type="checkbox"
                  checked={remoteMac}
                  onChange={(e) => setRemoteMac(e.target.checked)}
                  className="rounded border-slate-700 bg-slate-800 accent-sky-500"
                />
                Simulate BYOI Remote Mac Tether
              </label>
            </div>

            {matrix && (
              <div className="space-y-2.5">
                {matrix.entries.map((entry) => (
                  <div
                    key={entry.key}
                    className="rounded-xl border border-slate-800 bg-slate-900/60 p-4"
                  >
                    <div className="flex items-start justify-between gap-4">
                      <div>
                        <p className="font-medium text-slate-100">{entry.label}</p>
                        <p className="mt-1 text-xs text-slate-400">{entry.reason}</p>
                        {entry.remediation && (
                          <p className="mt-1 text-xs text-sky-300">{entry.remediation}</p>
                        )}
                      </div>
                      <span
                        className={`shrink-0 rounded-full border px-2.5 py-0.5 text-[11px] font-medium ${statusStyle(entry.status)}`}
                      >
                        {entry.status.replaceAll("_", " ")}
                      </span>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>
        )}

        {section === "tether" && (
          <div className="mx-auto max-w-4xl space-y-6">
            <div>
              <h2 className="text-xl font-semibold text-white">BYOI Remote Mac Connection Wizard</h2>
              <p className="text-sm text-slate-400">
                Run <code className="text-sky-300">mobitether-agent</code> on your own Mac and
                connect over LAN, Tailscale, WireGuard, or SSH tunnel. Zero hosted infrastructure.
              </p>
            </div>

            <div className="space-y-3 rounded-xl border border-slate-800 bg-slate-900/60 p-4">
              <div className="grid gap-3 sm:grid-cols-2">
                <div>
                  <label className="mb-1 block text-xs text-slate-400">Remote Agent URL</label>
                  <input
                    value={remoteUrl}
                    onChange={(e) => setRemoteUrl(e.target.value)}
                    placeholder="http://100.64.0.5:9470 or http://127.0.0.1:9470"
                    className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
                  />
                </div>
                <div>
                  <label className="mb-1 block text-xs text-slate-400">One-Time Pairing Token</label>
                  <input
                    value={remoteToken}
                    onChange={(e) => setRemoteToken(e.target.value)}
                    placeholder="mt_..."
                    className="w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-xs text-slate-100"
                  />
                </div>
              </div>
              <div className="flex items-center justify-between">
                <span className="text-xs text-slate-400">
                  {remoteStatus ?? "Never expose mobitether-agent directly to the public Internet."}
                </span>
                <button
                  onClick={() => void handleProbeRemote()}
                  className="rounded-lg bg-sky-500 px-4 py-2 text-xs font-semibold text-slate-950 hover:bg-sky-400"
                >
                  Test &amp; Tether Mac
                </button>
              </div>
            </div>

            <div className="grid gap-3 md:grid-cols-2">
              {REMOTE_METHODS.map((m) => (
                <div
                  key={m.name}
                  className="rounded-xl border border-slate-800 bg-slate-900/60 p-4 hover:border-sky-500/40"
                >
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2 font-medium text-slate-100">
                      <Wifi className="h-4 w-4 text-sky-400" />
                      {m.name}
                    </div>
                    <span className="rounded-full bg-sky-500/15 px-2 py-0.5 text-[11px] font-medium text-sky-300">
                      {m.badge}
                    </span>
                  </div>
                  <p className="mt-2 text-xs text-slate-300">{m.when}</p>
                  <p className="mt-1 text-xs text-slate-400">{m.req}</p>
                </div>
              ))}
            </div>
          </div>
        )}
      </main>
    </div>
  );
}

function NavButton({
  active,
  onClick,
  icon,
  label,
}: {
  active: boolean;
  onClick: () => void;
  icon: React.ReactNode;
  label: string;
}) {
  return (
    <button
      onClick={onClick}
      className={`flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-left text-sm font-medium transition ${
        active
          ? "bg-sky-500/15 text-sky-300 ring-1 ring-sky-500/30"
          : "text-slate-400 hover:bg-slate-800/70 hover:text-slate-200"
      }`}
    >
      {icon}
      {label}
    </button>
  );
}

function ReadinessCard({ label, ready }: { label: string; ready: boolean }) {
  return (
    <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-3.5">
      <p className="text-xs text-slate-400">{label}</p>
      <p className={`mt-1 text-sm font-semibold ${ready ? "text-emerald-300" : "text-amber-300"}`}>
        {ready ? "Ready" : "Needs Setup"}
      </p>
    </div>
  );
}
