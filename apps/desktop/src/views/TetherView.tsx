import { useState } from "react";
import { Check, CheckCircle2, Copy, Globe, KeyRound, Laptop, Loader2, Lock, Server, Terminal, Wifi, XCircle } from "lucide-react";
import type { LucideIcon } from "lucide-react";
import type { Workbench } from "../state/useWorkbench";
import { Badge, Button, Field, PageHeader, Panel, cn } from "../components/ui";

const TRANSPORTS: Array<{ id: string; name: string; badge: string; when: string; req: string; icon: LucideIcon; url: string }> = [
  { id: "lan", name: "Same LAN", badge: "Easiest", when: "PC and Mac on the same Wi-Fi / LAN", req: "mDNS discovery + one-time pairing token", icon: Wifi, url: "http://mac-mini.local:9470" },
  { id: "tailscale", name: "Tailscale", badge: "Recommended", when: "Mac at home, PC at office or school", req: "Your own tailnet + Access Grants · no public ports", icon: Lock, url: "http://my-mac.tailnet-name.ts.net:9470" },
  { id: "wireguard", name: "WireGuard", badge: "Self-managed", when: "You already run a private VPN", req: "User-managed WireGuard endpoint", icon: Globe, url: "http://10.8.0.2:9470" },
  { id: "ssh", name: "SSH tunnel", badge: "Server", when: "Dedicated Mac mini / Mac Studio", req: "ssh -L 9470:127.0.0.1:9470 user@mac", icon: Terminal, url: "http://127.0.0.1:9470" },
  { id: "cloud", name: "My Cloud Mac", badge: "BYO cloud", when: "A Mac instance you rent yourself", req: "Install mobitether-agent on your rented Mac", icon: Server, url: "http://203.0.113.10:9470" },
];

