import { useState } from "react";
import { Apple, Check, CheckCircle2, CircleDashed, Copy, Laptop, Network, RefreshCw, Smartphone, Stethoscope, Usb, XCircle } from "lucide-react";
import type { LucideIcon } from "lucide-react";
import type { DeviceKind, DoctorCheck, HostOs, Platform } from "../types";
import type { Workbench } from "../state/useWorkbench";
import { Badge, Button, PageHeader, Panel, Segmented, Switch, cn } from "../components/ui";
import { CAPABILITY_META } from "./WorkbenchView";

function quickInstallCommand(toolId: string, os: HostOs): string | null {
  const win: Record<string, string> = {
    adb: "winget install Google.PlatformTools",
    scrcpy: "winget install Genymobile.scrcpy",
    "go-ios": "go install github.com/danielpaulus/go-ios@latest",
    mitmproxy: "pipx install mitmproxy",
    tailscale: "winget install Tailscale.Tailscale",
  };
  const mac: Record<string, string> = {
    adb: "brew install --cask android-platform-tools",
    scrcpy: "brew install scrcpy",
    "go-ios": "brew install go-ios",
    mitmproxy: "brew install mitmproxy",
    tailscale: "brew install --cask tailscale",
  };
  const linux: Record<string, string> = {
    adb: "sudo apt-get install -y android-tools-adb",
    scrcpy: "sudo apt-get install -y scrcpy",
    "go-ios": "go install github.com/danielpaulus/go-ios@latest",
    mitmproxy: "pipx install mitmproxy",
    tailscale: "curl -fsSL https://tailscale.com/install.sh | sh",
  };
  const map = os === "windows" ? win : os === "mac_os" ? mac : linux;
  return map[toolId] ?? null;
}

