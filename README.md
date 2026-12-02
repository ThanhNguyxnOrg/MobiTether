# MobiTether

**Local-first, cross-platform Mobile App Testing & Debugging Workbench (BYOI — Bring Your Own Infrastructure).**

> *Your devices. Your machines. Your control.*

MobiTether is a lightweight desktop workbench (**Tauri 2 + React/TypeScript + Rust**) that unifies Android & iOS app testing, **Repro Lab** (reproducible bug bundles), **Network & Chaos Lab**, **Oracle Studio**, and a **BYOI Remote Mac Agent** so Windows/Linux developers can tether to their own Mac (LAN / Tailscale / WireGuard / SSH) without hosted device farms or cloud accounts.

---

## Why MobiTether?

Instead of rebuilding emulators, ADB, `scrcpy`, `mitmproxy`, or `agent-device`, MobiTether acts as a **thin local Core Orchestrator** focused on the 4 gaps backed by mobile SE research:

1. **Honest Environment Doctor & Capability Matrix** — Separates environment/toolchain failures from real app bugs and explicitly reports what each device/OS can and cannot do (`Supported`, `Partial`, `RemoteMacRequired`, `RequiresDebugBuild`, `Unsupported`).
2. **Repro Lab (Unified Session Timeline & Reproduction Bundle)** — Synchronizes user actions, device state, logs, crashes, network traffic, and video into a portable bundle for developers, QA, and AI agents.
3. **BYOI Remote Mac Tether (`mobitether-agent`)** — Guided wizard for LAN (Bonjour/mDNS), Tailscale, WireGuard, SSH, or user-rented Cloud Mac — zero centrally hosted infrastructure, zero public port exposure.
4. **Network & Chaos Lab + Oracle Studio** — Couples mobile UX testing with HTTP/HTTPS inspection, mocking, latency/offline fault injection, deterministic assertions, and accessibility audits.

---

## Documentation

- [01. Competitive Analysis & Technical Research Dossier](docs/01-competitive-analysis.md)
- [02. System Architecture & Honest Capability Matrix](docs/02-architecture-and-capability-matrix.md)
- [03. Implementation Plan & MVP Roadmap](docs/03-roadmap-and-mvp-plan.md)
- [04. Evidence-Based Literature Review & Product Decisions](docs/04-literature-review-and-product-decisions.md)

---

## Workspace Layout

```text
MobiTether/
├── docs/                          # Research, Architecture, Literature Review, Roadmap
├── crates/
│   ├── mobitether-domain/         # Shared domain types, CapabilityMatrix, TimelineEvent, ReproBundle
│   ├── mobitether-core/           # Core Orchestrator, Environment Doctor, Capability Evaluator, Event Bus
│   ├── mobitether-adapter-android/# ADB device discovery, APK lifecycle, deep links, Logcat crash parser, scrcpy
│   ├── mobitether-adapter-ios/    # Dual-engine iOS: native macOS simctl + No-Mac Windows/Linux USB (go-ios)
│   ├── mobitether-agent/          # BYOI Remote Mac Worker daemon + authenticated client (LAN/Tailscale/SSH)
│   ├── mobitether-repro/          # Repro Lab: Realistic PoC .zip bundles, poc-report.md, Auto-Redact engine
│   ├── mobitether-network/        # Network & Chaos Lab: mitmproxy sidecar, 1-click chaos presets, HAR 1.2
│   └── mobitether-cli/            # Unified CLI + Model Context Protocol (`mobitether mcp`) stdio server
├── sidecars/
│   └── mitmproxy-addon/           # Python mitmproxy addon with Honest TLS Pinning & dynamic Chaos rules
└── apps/
    └── desktop/                   # Tauri 2 + React + TypeScript Desktop Workbench
```

## Quick Start (Phase 3 — Dual-Platform + Repro Lab + Network & Chaos Lab)

### 1. Run Rust tests, CLI & MCP Server
```bash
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

# Start MCP stdio server (9 tools) for Claude Code / Cursor / Codex / Antigravity
cargo run -p mobitether-cli -- mcp
```

### 2. Run BYOI Remote Mac Agent (on your own Mac)
```bash
# Default binds to localhost:9470 (use with SSH tunnel or pass your Tailscale/LAN IP)
cargo run -p mobitether-agent -- --bind 127.0.0.1:9470
```

### 3. Run Desktop Frontend (Vite dev / Tauri 2)
```bash
cd apps/desktop
pnpm install
pnpm dev        # Frontend preview
pnpm tauri dev  # Full Tauri 2 desktop app
```
