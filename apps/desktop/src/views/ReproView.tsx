import { ArrowDown, ArrowUp, Check, Circle, FileArchive, FileText, GripVertical, Plus, ShieldCheck, Trash2, X, Zap } from "lucide-react";
import type { Workbench } from "../state/useWorkbench";
import { formatBytes } from "../state/useWorkbench";
import { Badge, Button, Field, PageHeader, Panel, Switch, cn } from "../components/ui";
import { isPreviewRuntime } from "../api";

function buildLocalPreview(wb: Workbench): string {
  const d = wb.selectedDevice;
  return [
    `# ${wb.pocTitle || "Untitled PoC"}`,
    "",
    `- **Session Mode**: \`${wb.realisticMode ? "realistic_poc" : "standard"}\``,
    `- **Network Mock**: \`${wb.realisticMode ? "OFF" : "ON"}\` · **Proxy Tampering**: \`OFF\``,
    `- **Device**: \`${d?.name ?? "—"}\` (${d?.platform ?? "?"} ${d?.kind ?? ""}, ${d?.os_version ?? "unknown OS"})`,
    `- **App**: \`${wb.pocAppId || "—"}\` v${wb.pocAppVersion || "?"}`,
    "",
    "## Steps to Reproduce",
    ...wb.pocSteps.filter((s) => s.trim()).map((s, i) => `${i + 1}. ${s}`),
    "",
    "## Expected",
    wb.pocExpected || "_not provided_",
    "",
    "## Actual Impact",
    wb.pocImpact || "_not provided_",
    "",
    "## Evidence",
    `- Video: ${wb.mirror?.recordPath ?? "_none_"}`,
    `- Logs: ${wb.logs.length} lines (${wb.stats.crashes} crash)`,
    `- Timeline: ${wb.timeline.length} events`,
    `- Redaction on native export: ${wb.pocRedact ? "enabled" : "disabled"} (draft text is not redacted)`,
  ].join("\n");
}

