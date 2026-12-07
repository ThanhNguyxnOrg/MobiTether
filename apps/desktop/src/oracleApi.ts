import { invoke } from "@tauri-apps/api/core";
import type {
  A11yAuditReport,
  A11yIssue,
  AssertionOutcome,
  OracleVerdict,
  OracleAssertion,
  OracleReport,
  OracleSessionInput,
  Recipe,
  RecipeValidation,
  UiNode,
} from "./types";

function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export const SAMPLE_UI_NODES: UiNode[] = [
  { id: "btn_close_auth", role: "Button", label: null, text: null, clickable: true, x: 16, y: 48, width: 28, height: 28, screen: "LoginScreen" },
  { id: "input_phone", role: "TextField", label: "Phone number", text: "+1 555 0100", clickable: true, x: 24, y: 180, width: 342, height: 48, screen: "LoginScreen" },
  { id: "btn_continue", role: "Button", label: "Continue", text: "Continue", clickable: true, x: 24, y: 248, width: 342, height: 50, screen: "LoginScreen" },
  { id: "btn_help_icon", role: "IconButton", label: "Help", text: null, clickable: true, x: 336, y: 48, width: 32, height: 32, screen: "LoginScreen" },
  { id: "btn_continue", role: "Button", label: "Continue with QR", text: "QR Login", clickable: true, x: 24, y: 312, width: 342, height: 48, screen: "LoginScreen" },
];

export const BUILTIN_RECIPES: Recipe[] = [
  {
    name: "auth-poc-realistic",
    description: "Clean realistic PoC workflow: verifies auth deep link flow without mocks or proxy tampering and exports a redacted .zip bundle.",
    target_platform: "any",
    realistic_poc: true,
    steps: [
      { action: "apply_chaos_preset", preset: "clean_realistic" },
      { action: "open_deeplink", url: "tg://resolve?domain=telegram" },
      { action: "wait_ms", ms: 1500 },
      { action: "capture_logs", limit: 200 },
      { action: "capture_traffic", limit: 100 },
      { action: "export_poc_bundle", title: "Auth Flow Client Behavior PoC", out_zip: "./mobitether-auth-poc.zip" },
    ],
    assertions: [{ kind: "realistic_poc_integrity" }, { kind: "no_crashes" }, { kind: "no_http_5xx" }],
  },
  {
    name: "offline-resilience-chaos",
    description: "Injects Slow 3G and Offline Drop chaos presets to verify graceful retry UI and zero fatal crashes under bad network.",
    target_platform: "any",
    realistic_poc: false,
    steps: [
      { action: "apply_chaos_preset", preset: "slow_3g" },
      { action: "wait_ms", ms: 2000 },
      { action: "apply_chaos_preset", preset: "offline_drop" },
      { action: "wait_ms", ms: 2000 },
      { action: "apply_chaos_preset", preset: "clean_realistic" },
      { action: "capture_logs", limit: 200 },
      { action: "capture_traffic", limit: 100 },
    ],
    assertions: [{ kind: "no_crashes" }, { kind: "log_not_contains", pattern: "ANR in" }],
  },
  {
    name: "cold-start-smoke",
    description: "Fast CI smoke test: opens entry deep link, captures logs/traffic, and enforces latency budget (< 1500ms) with zero 5xx or crashes.",
    target_platform: "any",
    realistic_poc: true,
    steps: [
      { action: "open_deeplink", url: "myapp://home" },
      { action: "wait_ms", ms: 1000 },
      { action: "capture_logs", limit: 120 },
      { action: "capture_traffic", limit: 80 },
    ],
    assertions: [
      { kind: "no_crashes" },
      { kind: "no_http_5xx" },
      { kind: "max_latency_ms", max_ms: 1500, url_contains: null },
    ],
  },
];

