<p align="center">
  <a href="assets/demo/mobitether-workbench-preview.mp4">
    <img src="assets/demo/mobitether-workbench-preview.png" alt="MobiTether Workbench browser preview with simulated device fixtures" width="100%" />
  </a>
</p>

<h1 align="center">MobiTether</h1>

<p align="center">
  <strong>Local-first, cross-platform Mobile App Testing &amp; Debugging Workbench (BYOI — Bring Your Own Infrastructure).</strong><br/>
  <em>Test Smarter. Debug Deeper. Ship Faster.</em>
</p>

<p align="center">
  <a href="https://github.com/ThanhNguyxnOrg/MobiTether/actions/workflows/ci.yml"><img src="https://github.com/ThanhNguyxnOrg/MobiTether/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <img src="https://img.shields.io/badge/Rust-Workspace%20(9%20crates)-f97316?logo=rust" alt="Rust" />
  <img src="https://img.shields.io/badge/Tauri%202-React%2019%20%2B%20TS-38bdf8?logo=tauri" alt="Tauri 2" />
  <img src="https://img.shields.io/badge/MCP%20Server-12%20Tools-c084fc" alt="MCP Server" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-34d399" alt="License: MIT" /></a>
</p>

---

## Workspace Walkthrough

<p align="center">
  <a href="assets/demo/mobitether-workbench-preview.mp4">
    <img src="assets/demo/mobitether-workbench-preview.gif" alt="MobiTether browser-preview walkthrough of the redesigned Workbench, PoC, Network, Oracle, Environment, and Remote Mac views" width="100%" />
  </a>
</p>

<p align="center">
  <a href="assets/demo/mobitether-workbench-preview.mp4">Watch the compressed 32-second video</a> · <a href="assets/demo/mobitether-workbench-preview.png">View the static Workbench screenshot</a>
</p>

The walkthrough visits all six workspaces and the command palette in **browser preview with built-in simulated fixtures**. It shows the current UI, not a live-device session; native Android/iOS control, Remote Mac pairing, and native ZIP export are not demonstrated.

---

MobiTether is a lightweight desktop workbench (**Tauri 2 + React 19 + TypeScript + Rust**) backed by a unified **CLI**, **Local REST API**, and **12-tool MCP Server** for AI coding agents. It unifies Android &amp; iOS debugging, **Repro &amp; PoC Studio**, **Network &amp; Chaos Lab**, **Oracle &amp; Recipe Studio**, and a **BYOI Remote Mac Agent** so Windows/Linux developers can tether to their own Mac over LAN, Tailscale, WireGuard, or SSH — with zero hosted device farms and zero cloud accounts.

---

## Core Capabilities

1. **Honest Environment Doctor &amp; Capability Matrix** — Separates toolchain/environment failures from real app bugs and honestly reports what each OS/device supports (`Supported`, `Partial`, `RemoteMacRequired`, `RequiresDebugBuild`, `Unsupported`).
2. **Dual-Platform Workbench + Flight Recorder** — Live Android screen mirroring &amp; uncut MP4 recording (`scrcpy --show-touches`), No-Mac physical iPhone USB control (`go-ios`, MIT), native macOS `simctl`, deep links, Logcat crash/ANR tagging, and a synchronized session timeline.
3. **Repro &amp; PoC Studio** — 1-click `.zip` Reproduction / Security PoC bundles (`poc-report.md`, `manifest.json`, `timeline.jsonl`, `logs.jsonl`, `crash.txt`, attached MP4/PNGs) with **Auto-Redaction** (Bearer/JWT/cookies/secrets), **Realistic PoC Mode** (`Network Mock OFF`, `Proxy Tampering OFF`), and an 8-point **Triage Readiness** checklist.
4. **BYOI Remote Mac Tether (`mobitether-agent`)** — Guided 3-step wizard for LAN, Tailscale, WireGuard, SSH tunnel, or user-rented Cloud Mac with one-time Bearer pairing tokens.
5. **Network &amp; Chaos Lab (`mitmproxy` sidecar)** — HTTP/HTTPS waterfall inspection, **Honest TLS Pinning / MTProto reporting** (`tls_failed_client` — never faked), 1-click Chaos presets (`Clean Realistic`, `Slow 3G`, `Flaky Backend 500`, `Offline Drop`), and redacted HAR 1.2 export.
6. **QA Intelligence: Oracle Studio &amp; Recipe Studio** — Deterministic pass/fail assertions (`no_crashes`, `no_http_5xx`, `max_latency_ms`, `realistic_poc_integrity`), WCAG 2.2 / Apple HIG / Material 3 accessibility auditing, and portable cross-platform JSON test recipes.

