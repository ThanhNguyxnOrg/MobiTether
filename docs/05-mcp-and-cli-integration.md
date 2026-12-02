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

# Run deterministic Oracle checks over captured network traffic
mobitether oracle check --events .mobitether/network/events.jsonl --max-latency-ms 1500 --json
```
