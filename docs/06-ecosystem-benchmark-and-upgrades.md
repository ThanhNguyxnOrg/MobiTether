# 06. Ecosystem Benchmark & High-ROI Architectural Upgrades

> Live GitHub audit (Dec 2026) of 15+ adjacent mobile testing, streaming, MCP, and macOS-on-Windows projects to guide MobiTether's evolution while staying **100% MIT open-source, legal (no Hackintosh/EULA violations), and local-first BYOI**.

---

## 1. Reference Ecosystem Audit

| Category | Project | Stars | What We Learn | Why MobiTether Stays Distinct |
| :--- | :--- | :---: | :--- | :--- |
| **MCP & AI Control** | `mobile-next/mobile-mcp` | 11.1k | Broad MCP ergonomics for Claude/Cursor/Codex | CLI/MCP only — no Desktop Workbench, Network Chaos, or PoC Triage Studio |
| **MCP + Profiling** | `software-mansion/argent` | 3.3k | Record-once deterministic replay, 1-line MCP init, profiling | Mixed license with proprietary closed binaries + default-on telemetry |
| **Headless & 60fps** | `tddworks/baguette` | 2.4k | Headless iOS Simulator control & fast frame streaming | macOS 15+ only — leaves out Windows/Linux developers |
| **macOS on Windows** | `mxhm11cr/WSM` | 1.7k | Seamless remote window streaming, file bridge, idle auto-pause, 1-click installer | Runs macOS VM on non-Apple hardware (Apple SLA/EULA risk, 18.7 GB disk, no license) |
| **Browser ADB** | `yume-chan/ya-webadb` | 3.3k | Embedded WebCodecs H.264 screen rendering inside WebView | Android-only browser ADB client |
| **Simulator Optimizer** | `MobAI-App/simslim` | 4.5k | Disabling unnecessary iOS Simulator background daemons saves Mac RAM/CPU | Local Mac utility only |
| **Privacy-First MCP** | `danielealbano/android-remote-control-mcp` | 893 | On-device PII redaction before tool outputs reach an LLM provider | Android-only, requires on-device APK + Accessibility Service |
| **1-Click Proxy** | `httptoolkit/httptoolkit` | 3.7k | Automatic `adb reverse` + proxy setup & clean teardown | Network-only tool, not a full mobile Repro/Oracle workbench |

---

## 2. Adopted Upgrades

1. **1-Click Android Reverse Proxy (`enable_reverse_proxy` / `disable_reverse_proxy`)** — Inspired by `httptoolkit`: automatically configures `adb reverse tcp:<port> tcp:<port>` and Android global `http_proxy`, and cleanly resets `http_proxy :0` on detach.
2. **MCP Privacy Mode (`--privacy-mode`, default ON) + `mobitether mcp config`** — Inspired by `android-remote-control-mcp` & `argent`: automatically redacts Bearer tokens, JWTs, cookies, and API keys from all MCP tool responses before they reach any LLM provider.
3. **BYOI Remote Mac Enhancements (`mobitether-agent`)** — Inspired by `WSM`, `baguette`, and `simslim`:
   - `GET /v1/devices/{id}/screenshot.png` for live Remote iOS Simulator preview on Windows/Linux
   - `POST /v1/devices/{id}/install` for remote `.app.zip` / `.ipa` installation
   - `POST /v1/devices/{id}/slim` to disable heavy non-essential iOS Simulator daemons (`photoanalysisd`, `mediaanalysisd`, `suggestd`)
   - Activity tracking + optional idle simulator shutdown
4. **Guided 1-Click Install Commands in Environment Doctor** — Inspired by `WSM` setup assistant: OS-aware copyable install commands (`winget`, `brew`, `pipx`) right beside any missing tool.
5. **Tauri 2 Native Installer Releases** — Automated `.msi`/`.exe`, `.dmg`, and `.AppImage`/`.deb` builds in `.github/workflows/release.yml`.
