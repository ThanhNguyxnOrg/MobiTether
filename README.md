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
│   └── mobitether-cli/            # Headless CLI (`mobitether doctor`, `mobitether capabilities`)
└── apps/
    └── desktop/                   # Tauri 2 + React + TypeScript Desktop Workbench
```

## Quick Start (Phase 0)

### 1. Run Rust tests & CLI
```bash
cargo test --workspace
cargo run -p mobitether-cli -- doctor
cargo run -p mobitether-cli -- capabilities --platform ios --kind simulator --remote-mac
```

### 2. Run Desktop Frontend (Vite dev / build)
```bash
cd apps/desktop
pnpm install
pnpm dev        # Frontend preview
pnpm tauri dev  # Full Tauri 2 desktop app (requires system WebView2 / WebKitGTK / WKWebView)
```