export function TetherView({ wb }: { wb: Workbench }) {
  const [transport, setTransport] = useState("tailscale");
  const [copied, setCopied] = useState(false);
  const t = TRANSPORTS.find((x) => x.id === transport)!;
  const agentCmd = "mobitether-agent --bind 0.0.0.0:9470";

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(agentCmd);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    } catch {
      wb.notify("warn", "Clipboard unavailable — copy the command manually.");
    }
  };

  const connected = wb.remoteState === "connected";

  return (
    <div className="mx-auto max-w-[1100px] p-5">
      <PageHeader
        title="Remote Mac Tether"
        description="Bring your own Mac to unlock iOS Simulator, Xcode and XCTest from Windows or Linux. Everything runs over your private channel — no hosted cloud, no accounts."
        actions={
          connected ? (
            <Badge tone="success" dot>Connected · {wb.remoteUrl}</Badge>
          ) : (
            <Badge dot>Not connected</Badge>
          )
        }
      />

      <div className="space-y-4">
        <Step n={1} title="Choose how your PC reaches the Mac" done>
          <div className="grid grid-cols-1 gap-2 md:grid-cols-2 xl:grid-cols-5">
            {TRANSPORTS.map((x) => (
              <button
                key={x.id}
                type="button"
                onClick={() => {
                  setTransport(x.id);
                  wb.setRemoteUrl(x.url);
                }}
                aria-pressed={transport === x.id}
                className={cn(
                  "flex flex-col gap-2 rounded-lg border p-3 text-left transition-colors",
                  transport === x.id ? "border-accent/60 bg-accent/[0.07]" : "border-line bg-surface hover:border-line-strong",
                )}
              >
                <div className="flex items-center justify-between">
                  <x.icon className={cn("h-4 w-4", transport === x.id ? "text-accent" : "text-muted")} />
                  <Badge tone={x.id === "tailscale" ? "accent" : "neutral"}>{x.badge}</Badge>
                </div>
                <p className="text-[12.5px] font-semibold text-fg">{x.name}</p>
                <p className="text-[11px] leading-relaxed text-muted">{x.when}</p>
              </button>
            ))}
          </div>
          <p className="mono mt-2 text-[11px] text-muted">→ {t.req}</p>
        </Step>

        <Step n={2} title="Start the agent on your Mac" done={connected}>
          <div className="flex items-center gap-2 rounded-md border border-line bg-bg px-3 py-2.5">
            <span className="mono select-none text-faint">$</span>
            <code className="mono flex-1 truncate text-[12px] text-fg">{agentCmd}</code>
            <Button size="sm" variant="ghost" icon={copied ? Check : Copy} onClick={() => void copy()}>
              {copied ? "Copied" : "Copy"}
            </Button>
          </div>
          <p className="mt-2 text-[11.5px] text-muted">The agent prints a one-time Bearer pairing token. It never opens public ports by itself.</p>
        </Step>

        <Step n={3} title="Pair & verify" done={connected}>
          <div className="grid grid-cols-1 gap-3 md:grid-cols-[1fr_1fr_auto] md:items-end">
            <Field label="Agent URL">
              <input className="input mono text-[12px]" value={wb.remoteUrl} onChange={(e) => wb.setRemoteUrl(e.target.value)} />
            </Field>
            <Field label="Pairing token">
              <div className="relative">
                <KeyRound className="absolute left-2.5 top-2.5 h-3.5 w-3.5 text-faint" />
                <input
                  className="input mono pl-8 text-[12px]"
                  type="password"
                  value={wb.remoteToken}
                  onChange={(e) => wb.setRemoteToken(e.target.value)}
                  placeholder="mt_pair_…"
                />
              </div>
            </Field>
            <Button
              variant="primary"
              icon={wb.remoteState === "connecting" ? Loader2 : Laptop}
              onClick={() => void wb.probeRemote()}
              disabled={wb.remoteState === "connecting" || !wb.remoteUrl}
              className={cn(wb.remoteState === "connecting" && "[&>svg]:animate-spin")}
            >
              {wb.remoteState === "connecting" ? "Connecting…" : "Test & connect"}
            </Button>
          </div>

          {wb.remoteState === "connected" && wb.remoteReport && (
            <div className="mt-3 grid grid-cols-2 gap-2 md:grid-cols-4">
              <Ready ok label="Agent reachable" />
              <Ready ok={wb.remoteReport.ios_local_ready} label="Xcode / simctl" />
              <Ready ok={wb.remoteReport.android_ready} label="Android tools" />
              <Ready ok={wb.remoteReport.network_lab_ready} label="Network Lab" />
            </div>
          )}
          {wb.remoteState === "failed" && (
            <div className="mt-3 flex items-start gap-2 rounded-md border border-danger/30 bg-danger/10 px-3 py-2 text-[12px] text-danger">
              <XCircle className="mt-px h-4 w-4 shrink-0" />
              <span className="mono break-all">{wb.remoteError}</span>
            </div>
          )}
        </Step>
      </div>

      <Panel className="mt-4" title="Security model" icon={Lock}>
        <ul className="grid grid-cols-1 gap-2 text-[12px] text-fg-2 md:grid-cols-3">
          <li>• One-time Bearer pairing token per session</li>
          <li>• Private transports only (LAN, tailnet, VPN, SSH)</li>
          <li>• No MobiTether-hosted servers or accounts</li>
        </ul>
      </Panel>
    </div>
  );
}

function Step({ n, title, done, children }: { n: number; title: string; done?: boolean; children: React.ReactNode }) {
  return (
    <section className="flex gap-4">
      <div className="flex flex-col items-center">
        <span
          className={cn(
            "mono flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-[12px] font-semibold ring-1",
            done ? "bg-success/15 text-success ring-success/40" : "bg-surface-3 text-fg-2 ring-line-strong",
          )}
        >
          {done ? <Check className="h-3.5 w-3.5" strokeWidth={3} /> : n}
        </span>
        <span className="mt-1 w-px flex-1 bg-line" />
      </div>
      <div className="min-w-0 flex-1 pb-2">
        <h3 className="mb-2.5 pt-1 text-[13px] font-semibold text-fg">{title}</h3>
        {children}
      </div>
    </section>
  );
}

function Ready({ ok, label }: { ok: boolean; label: string }) {
  return (
    <div className="flex items-center gap-2 rounded-md border border-line bg-surface-2 px-2.5 py-2 text-[12px]">
      {ok ? <CheckCircle2 className="h-4 w-4 text-success" /> : <XCircle className="h-4 w-4 text-warn" />}
      <span className="text-fg">{label}</span>
    </div>
  );
}
