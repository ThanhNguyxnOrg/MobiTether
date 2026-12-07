import { useEffect, useState } from "react";
import {
  Accessibility,
  CheckCircle2,
  FlaskConical,
  Play,
  ScrollText,
  ShieldCheck,
  TriangleAlert,
  XCircle,
} from "lucide-react";
import {
  BUILTIN_RECIPES,
  SAMPLE_UI_NODES,
  auditAccessibility,
  evaluateOracle,
  listRecipeTemplates,
  runRecipe,
  validateRecipeJson,
  type RecipeRunResult,
} from "../oracleApi";
import type { A11yAuditReport, OracleReport, Recipe, RecipeValidation } from "../types";
import type { Workbench } from "../state/useWorkbench";
import { Badge, Button, PageHeader, Panel, Segmented, cn } from "../components/ui";

type StudioTab = "oracle" | "a11y" | "recipes";

export function OracleView({ wb }: { wb: Workbench }) {
  const [tab, setTab] = useState<StudioTab>("oracle");

  // Deterministic Oracle state
  const [maxLatencyMs, setMaxLatencyMs] = useState(2000);
  const [oracleReport, setOracleReport] = useState<OracleReport | null>(null);

  // Accessibility Audit state
  const [a11yReport, setA11yReport] = useState<A11yAuditReport | null>(null);

  // Recipe Studio state
  const [templates, setTemplates] = useState<Recipe[]>(BUILTIN_RECIPES);
  const [selectedTemplate, setSelectedTemplate] = useState<string>(BUILTIN_RECIPES[0].name);
  const [recipeText, setRecipeText] = useState<string>(JSON.stringify(BUILTIN_RECIPES[0], null, 2));
  const [validation, setValidation] = useState<RecipeValidation | null>(null);
  const [parseError, setParseError] = useState<string | null>(null);
  const [runningRecipe, setRunningRecipe] = useState(false);
  const [runResult, setRunResult] = useState<RecipeRunResult | null>(null);

  useEffect(() => {
    void listRecipeTemplates().then((list) => {
      if (list.length > 0) setTemplates(list);
    }).catch((err) => wb.notify("warn", `Using built-in recipes: ${String(err)}`));
  }, [wb.notify]);

  const runOracle = async () => {
    try {
      const report = await evaluateOracle(
        {
          realistic_poc: wb.realisticMode,
          network_mock_active: !wb.realisticMode,
          proxy_tampering_active: false,
          logs: wb.logs,
          traffic: wb.trafficEvents,
        },
        [
          { kind: "no_crashes" },
          { kind: "no_http_5xx" },
          { kind: "max_latency_ms", max_ms: maxLatencyMs, url_contains: null },
          { kind: "realistic_poc_integrity" },
        ],
      );
      setOracleReport(report);
      wb.notify(
        report.passed ? "success" : "warn",
        `Oracle verdict: ${report.status.toUpperCase()} (${report.passed_count}/${report.results.length} passed)`,
      );
    } catch (err) {
      setOracleReport(null);
      wb.notify("danger", `Oracle evaluation failed: ${String(err)}`);
    }
  };

  const runA11y = async () => {
    try {
      const report = await auditAccessibility(SAMPLE_UI_NODES);
      setA11yReport(report);
      wb.notify(
        report.passed ? "success" : "warn",
        `Accessibility audit: ${report.error_count} error(s), ${report.warning_count} warning(s) across ${report.total_nodes} nodes`,
      );
    } catch (err) {
      setA11yReport(null);
      wb.notify("danger", `Accessibility audit failed: ${String(err)}`);
    }
  };

  const runValidateRecipe = async () => {
    setParseError(null);
    try {
      const res = await validateRecipeJson(recipeText);
      setValidation(res);
      wb.notify(
        res.valid ? "success" : "danger",
        res.valid
          ? `Recipe valid (${res.step_count} steps, ${res.assertion_count} assertions)`
          : `Recipe invalid (${res.errors.length} error(s))`,
      );
    } catch (err) {
      setValidation(null);
      setParseError(String(err));
      wb.notify("danger", "Invalid recipe JSON syntax.");
    }
  };

  const handleRunRecipe = async () => {
    setParseError(null);
    setRunningRecipe(true);
    try {
      const result = await runRecipe(
        recipeText,
        wb.selectedDevice?.platform ?? wb.platform,
        wb.selectedDevice?.id ?? null,
        {
          realistic_poc: wb.realisticMode,
          network_mock_active: !wb.realisticMode,
          proxy_tampering_active: false,
          logs: wb.logs,
          traffic: wb.trafficEvents,
        },
      );
      setRunResult(result);
      wb.notify(
        result.passed ? "success" : "warn",
        `Recipe "${result.recipe_name}" finished: ${result.passed ? "PASS" : "FAIL"}`,
      );
    } catch (err) {
      setParseError(String(err));
      wb.notify("danger", `Recipe execution failed: ${String(err)}`);
    } finally {
      setRunningRecipe(false);
    }
  };

  const pickTemplate = (name: string) => {
    setSelectedTemplate(name);
    const tpl = templates.find((t) => t.name === name);
    if (tpl) {
      setRecipeText(JSON.stringify(tpl, null, 2));
      setValidation(null);
      setRunResult(null);
      setParseError(null);
    }
  };

  return (
    <div className="mx-auto max-w-[1280px] p-5">
      <PageHeader
        title="Oracle & Recipe Studio"
        description="Deterministic QA assertions, WCAG/HIG accessibility audits, and portable cross-platform test recipes. Pass/Fail is always objective — never guesswork."
        actions={
          <Segmented<StudioTab>
            value={tab}
            onChange={setTab}
            options={[
              { value: "oracle", label: "Oracle Checks" },
              { value: "a11y", label: "Accessibility Audit" },
              { value: "recipes", label: "Recipe Studio" },
            ]}
          />
        }
      />

      {tab === "oracle" && (
        <div className="space-y-4">
          <Panel
            title="Deterministic Session Oracle"
            subtitle="Evaluates captured logs, network waterfall, and Realistic PoC integrity"
            icon={FlaskConical}
            actions={
              <div className="flex min-w-0 flex-wrap items-center gap-2">
                <label className="flex items-center gap-1.5 text-[11.5px] text-muted">
                  Max latency
                  <input
                    type="number"
                    className="input mono h-7 w-20 text-right text-[11.5px]"
                    value={maxLatencyMs}
                    onChange={(e) => setMaxLatencyMs(Number(e.target.value) || 2000)}
                  />
                  ms
                </label>
                <Button variant="primary" size="sm" icon={Play} onClick={() => void runOracle()}>
                  Evaluate session
                </Button>
              </div>
            }
          >
            <div className="mb-3 grid grid-cols-3 gap-2">
              <SummaryCell label="Captured logs" value={`${wb.logs.length} lines (${wb.stats.crashes} crash)`} />
              <SummaryCell label="Captured requests" value={`${wb.trafficEvents.length} events`} />
              <SummaryCell
                label="Session integrity"
                value={wb.realisticMode ? "Realistic PoC (Mock OFF)" : `Chaos (${wb.activePreset})`}
                tone={wb.realisticMode ? "text-success" : "text-warn"}
              />
            </div>

            {!oracleReport ? (
              <p className="rounded-md border border-dashed border-line px-4 py-6 text-center text-[12px] text-muted">
                Click <span className="font-medium text-fg">Evaluate session</span> to run deterministic assertions against the active session.
              </p>
            ) : (
              <div className="space-y-2">
                <div className="flex items-center justify-between rounded-md border border-line bg-surface-2 px-3 py-2">
                  <span className="flex items-center gap-2 text-[12.5px] font-semibold text-fg">
                    {oracleReport.passed ? (
                      <CheckCircle2 className="h-4 w-4 text-success" />
                    ) : oracleReport.status === "inconclusive" ? (
                      <TriangleAlert className="h-4 w-4 text-warn" />
                    ) : (
                      <XCircle className="h-4 w-4 text-danger" />
                    )}
                    Verdict: {oracleReport.status === "pass" ? "ALL CHECKS PASSED" : oracleReport.status === "inconclusive" ? "INSUFFICIENT EVIDENCE" : "ASSERTION FAILURE"}
                  </span>
                  <Badge tone={oracleReport.passed ? "success" : oracleReport.status === "inconclusive" ? "warn" : "danger"}>
                    {oracleReport.passed_count} passed · {oracleReport.failed_count} failed · {oracleReport.inconclusive_count} inconclusive
                  </Badge>
                </div>
                <div className="divide-y divide-line rounded-md border border-line">
                  {oracleReport.results.map((r, i) => (
                    <div key={i} className="flex items-start gap-3 px-3.5 py-2.5">
                      {r.passed ? (
                        <CheckCircle2 className="mt-0.5 h-4 w-4 shrink-0 text-success" />
                      ) : r.status === "inconclusive" ? (
                        <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warn" />
                      ) : (
                        <XCircle className="mt-0.5 h-4 w-4 shrink-0 text-danger" />
                      )}
                      <div className="min-w-0 flex-1">
                        <p className="text-[12.5px] font-medium text-fg">{r.label}</p>
                        <p className="mono mt-0.5 text-[11px] text-muted">{r.detail}</p>
                      </div>
                      <Badge tone={r.passed ? "success" : r.status === "inconclusive" ? "warn" : "danger"}>{r.status.toUpperCase()}</Badge>
                    </div>
                  ))}
                </div>
              </div>
            )}
          </Panel>
        </div>
      )}

      {tab === "a11y" && (
        <Panel
          title="Deterministic Accessibility Audit"
          subtitle="Sample LoginScreen nodes · not a live device scan. Checks missing labels, small touch targets and duplicate IDs."
          icon={Accessibility}
          actions={
            <Button variant="primary" size="sm" icon={Play} onClick={() => void runA11y()}>
              Audit sample ({SAMPLE_UI_NODES.length} nodes)
            </Button>
          }
        >
          {!a11yReport ? (
            <p className="rounded-md border border-dashed border-line px-4 py-6 text-center text-[12px] text-muted">
              Click <span className="font-medium text-fg">Audit sample</span> to inspect the bundled example nodes for accessibility regressions.
            </p>
          ) : (
            <div className="space-y-3">
              <div className="flex items-center gap-2">
                <Badge tone={a11yReport.passed ? "success" : "danger"}>
                  {a11yReport.passed ? "PASS" : "FAIL"}
                </Badge>
                <Badge tone="danger">{a11yReport.error_count} error(s)</Badge>
                <Badge tone="warn">{a11yReport.warning_count} warning(s)</Badge>
                <span className="mono ml-auto text-[11px] text-muted">{a11yReport.total_nodes} UI nodes scanned</span>
              </div>
              <div className="divide-y divide-line rounded-md border border-line">
                {a11yReport.issues.map((issue, idx) => (
                  <div key={idx} className="flex items-start gap-3 px-3.5 py-3">
                    {issue.severity === "error" ? (
                      <XCircle className="mt-0.5 h-4 w-4 shrink-0 text-danger" />
                    ) : (
                      <TriangleAlert className="mt-0.5 h-4 w-4 shrink-0 text-warn" />
                    )}
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-2">
                        <span className="mono text-[11px] font-semibold text-fg">{issue.code}</span>
                        <span className="mono text-[10.5px] text-muted">
                          {issue.screen} · #{issue.node_id}
                        </span>
                      </div>
                      <p className="mt-0.5 text-[12px] text-fg-2">{issue.message}</p>
                      <p className="mt-1 text-[11.5px] text-accent">→ {issue.remediation}</p>
                    </div>
                    <Badge tone={issue.severity === "error" ? "danger" : "warn"}>{issue.severity}</Badge>
                  </div>
                ))}
              </div>
            </div>
          )}
        </Panel>
      )}

      {tab === "recipes" && (
        <div className="grid grid-cols-1 gap-5 xl:grid-cols-[280px_minmax(0,1fr)]">
          <Panel title="Starter templates" icon={ScrollText} bodyClassName="space-y-2 p-2.5">
            {templates.map((tpl) => (
              <button
                key={tpl.name}
                type="button"
                onClick={() => pickTemplate(tpl.name)}
                aria-pressed={selectedTemplate === tpl.name}
                className={cn(
                  "w-full rounded-md border p-3 text-left transition-colors",
                  selectedTemplate === tpl.name
                    ? "border-accent/60 bg-accent/[0.08]"
                    : "border-line bg-surface-2/60 hover:border-line-strong",
                )}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="mono text-[12px] font-semibold text-fg">{tpl.name}</span>
                  <Badge tone={tpl.realistic_poc ? "success" : "warn"}>
                    {tpl.realistic_poc ? "Realistic" : "Chaos"}
                  </Badge>
                </div>
                <p className="mt-1 text-[11px] leading-relaxed text-muted">{tpl.description}</p>
              </button>
            ))}
          </Panel>

          <Panel
            title="Recipe JSON"
            subtitle="Portable across Android & iOS (run via CLI or CI)"
            icon={ShieldCheck}
            actions={
              <div className="flex items-center gap-2">
                <Button size="sm" icon={ShieldCheck} onClick={() => void runValidateRecipe()}>
                  Validate
                </Button>
                <Button variant="primary" size="sm" icon={Play} onClick={() => void handleRunRecipe()} disabled={runningRecipe}>
                  {runningRecipe ? "Running…" : "Run recipe"}
                </Button>
              </div>
            }
          >
            <textarea
              className="textarea mono h-[320px] resize-y text-[11.5px] leading-relaxed"
              value={recipeText}
              onChange={(e) => setRecipeText(e.target.value)}
            />
            {parseError && (
              <div className="mt-3 rounded-md border border-danger/30 bg-danger/10 px-3 py-2 text-[11.5px] text-danger">
                {parseError}
              </div>
            )}
            {validation && (
              <div className="mt-3 space-y-2 rounded-md border border-line bg-surface-2 p-3">
                <div className="flex items-center gap-2">
                  <Badge tone={validation.valid ? "success" : "danger"}>
                    {validation.valid ? "VALID" : "INVALID"}
                  </Badge>
                  <span className="mono text-[11px] text-muted">
                    {validation.step_count} step(s) · {validation.assertion_count} assertion(s)
                  </span>
                </div>
                {validation.errors.map((e, i) => (
                  <p key={i} className="text-[11.5px] text-danger">
                    • {e}
                  </p>
                ))}
                {validation.warnings.map((w, i) => (
                  <p key={i} className="text-[11.5px] text-warn">
                    • {w}
                  </p>
                ))}
              </div>
            )}
            {runResult && (
              <div className="mt-3 space-y-2 rounded-md border border-line bg-surface-2 p-3">
                <div className="flex items-center justify-between">
                  <span className="text-[12px] font-semibold text-fg">
                    Execution · {runResult.recipe_name}
                  </span>
                  <Badge tone={runResult.passed ? "success" : "danger"}>
                    {runResult.passed ? "PASS" : "FAIL"} · Oracle {runResult.oracle.passed_count}/{runResult.oracle.results.length}
                  </Badge>
                </div>
                <div className="divide-y divide-line rounded border border-line bg-bg">
                  {runResult.steps.map((s, idx) => (
                    <div key={idx} className="flex items-center gap-2 px-2.5 py-1.5 text-[11.5px]">
                      {s.ok ? (
                        <CheckCircle2 className="h-3.5 w-3.5 shrink-0 text-success" />
                      ) : (
                        <XCircle className="h-3.5 w-3.5 shrink-0 text-danger" />
                      )}
                      <span className="mono font-medium text-fg">{s.label}</span>
                      <span className="mono ml-auto truncate text-muted">{s.detail}</span>
                    </div>
                  ))}
                </div>
              </div>
            )}
          </Panel>
        </div>
      )}
    </div>
  );
}

function SummaryCell({ label, value, tone }: { label: string; value: string; tone?: string }) {
  return (
    <div className="rounded-md border border-line bg-surface-2 px-3 py-2">
      <p className="label text-[10px]">{label}</p>
      <p className={cn("mono mt-0.5 text-[12px] font-semibold text-fg", tone)}>{value}</p>
    </div>
  );
}