export async function evaluateOracle(
  input: OracleSessionInput,
  assertions: OracleAssertion[],
): Promise<OracleReport> {
  if (isTauriRuntime()) {
    return invoke<OracleReport>("evaluate_oracle", { input, assertions });
  }
  const http = input.traffic.filter((t) => t.status >= 100 && t.status < 600);
  const observedChaos = input.traffic.some((t) => t.mocked || t.chaos_applied != null || t.kind === "chaos_dropped");
  const results: AssertionOutcome[] = assertions.map((a) => {
    const result = (label: string, status: OracleVerdict, detail: string): AssertionOutcome =>
      ({ assertion: a, label, status, passed: status === "pass", detail });
    const verdict = (ok: boolean): OracleVerdict => ok ? "pass" : "fail";
    const contains = (haystack: string, needle: string) => haystack.toLowerCase().includes(needle.toLowerCase());
    switch (a.kind) {
      case "no_crashes": {
        const label = "No Fatal Crashes / ANRs";
        if (!input.logs.length) return result(label, "inconclusive", "No captured logs.");
        const crashes = input.logs.filter((l) => l.is_crash);
        return result(label, verdict(!crashes.length), `${crashes.length} crash(es) across ${input.logs.length} log lines.`);
      }
      case "no_http_5xx": {
        const label = "No HTTP 5xx Server Errors";
        if (!http.length) return result(label, "inconclusive", "No completed HTTP responses.");
        const bad = http.filter((t) => t.status >= 500);
        return result(label, verdict(!bad.length), `${bad.length} HTTP 5xx responses across ${http.length} completed responses.`);
      }
      case "max_latency_ms": {
        const label = `Latency ≤ ${a.max_ms} ms`;
        const matching = http.filter((t) => a.url_contains == null || contains(t.url, a.url_contains));
        if (!matching.length) return result(label, "inconclusive", "No matching completed HTTP responses.");
        const peak = matching.reduce((max, t) => Math.max(max, t.duration_ms), 0);
        return result(label, verdict(peak <= a.max_ms), `Peak ${peak} ms across ${matching.length} responses.`);
      }
      case "log_contains":
      case "log_not_contains": {
        const label = a.kind === "log_contains" ? "Log contains" : "Log excludes";
        if (!input.logs.length) return result(label, "inconclusive", "No captured logs.");
        const found = input.logs.some((l) => contains(l.tag, a.pattern) || contains(l.message, a.pattern));
        return result(label, verdict(a.kind === "log_contains" ? found : !found), found ? "Matching log observed." : "No matching log observed.");
      }
      case "traffic_url_seen": {
        const label = "Traffic observed";
        if (!http.length) return result(label, "inconclusive", "No completed HTTP responses.");
        const found = http.some((t) => contains(t.url, a.url_contains) && (a.expected_status == null || a.expected_status === t.status));
        return result(label, verdict(found), found ? "Matching HTTP response observed." : "No matching HTTP response observed.");
      }
      case "realistic_poc_integrity": {
        const label = "Realistic PoC Integrity (No Mock / No Tampering)";
        if (!input.realistic_poc || input.network_mock_active || input.proxy_tampering_active || observedChaos) {
          return result(label, "fail", "Declared or observed chaos/mock/tampering is not clean Realistic PoC.");
        }
        if (!input.traffic.length) return result(label, "inconclusive", "No captured traffic; clean flags alone are not evidence.");
        return result(label, "pass", "No mock/chaos observed in supplied traffic; not a full-session attestation.");
      }
    }
  });
  const passed_count = results.filter((r) => r.status === "pass").length;
  const failed_count = results.filter((r) => r.status === "fail").length;
  const inconclusive_count = results.length - passed_count - failed_count;
  const status: OracleVerdict = failed_count ? "fail" : inconclusive_count || !results.length ? "inconclusive" : "pass";
  return { passed: status === "pass", status, passed_count, failed_count, inconclusive_count, results };
}