export function ReproView({ wb }: { wb: Workbench }) {
  const checks: Array<{ ok: boolean; label: string; hint: string; fix?: () => void; fixLabel?: string }> = [
    {
      ok: Boolean(wb.mirror?.recordPath),
      label: "Uncut PoC video recorded",
      hint: "Reviewers asked for a clear PoC video in the affected client.",
      fix: () => wb.setView("workbench"),
      fixLabel: "Start mirror + REC",
    },
    {
      ok: wb.mirror ? wb.mirror.showTouches : wb.showTouches,
      label: "Real user flow visible (show touches)",
      hint: "Taps are rendered on screen so the actual user flow is obvious.",
    },
    {
      ok: wb.realisticMode,
      label: "Realistic conditions (no mock / tampering)",
      hint: "Chaos or mocked responses make a triage PoC non-credible.",
      fix: () => void wb.applyPreset("clean_realistic"),
      fixLabel: "Switch to Realistic",
    },
    {
      ok: Boolean(wb.pocAppId.trim() && wb.pocAppVersion.trim()),
      label: "Affected client & version identified",
      hint: "Package / bundle id plus the exact build under test.",
    },
    {
      ok: wb.pocSteps.filter((s) => s.trim()).length >= 2,
      label: "Step-by-step reproduction",
      hint: "At least two concrete, ordered steps from a clean state.",
    },
    {
      ok: Boolean(wb.pocImpact.trim()),
      label: "Resulting impact in the client",
      hint: "What the user/attacker gains, observed in the client UI.",
    },
    {
      ok: wb.logs.length > 0,
      label: "Device logs attached",
      hint: "Logcat / unified logs corroborate the video.",
      fix: () => void wb.loadLogs(),
      fixLabel: "Capture logs",
    },
    { ok: wb.pocRedact, label: "Secrets auto-redacted", hint: "Bearer tokens, JWTs, cookies and API keys are masked." },
  ];
  const score = checks.filter((c) => c.ok).length;
  const pct = Math.round((score / checks.length) * 100);

  const updateStep = (i: number, v: string) => wb.setPocSteps(wb.pocSteps.map((s, j) => (j === i ? v : s)));
  const removeStep = (i: number) => wb.setPocSteps(wb.pocSteps.filter((_, j) => j !== i));
  const moveStep = (i: number, dir: -1 | 1) => {
    const j = i + dir;
    if (j < 0 || j >= wb.pocSteps.length) return;
    const next = [...wb.pocSteps];
    [next[i], next[j]] = [next[j], next[i]];
    wb.setPocSteps(next);
  };

  const preview = wb.pocPreview ?? buildLocalPreview(wb);

  return (
    <div className="mx-auto max-w-[1280px] p-5">
      <PageHeader
        title="Repro & PoC Studio"
        description="Turn a captured session into a reviewer-ready bundle: uncut video, steps, logs, timeline and redacted evidence in a single portable .zip."
        actions={
          <Button variant="primary" icon={FileArchive} onClick={() => void wb.exportBundle()} disabled={wb.exporting}>
            {wb.exporting ? "Exporting…" : isPreviewRuntime ? "Preview report" : "Export bundle"}
          </Button>
        }
      />

      <div className="grid grid-cols-1 gap-5 xl:grid-cols-[minmax(0,1fr)_340px]">
        <div className="min-w-0 space-y-4">
          {/* mode */}
          <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
            <ModeCard
              active={wb.realisticMode}
              onClick={() => void wb.applyPreset("clean_realistic")}
              icon={ShieldCheck}
              title="Realistic PoC"
              body="Mock OFF · Proxy tampering OFF. Use for security triage submissions."
              tone="success"
            />
            <ModeCard
              active={!wb.realisticMode}
              onClick={() => wb.setView("network")}
              icon={Zap}
              title="Standard / Chaos"
              body="Mocks or chaos rules may be active. Great for QA, not for triage."
              tone="warn"
            />
          </div>

          <Panel title="Report" icon={FileText}>
            <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
              <Field label="Title">
                <input className="input" placeholder="Give this reproduction a clear name" value={wb.pocTitle} onChange={(e) => wb.setPocTitle(e.target.value)} />
              </Field>
              <Field label="App identifier">
                <input className="input mono text-[12px]" placeholder="com.example.app" value={wb.pocAppId} onChange={(e) => wb.setPocAppId(e.target.value)} />
              </Field>
              <Field label="Version">
                <input className="input mono text-[12px]" value={wb.pocAppVersion} onChange={(e) => wb.setPocAppVersion(e.target.value)} />
              </Field>
            </div>
            <div className="mt-3 grid grid-cols-1 gap-3 md:grid-cols-2">
              <Field label="Expected behavior">
                <textarea className="textarea h-[72px] resize-none" value={wb.pocExpected} onChange={(e) => wb.setPocExpected(e.target.value)} />
              </Field>
              <Field label="Actual impact in client">
                <textarea className="textarea h-[72px] resize-none" value={wb.pocImpact} onChange={(e) => wb.setPocImpact(e.target.value)} />
              </Field>
            </div>
          </Panel>

          <Panel
            title="Steps to reproduce"
            icon={GripVertical}
            actions={
              <Button size="sm" icon={Plus} onClick={() => wb.setPocSteps([...wb.pocSteps, ""])}>
                Add step
              </Button>
            }
            bodyClassName="p-2"
          >
            <ol className="space-y-1">
              {wb.pocSteps.map((s, i) => (
                <li key={i} className="group flex flex-wrap items-center gap-2 rounded-md px-1.5 py-1 hover:bg-surface-2">
                  <span className="mono flex h-6 w-6 shrink-0 items-center justify-center rounded-md bg-surface-3 text-[11px] font-semibold text-fg-2">
                    {i + 1}
                  </span>
                  <input
                    className="h-8 min-w-0 flex-1 bg-transparent text-[12.5px] text-fg placeholder:text-faint"
                    aria-label={`Step ${i + 1}`}
                    value={s}
                    placeholder="Describe the action…"
                    onChange={(e) => updateStep(i, e.target.value)}
                  />
                  <span className="flex">
                    <Button size="icon" variant="ghost" icon={ArrowUp} disabled={i === 0} onClick={() => moveStep(i, -1)} aria-label="Move up" />
                    <Button size="icon" variant="ghost" icon={ArrowDown} disabled={i === wb.pocSteps.length - 1} onClick={() => moveStep(i, 1)} aria-label="Move down" />
                    <Button size="icon" variant="ghost" icon={Trash2} onClick={() => removeStep(i)} aria-label="Remove" />
                  </span>
                </li>
              ))}
            </ol>
          </Panel>

          <Panel title="Evidence & output" icon={FileArchive}>
            <div className="grid grid-cols-3 gap-2">
              <Evidence label="Video" value={wb.mirror?.recordPath ? wb.mirror.recordPath.split("/").pop()! : "—"} ok={Boolean(wb.mirror?.recordPath)} />
              <Evidence label="Log lines" value={String(wb.logs.length)} ok={wb.logs.length > 0} />
              <Evidence label="Timeline events" value={String(wb.timeline.length)} ok={wb.timeline.length > 0} />
            </div>
            <div className="mt-3 grid grid-cols-1 gap-3 md:grid-cols-2">
              <Field label="Output .zip path">
                <input className="input mono text-[12px]" value={wb.pocOutZip} onChange={(e) => wb.setPocOutZip(e.target.value)} />
              </Field>
              <div className="pt-4">
                <Switch
                  checked={wb.pocRedact}
                  onChange={wb.setPocRedact}
                  label="Auto-redact secrets"
                  description="Masks Bearer tokens, JWTs, cookies and API keys in logs & reports."
                />
              </div>
            </div>
            {isPreviewRuntime && <p className="mt-3 text-[12px] text-muted">Browser preview only. No ZIP is written; export redacted evidence from the desktop app.</p>}
            {wb.lastExport && !isPreviewRuntime && (
              <div className="mt-3 flex items-center gap-2 rounded-md border border-success/30 bg-success/10 px-3 py-2 text-[12px] text-success">
                <Check className="h-4 w-4" />
                <span className="mono flex-1 truncate">{wb.lastExport.path}</span>
                <span className="mono">{formatBytes(wb.lastExport.bytes)}</span>
              </div>
            )}
          </Panel>
        </div>

        {/* right rail */}
        <div className="min-w-0 space-y-4 xl:sticky xl:top-0 xl:self-start">
          <Panel
            title="Triage readiness"
            subtitle="Mapped to what security reviewers ask for"
            actions={<Badge tone={pct === 100 ? "success" : pct >= 60 ? "warn" : "danger"}>{score}/{checks.length}</Badge>}
            bodyClassName="p-0"
          >
            <div className="px-3.5 pt-3">
              <div className="h-1.5 overflow-hidden rounded-full bg-surface-3">
                <div
                  className={cn("h-full rounded-full transition-all", pct === 100 ? "bg-success" : pct >= 60 ? "bg-warn" : "bg-danger")}
                  style={{ width: `${pct}%` }}
                />
              </div>
            </div>
            <ul className="p-2">
              {checks.map((c) => (
                <li key={c.label} className="flex items-start gap-2.5 rounded-md px-1.5 py-1.5">
                  <span
                    className={cn(
                      "mt-px flex h-4 w-4 shrink-0 items-center justify-center rounded-full",
                      c.ok ? "bg-success/15 text-success" : "bg-surface-3 text-faint",
                    )}
                  >
                    {c.ok ? <Check className="h-2.5 w-2.5" strokeWidth={3} /> : <X className="h-2.5 w-2.5" strokeWidth={3} />}
                  </span>
                  <div className="min-w-0 flex-1">
                    <p className={cn("text-[12px] font-medium", c.ok ? "text-fg" : "text-fg-2")}>{c.label}</p>
                    <p className="text-[11px] leading-relaxed text-muted">{c.hint}</p>
                  </div>
                  {!c.ok && c.fix && (
                    <button type="button" onClick={c.fix} className="shrink-0 text-[11px] font-medium text-accent hover:underline">
                      {c.fixLabel}
                    </button>
                  )}
                </li>
              ))}
            </ul>
          </Panel>

          <Panel
            title="poc-report.md"
            icon={FileText}
            actions={wb.pocPreview ? <Badge tone="success">exported</Badge> : <Badge>{isPreviewRuntime ? "preview only" : "live draft"}</Badge>}
            bodyClassName="p-0"
          >
            <pre className="mono max-h-[360px] overflow-auto whitespace-pre-wrap px-3.5 py-3 text-[11.5px] leading-relaxed text-fg-2">
              {preview}
            </pre>
          </Panel>

          {!wb.recording && wb.timeline.length === 0 && (
            <button
              type="button"
              onClick={() => {
                wb.toggleRecording();
                wb.setView("workbench");
              }}
              className="flex w-full items-center gap-3 rounded-lg border border-dashed border-line-strong p-3 text-left hover:border-rec/50 hover:bg-rec/5"
            >
              <Circle className="h-4 w-4 fill-rec text-rec" />
              <span>
                <span className="block text-[12.5px] font-medium text-fg">Record a fresh session</span>
                <span className="block text-[11px] text-muted">Captures a synchronized timeline you can attach here.</span>
              </span>
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

function ModeCard({
  active,
  onClick,
  icon: Icon,
  title,
  body,
  tone,
}: {
  active: boolean;
  onClick: () => void;
  icon: typeof ShieldCheck;
  title: string;
  body: string;
  tone: "success" | "warn";
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cn(
        "flex items-start gap-3 rounded-lg border p-3.5 text-left transition-colors",
        active
          ? tone === "success"
            ? "border-success/45 bg-success/[0.07]"
            : "border-warn/45 bg-warn/[0.07]"
          : "border-line bg-surface hover:border-line-strong",
      )}
    >
      <span
        className={cn(
          "flex h-8 w-8 shrink-0 items-center justify-center rounded-lg",
          active ? (tone === "success" ? "bg-success/15 text-success" : "bg-warn/15 text-warn") : "bg-surface-3 text-muted",
        )}
      >
        <Icon className="h-4 w-4" />
      </span>
      <span className="min-w-0 flex-1">
        <span className="flex items-center gap-2 text-[13px] font-semibold text-fg">
          {title}
          {active && <Badge tone={tone} dot>active</Badge>}
        </span>
        <span className="mt-0.5 block text-[11.5px] leading-relaxed text-muted">{body}</span>
      </span>
    </button>
  );
}

function Evidence({ label, value, ok }: { label: string; value: string; ok: boolean }) {
  return (
    <div className={cn("rounded-md border px-3 py-2", ok ? "border-line bg-surface-2" : "border-dashed border-line bg-transparent")}>
      <p className="label text-[10px]">{label}</p>
      <p className={cn("mono mt-0.5 truncate text-[12.5px] font-semibold", ok ? "text-fg" : "text-faint")}>{value}</p>
    </div>
  );
}