---

## Documentation

- [01. Competitive Analysis &amp; Technical Research Dossier](docs/01-competitive-analysis.md)
- [02. System Architecture &amp; Honest Capability Matrix](docs/02-architecture-and-capability-matrix.md)
- [03. Implementation Plan &amp; MVP Roadmap](docs/03-roadmap-and-mvp-plan.md)
- [04. Evidence-Based Literature Review &amp; Product Decisions](docs/04-literature-review-and-product-decisions.md)
- [05. MCP Server, Local REST API &amp; CI Integration Guide](docs/05-mcp-and-cli-integration.md)

---

## Workspace Layout

```text
MobiTether/
├── assets/branding/               # Official MobiTether standalone SVG mark & usage guide
├── docs/                          # Research, Architecture, Literature Review, Roadmap, MCP/CLI Guide
├── crates/
│   ├── mobitether-domain/         # Shared domain types, CapabilityMatrix, TimelineEvent, ReproBundle
│   ├── mobitether-core/           # Core Orchestrator, Environment Doctor, Capability Evaluator
│   ├── mobitether-adapter-android/# ADB device discovery, APK lifecycle, deep links, Logcat crash parser, scrcpy
│   ├── mobitether-adapter-ios/    # Dual-engine iOS: native macOS simctl + No-Mac Windows/Linux USB (go-ios)
│   ├── mobitether-agent/          # BYOI Remote Mac Worker daemon + authenticated client (LAN/Tailscale/SSH)
│   ├── mobitether-repro/          # Repro & PoC Studio: .zip bundles, poc-report.md, Auto-Redact engine
│   ├── mobitether-network/        # Network & Chaos Lab: mitmproxy sidecar, 1-click chaos presets, HAR 1.2
│   ├── mobitether-oracle/         # QA Intelligence: deterministic assertions, WCAG/HIG a11y audit, Recipes
│   └── mobitether-cli/            # Unified CLI + Local REST API (`serve`) + 12-tool MCP Server (`mcp`)
├── sidecars/
│   └── mitmproxy-addon/           # Python mitmproxy addon with Honest TLS Pinning & dynamic Chaos rules
└── apps/
    └── desktop/                   # Tauri 2 + React 19 + TypeScript + Tailwind v4 IDE Workbench
```

---

## Quick Start

### 1. Run Tests, CLI, Local REST API &amp; MCP Server

```bash
# Run full Rust workspace test suite (9 crates)
cargo test --workspace

# Pre-flight Environment Doctor
cargo run -p mobitether-cli -- doctor

# Discover Android, No-Mac USB iPhones (go-ios), and macOS iOS Simulators
cargo run -p mobitether-cli -- devices

# Launch interactive Android control + uncut PoC MP4 recording with touch indicators
cargo run -p mobitether-cli -- mirror --device-id emulator-5554 --show-touches --record ./poc.mp4

# Apply a Network Chaos preset & start mitmproxy sidecar
cargo run -p mobitether-cli -- network preset --preset flaky-backend500
cargo run -p mobitether-cli -- network start --port 8888

# Export a 1-click Realistic PoC Bundle (.zip + poc-report.md + auto-redacted logs)
cargo run -p mobitether-cli -- repro create --title "Auth Flow PoC" --device-name "iPhone 16 Pro" --platform ios --kind physical --step "Launch clean client" --step "Trigger auth flow" --out ./poc-bundle.zip

# Validate a cross-platform Recipe & run deterministic Oracle checks
cargo run -p mobitether-cli -- recipe templates
cargo run -p mobitether-cli -- oracle check --max-latency-ms 2000

# Start 12-tool MCP stdio server (Claude Code / Cursor / Codex / Antigravity)
cargo run -p mobitether-cli -- mcp

# Start Local REST API server (127.0.0.1:9460)
cargo run -p mobitether-cli -- serve --bind 127.0.0.1:9460
```

### 2. Run BYOI Remote Mac Agent (on your own Mac)

```bash
cargo run -p mobitether-agent -- --bind 127.0.0.1:9470
```

### 3. Run Desktop Workbench (Vite / Tauri 2)

```bash
cd apps/desktop
pnpm install
pnpm dev        # Browser preview (with built-in mock fixtures)
pnpm tauri dev  # Full native Tauri 2 desktop app
```