export async function auditAccessibility(nodes: UiNode[]): Promise<A11yAuditReport> {
  if (isTauriRuntime()) {
    return invoke<A11yAuditReport>("audit_accessibility", { nodes });
  }
  const issues: A11yIssue[] = [];
  const seen = new Map<string, number>();
  for (const n of nodes) {
    const key = `${n.screen}::${n.id}`;
    const count = (seen.get(key) ?? 0) + 1;
    seen.set(key, count);
    if (count === 2) {
      issues.push({
        code: "A11Y_DUPLICATE_ID",
        severity: "warning",
        screen: n.screen,
        node_id: n.id,
        message: `Duplicate UI identifier "${n.id}" on screen "${n.screen}".`,
        remediation: "Assign unique contentDescription / accessibilityIdentifier values.",
      });
    }
    if (n.clickable) {
      if (!n.label?.trim() && !n.text?.trim()) {
        issues.push({
          code: "A11Y_MISSING_LABEL",
          severity: "error",
          screen: n.screen,
          node_id: n.id,
          message: `Clickable ${n.role} "${n.id}" has no accessibility label or visible text.`,
          remediation: "Add Android contentDescription or iOS accessibilityLabel.",
        });
      }
      if (n.width < 44 || n.height < 44) {
        issues.push({
          code: "A11Y_SMALL_TOUCH_TARGET",
          severity: "warning",
          screen: n.screen,
          node_id: n.id,
          message: `Clickable ${n.role} "${n.id}" touch target is ${n.width}x${n.height} (minimum: 44x44).`,
          remediation: "Expand hit slop / padding to at least 44x44 pt (iOS HIG) or 48x48 dp (Material 3).",
        });
      }
    }
  }
  const error_count = issues.filter((i) => i.severity === "error").length;
  return {
    passed: error_count === 0,
    total_nodes: nodes.length,
    error_count,
    warning_count: issues.length - error_count,
    issues,
  };
}

export async function listRecipeTemplates(): Promise<Recipe[]> {
  if (isTauriRuntime()) {
    return invoke<Recipe[]>("list_recipe_templates");
  }
  return BUILTIN_RECIPES;
}

export async function validateRecipeJson(recipeJson: string): Promise<RecipeValidation> {
  if (isTauriRuntime()) {
    return invoke<RecipeValidation>("validate_recipe", { recipeJson });
  }
  const parsed = JSON.parse(recipeJson) as Recipe;
  const errors: string[] = [];
  const warnings: string[] = [];
  if (!parsed.name?.trim()) errors.push("Recipe `name` cannot be empty.");
  if (!Array.isArray(parsed.steps) || parsed.steps.length === 0) errors.push("Recipe must contain at least one step.");
  if (!parsed.assertions?.length) warnings.push("Recipe has no deterministic assertions.");
  (parsed.steps ?? []).forEach((s, i) => {
    if (s.action === "open_deeplink" && typeof s.url === "string" && !s.url.includes("://")) {
      errors.push(`Step ${i + 1}: deep link "${s.url}" is missing a URL scheme.`);
    }
    if (s.action === "apply_chaos_preset" && parsed.realistic_poc && s.preset !== "clean_realistic") {
      errors.push(`Step ${i + 1}: recipe is marked realistic_poc: true but applies chaos preset "${String(s.preset)}".`);
    }
  });
  return {
    valid: errors.length === 0,
    step_count: parsed.steps?.length ?? 0,
    assertion_count: parsed.assertions?.length ?? 0,
    errors,
    warnings,
  };
}

export interface RecipeRunResult {
  recipe_name: string;
  passed: boolean;
  steps: Array<{ ok: boolean; label: string; detail: string }>;
  oracle: OracleReport;
}

export async function runRecipe(
  recipeJson: string,
  platform: import("./types").Platform,
  deviceId: string | null,
  sessionInput?: OracleSessionInput,
): Promise<RecipeRunResult> {
  if (isTauriRuntime()) {
    return invoke<RecipeRunResult>("run_recipe", { recipeJson, platform, deviceId });
  }
  const validation = await validateRecipeJson(recipeJson);
  if (!validation.valid) {
    throw new Error(`Recipe invalid: ${validation.errors.join("; ")}`);
  }
  const parsed = JSON.parse(recipeJson) as Recipe;
  const steps = parsed.steps.map((s, i) => ({
    ok: true,
    label: `Step ${i + 1}: ${String(s.action ?? "step")}`,
    detail: `[preview] Executed on ${deviceId ?? platform}`,
  }));
  const oracle = await evaluateOracle(
    sessionInput ?? {
      realistic_poc: parsed.realistic_poc,
      network_mock_active: !parsed.realistic_poc,
      proxy_tampering_active: false,
      logs: [],
      traffic: [],
    },
    parsed.assertions,
  );
  return {
    recipe_name: parsed.name,
    passed: oracle.passed,
    steps,
    oracle,
  };
}