export function EnvironmentView({ wb }: { wb: Workbench }) {
  const d = wb.doctor;
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const copyInstall = async (id: string, cmd: string) => {
    try {
      await navigator.clipboard.writeText(cmd);
      setCopiedId(id);
      wb.notify("success", `Copied: ${cmd}`);
      window.setTimeout(() => setCopiedId(null), 1600);
    } catch {
      wb.notify("info", cmd);
    }
  };
  const tiles: Array<{ label: string; ok: boolean | undefined; icon: LucideIcon; body: string }> = [
    { label: "Android", ok: d?.android_ready, icon: Smartphone, body: "adb · scrcpy · emulator" },
    { label: "iOS (USB, no Mac)", ok: d?.ios_usb_ready, icon: Usb, body: "go-ios on Windows/Linux" },
    { label: "iOS (local Xcode)", ok: d?.ios_local_ready, icon: Apple, body: "xcrun simctl · devicectl" },
    { label: "Network Lab", ok: d?.network_lab_ready, icon: Network, body: "mitmproxy sidecar" },
    { label: "Remote Tether", ok: d?.remote_tether_ready, icon: Laptop, body: "Tailscale / SSH / LAN" },
  ];

  const groups = (d?.checks ?? []).reduce<Record<string, DoctorCheck[]>>((acc, c) => {
    (acc[c.category] ??= []).push(c);
    return acc;
  }, {});

  return (
    <div className="mx-auto max-w-[1280px] p-5">
      <PageHeader
        title="Environment"
        description="Toolchain doctor and the Honest Capability Matrix — exactly what works on this host, and how to unlock the rest."
        actions={
          <Button icon={RefreshCw} onClick={() => void wb.refreshDoctor()} disabled={wb.loadingDoctor}>
            {wb.loadingDoctor ? "Scanning…" : "Re-run doctor"}
          </Button>
        }
      />

      <div className="grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-5">
        {tiles.map((t) => (
          <div key={t.label} className="rounded-lg border border-line bg-surface p-3.5">
            <div className="flex items-center justify-between">
              <t.icon className="h-4 w-4 text-muted" />
              {t.ok === undefined ? (
                <CircleDashed className="h-4 w-4 text-faint" />
              ) : t.ok ? (
                <CheckCircle2 className="h-4 w-4 text-success" />
              ) : (
                <XCircle className="h-4 w-4 text-warn" />
              )}
            </div>
            <p className="mt-3 text-[13px] font-semibold text-fg">{t.label}</p>
            <p className="text-[11px] text-muted">{t.body}</p>
          </div>
        ))}
      </div>

      <div className="mt-4 grid grid-cols-1 gap-4 xl:grid-cols-[1fr_1fr]">
        <Panel title="Toolchain" icon={Stethoscope} subtitle={d ? `Host: ${d.host_os} · ${new Date(d.generated_at).toLocaleTimeString()}` : undefined} bodyClassName="p-0">
          {Object.entries(groups).map(([cat, checks]) => (
            <div key={cat}>
              <div className="label border-b border-line bg-surface-2/60 px-3.5 py-1.5 text-[10px]">{cat}</div>
              {checks.map((c) => {
                const installCmd = c.status === "missing" && d ? quickInstallCommand(c.id, d.host_os) : null;
                return (
                <div key={c.id} className="flex items-start gap-3 border-b border-line/60 px-3.5 py-2.5 last:border-b-0">
                  <span className="mt-0.5">
                    {c.status === "available" ? (
                      <CheckCircle2 className="h-4 w-4 text-success" />
                    ) : c.status === "missing" ? (
                      <XCircle className="h-4 w-4 text-warn" />
                    ) : (
                      <CircleDashed className="h-4 w-4 text-faint" />
                    )}
                  </span>
                  <div className="min-w-0 flex-1">
                    <p className="text-[12.5px] font-medium text-fg">{c.name}</p>
                    <p className="mono truncate text-[10.5px] text-muted">{c.version ?? c.executable_path ?? c.required_for.join(" · ")}</p>
                    {c.remediation && <p className="mt-1 text-[11.5px] leading-relaxed text-accent">→ {c.remediation}</p>}
                    {installCmd && (
                      <button
                        type="button"
                        onClick={() => void copyInstall(c.id, installCmd)}
                        className="mono mt-1.5 inline-flex items-center gap-1.5 rounded border border-line bg-bg px-2 py-0.5 text-[10.5px] text-fg-2 hover:border-accent/60 hover:text-fg"
                      >
                        {copiedId === c.id ? <Check className="h-3 w-3 text-success" /> : <Copy className="h-3 w-3 text-muted" />}
                        {installCmd}
                      </button>
                    )}
                  </div>
                  <Badge tone={c.status === "available" ? "success" : c.status === "missing" ? "warn" : "neutral"}>
                    {c.status.replace("_", " ")}
                  </Badge>
                </div>
                );
              })}
            </div>
          ))}
        </Panel>

        <Panel
          title="Capability explorer"
          subtitle="Simulate any target to see what's possible from this host"
          actions={wb.matrix && <Badge>{wb.matrix.host_os}</Badge>}
          bodyClassName="p-0"
        >
          <div className="flex flex-wrap items-center gap-2 border-b border-line px-3.5 py-2.5">
            <Segmented<Platform>
              size="sm"
              value={wb.platform}
              onChange={wb.setPlatform}
              options={[
                { value: "android", label: "Android" },
                { value: "ios", label: "iOS" },
              ]}
            />
            <Segmented<DeviceKind>
              size="sm"
              value={wb.deviceKind}
              onChange={wb.setDeviceKind}
              options={[
                { value: "emulator", label: "Emulator" },
                { value: "simulator", label: "Simulator" },
                { value: "physical", label: "Physical" },
              ]}
            />
            <div className="ml-auto w-48">
              <Switch checked={wb.remoteMac} onChange={wb.setRemoteMac} label="Remote Mac tethered" />
            </div>
          </div>
          <div className="divide-y divide-line">
            {wb.matrix?.entries.map((e) => (
              <div key={e.key} className="flex gap-3 px-3.5 py-3">
                <div className="min-w-0 flex-1">
                  <p className="text-[12.5px] font-medium text-fg">{e.label}</p>
                  <p className="mt-0.5 text-[11.5px] leading-relaxed text-muted">{e.reason}</p>
                  {e.remediation && <p className="mt-1 text-[11.5px] text-accent">→ {e.remediation}</p>}
                </div>
                <Badge tone={CAPABILITY_META[e.status].tone} dot className={cn("self-start")}>
                  {CAPABILITY_META[e.status].label}
                </Badge>
              </div>
            ))}
          </div>
        </Panel>
      </div>
    </div>
  );
}
