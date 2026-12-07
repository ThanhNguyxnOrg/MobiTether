# 05. MCP Server, Local REST API & CI Integration Guide

MobiTether exposes its full local-first, BYOI capabilities through **4 interfaces** backed by the exact same Rust core:

1. **Desktop Workbench** (`apps/desktop` — Tauri 2 + React)
2. **CLI** (`mobitether` — JSON-friendly for scripts & CI)
3. **MCP Server** (`mobitether mcp` — JSON-RPC 2.0 over stdio, **12 tools**)
4. **Local REST API** (`mobitether serve --bind 127.0.0.1:9460`)

---

## 1. Model Context Protocol (MCP) Setup

### Claude Code / Cursor / Windsurf / Antigravity (`mcpServers`)

```json
{
  "mcpServers": {
    "mobitether": {
      "command": "mobitether",
      "args": ["mcp"]
    }
  }
}
```

Or directly from a local Rust checkout:

```json
{
  "mcpServers": {
    "mobitether": {
      "command": "cargo",
      "args": ["run", "--quiet", "--manifest-path", "/path/to/MobiTether/Cargo.toml", "-p", "mobitether-cli", "--", "mcp"]
    }
  }
}
```

### Available MCP Tools (12)

| Tool | Purpose |
| :--- | :--- |
| `doctor` | Check Android, No-Mac iOS USB (`go-ios`), macOS Xcode, Network Lab, and Tailscale readiness |
| `list_devices` | Enumerate Android emulators/USB, iOS Simulators, physical USB iPhones, and optional BYOI Remote Mac targets |
| `evaluate_capabilities` | Return the Honest Capability Matrix for any `(platform, device_kind, remote_mac)` |
| `open_deeplink` | Dispatch a URL scheme / Universal Link to Android or iOS |
| `read_android_logs` | Read recent Logcat lines with automatic crash / ANR detection |
| `take_screenshot` | Capture lossless PNG screenshots (Android, iOS Simulator, or No-Mac USB iPhone) |
| `export_poc_bundle` | Build a portable `.zip` Reproduction / PoC bundle with `poc-report.md`, `manifest.json`, and Auto-Redacted logs |
| `apply_chaos_preset` | Switch Network Lab between `clean_realistic`, `slow_3g`, `flaky_backend_500`, and `offline_drop` |
| `read_network_events` | Read captured HTTP/HTTPS waterfall + Honest TLS Pinning (`tls_failed_client`) events |
| `run_oracle_checks` | Run deterministic QA assertions (`no_crashes`, `no_http_5xx`, `max_latency_ms`, `realistic_poc_integrity`) |
| `audit_accessibility` | Run deterministic WCAG 2.2 / Apple HIG / Material 3 checks on a UI node tree |
| `validate_recipe` | Validate a cross-platform mobile test recipe JSON (including Realistic PoC vs. Chaos conflict detection) |

---

## 2. Local REST API (`mobitether serve`)

Start the local HTTP JSON API on `127.0.0.1:9460`:

```bash
mobitether serve --bind 127.0.0.1:9460
```

Endpoints:
- `GET /health`
- `GET /api/v1/doctor`
- `GET /api/v1/devices`
- `POST /api/v1/capabilities`
- `POST /api/v1/oracle/evaluate`
- `POST /api/v1/oracle/audit-a11y`
- `GET /api/v1/recipes/templates`
- `POST /api/v1/recipes/validate`

---

## 3. CI Recipe Validation & Oracle Gate

```bash
# Generate a starter Realistic PoC recipe
mobitether recipe init --template auth-poc-realistic --out ./auth-poc.recipe.json

# Validate recipe structure & guard against Chaos tampering in Realistic PoC recipes
mobitether recipe validate --file ./auth-poc.recipe.json --json

# Capture recent device logs and run deterministic Oracle checks over captured evidence
mobitether logs --device-id emulator-5554 --json > logs.json
mobitether oracle check --events .mobitether/network/events.jsonl --logs logs.json --max-latency-ms 1500 --json
```

### Oracle evidence and exit status

Supply captured logs as a JSON array (`mobitether logs --device-id <id> --json`) via `--logs logs.json` when checking for crashes, and captured traffic via `--events`. MCP accepts a `logs` array in `run_oracle_checks`.

Oracle reports expose `status` (`pass`, `fail`, `inconclusive`) and an `inconclusive_count`; the existing `passed` flag is true only if all assertions pass. A missing observation (including unmatched latency filters) is inconclusive, not a pass. An observed failure takes precedence. CLI `oracle check` exits nonzero on fail, inconclusive, or evidence read/parse errors. Verdict checks reject malformed JSONL rather than dropping records. The CLI/MCP currently evaluate the latest 500 events; results describe supplied evidence, not the entire session. Clean flags and absence of observed chaos do not prove full-session provenance.

### MCP trust metadata

The [MCP annotations guidance](https://blog.modelcontextprotocol.io/posts/2026-03-16-tool-annotations/) treats annotations as descriptive hints, not access controls. All twelve tools declare the four hints conservatively:

| Tool | Rationale |
|---|---|
| doctor | Local toolchain probes; no intended application mutation. |
| list_devices | Discovery; may contact a caller-supplied remote endpoint. |
| evaluate_capabilities | Local capability computation and probes. |
| open_deeplink | Changes device/application state and may trigger external actions. |
| read_android_logs | Reads device data; device is outside the local process. |
| take_screenshot | Captures device data and can overwrite a file. |
| export_poc_bundle | Reads attachments and can overwrite an existing output ZIP. |
| apply_chaos_preset | Replaces rules, changing subsequent proxy behavior. |
| read_network_events | Reads local capture data. |
| run_oracle_checks | Evaluates local/provided evidence without intended writes. |
| audit_accessibility | Computes a report from provided nodes. |
| validate_recipe | Parses/validates supplied JSON without execution. |

No mutation is advertised as idempotent. Annotation changes do not sandbox caller-selected files, authorize remote endpoints, or make device operations safe. Generated evidence redaction does not sanitize arbitrary attached files, screenshots or recordings; review them before sharing. Remaining trust-boundary work is tracked in #15.
