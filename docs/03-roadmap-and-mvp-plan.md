# 03. Implementation Plan & MVP Roadmap

> Nguyên tắc cốt lõi: **Chống Scope Creep — Ưu tiên Workflow tái tạo lỗi end-to-end trên hạ tầng BYOI.**
> Mục tiêu kiểm chứng sau 4 phase đầu: *lấy một app bất kỳ, cài vào Android hoặc iOS (local hoặc qua BYOI Remote Mac), phát hiện lỗi, lưu Reproduction Bundle và tái tạo được lỗi đó trên một máy khác.*

---

## 1. Cấu trúc Repository mục tiêu

```text
MobiTether/
├── docs/                                # Research, Architecture, Literature Review, Roadmap
│   ├── 01-competitive-analysis.md
│   ├── 02-architecture-and-capability-matrix.md
│   ├── 03-roadmap-and-mvp-plan.md
│   └── 04-literature-review-and-product-decisions.md
├── crates/                              # Rust Workspace (Core + Adapters + CLI + Agent)
│   ├── mobitether-domain/               # Shared types, CapabilityMatrix, TimelineEvent, ReproBundle
│   ├── mobitether-core/                 # Orchestrator, Event Bus, Session & Evidence Store, Doctor
│   ├── mobitether-adapter-android/      # ADB, Emulator, scrcpy, Logcat
│   ├── mobitether-adapter-apple/        # simctl, devicectl, Unified Logs (macOS)
│   ├── mobitether-agent/                # BYOI Remote Mac Agent (`mobitether-agent`)
│   ├── mobitether-network/              # mitmproxy sidecar bridge, Mock/Chaos rules, HAR
│   ├── mobitether-oracle/               # Deterministic assertions, visual diff, accessibility audit
│   ├── mobitether-server/               # Local REST/WS API + MCP server
│   └── mobitether-cli/                  # CLI binary (`mobitether`)
├── sidecars/
│   └── mitmproxy-addon/                 # Python addon nhẹ cho mitmproxy (JSON event stream + mock)
├── apps/
│   └── desktop/                         # Tauri 2 + React + TypeScript + Tailwind
│       ├── src/                         # Frontend workspace UI
│       └── src-tauri/                   # Tauri 2 host nối trực tiếp với mobitether-core
└── Cargo.toml                           # Rust workspace root
```

---

## 2. Lộ trình triển khai (Phase 0 → Phase 6)

### Phase 0 — Competitive Audit, Research Foundation & Repo Bootstrap *(1–2 ngày)*
- **Mục tiêu**: Hoàn tất đối chiếu đối thủ & nền tảng học thuật (`docs/01` → `docs/04`), khởi tạo monorepo Rust Workspace + Tauri 2 + React/TS và màn hình **Environment Doctor**.
- **Deliverables**:
  - `Cargo.toml` workspace + `mobitether-domain` (`Device`, `CapabilityMatrix`, `TimelineEvent`, `DoctorReport`).
  - `apps/desktop` (Tauri 2 + Vite + React + TS) với shell tối giản: Sidebar, Device Switcher, **Environment Doctor** (phát hiện `adb`, `emulator`, `scrcpy`, `mitmproxy`, `xcrun`/`simctl`, phân tách rõ lỗi môi trường khỏi lỗi app).
- **DoD**: `cargo test` và `pnpm build` chạy xanh; Doctor xuất báo cáo năng lực chính xác theo OS đang chạy.

---

### Phase 1 — Core Workbench *(1–2 tuần)*
- **Mục tiêu**: Workbench Android chạy mượt trên Windows/Linux/macOS (và nhận diện iOS local nếu đang ở macOS).
- **Scope**:
  1. **Device Detection & Management**: Liệt kê Emulator + USB/Wi-Fi devices, Boot/Shutdown, Wireless ADB, hiển thị **Honest Capability Matrix** cho từng thiết bị.
  2. **App Launcher**: Drag-and-drop cài `.apk` (`.apks`/`.aab` nếu có `bundletool`), Launch / Terminate / Clear Data / Uninstall.
  3. **Live Logs & Crash Highlight**: Stream Logcat theo package/PID, lọc level/regex, tự gắn cờ `FATAL EXCEPTION` / ANR.
  4. **Quick Capture & Screen Mirror**: Screenshot, screen recording, mở live control qua `scrcpy`.
- **Non-goals**: Chưa làm Network Proxy, chưa làm Oracle/AI, chưa làm Remote Mac.

---

### Phase 2 — Repro Lab *(2 tuần)* — *Ưu tiên khác biệt #1*
- **Mục tiêu**: Biến phát hiện lỗi từ "one-shot" thành **Reproduction Bundle** có thể gửi cho Dev/QA/AI agent tái tạo không cần hỏi lại.
- **Scope**:
  1. **Unified Event Timeline**: Ghi đồng bộ thao tác người dùng (tap/swipe/input/navigation khi chạy qua control layer), device metadata (app version, build hash, OS, locale, timezone, permissions), logs, crash report, screenshots & video.
  2. **Reproduction Bundle Export/Import**: Xuất `.zip` gồm `report.md`, `logs.jsonl`, `crash.txt`, `recording.mp4`, keyframes và `manifest.json`.
  3. **Replay & Cleanup**: Chạy lại chuỗi thao tác từ bundle + tự dọn trạng thái (`clear data` / uninstall app tạm) để kiểm chứng tính lặp lại.

---

### Phase 3 — BYOI Remote Mac Tether *(2–3 tuần)* — *Ưu tiên khác biệt #2*
- **Mục tiêu**: Dev Windows/Linux điều khiển và debug iOS Simulator/iPhone trên máy Mac của chính họ mà không cần server trung gian.
- **Scope**:
  1. **Apple Local Adapter (macOS)**: `simctl`, `devicectl`, Apple unified logs, `.ips` crash reports.
  2. **`mobitether-agent` (BYOI Mac Worker)**: Pairing qua one-time token/mTLS, session lease, audit log, giới hạn thao tác phá hủy.
  3. **Smart Remote Connection Wizard**: Hỗ trợ **Same LAN (Bonjour/mDNS)**, **Tailscale (khuyên dùng, có wizard)**, **WireGuard**, **SSH / Custom Agent**, **My Cloud Mac**.
  4. **Remote Environment Doctor**: Tự kiểm tra Xcode, Simulator runtimes, Developer Mode & signing trên máy Mac từ xa rồi render Capability Matrix thật.

---

### Phase 4 — Network & Chaos Lab *(2 tuần)* — *Ưu tiên khác biệt #3*
- **Mục tiêu**: Lấp khoảng trống giữa backend chaos engineering và mobile UX validation.
- **Scope**:
  1. **Traffic Inspector (`mitmproxy` sidecar)**: Capture HTTP/HTTPS (reverse port cho Android, per-app/simulator proxy cho iOS), xem header/body/timing, xuất HAR gắn vào Repro Lab timeline.
  2. **Honest TLS / Pinning Detection**: Cảnh báo rõ `TLS Handshake Failed / Pinned` kèm hướng dẫn cấu hình debug build.
  3. **Mocks & Fault Injection**: Mock status/response body (tích hợp `mitmproxy` addon / Mockoon / WireMock), mô phỏng latency, timeout, connection reset, offline & reconnect (Toxiproxy/proxy rules).

---

### Phase 5 — QA Intelligence: Oracle Studio & Recipe Studio *(2–3 tuần)*
- **Mục tiêu**: Giải quyết bài toán "biết test đúng hay sai" và giảm gánh nặng bảo trì test.
- **Scope**:
  1. **Oracle Studio**: Deterministic assertions (element presence, text, accessibility label, state), so sánh screenshot với baseline, phát hiện layout inconsistency, **Accessibility Audit Report** gom nhóm theo màn hình.
  2. **AI-Assisted Proposals (Human/Deterministic-Decided)**: AI đề xuất assertions và phân tích nguyên nhân khả nghi từ bundle; **deterministic checks hoặc con người quyết định Pass/Fail**.
  3. **Recipe Studio**: Workflow YAML/JSON dùng chung intent (`Install → Launch → Login → Capture API → Toggle Offline → Assert → Export`) kèm adapter theo nền tảng (tích hợp `callstack/agent-device` / Maestro).

---

### Phase 6 — Ecosystem & Distribution *(2 tuần)*
- **Scope**: `mobitether` CLI (`--json`), Local REST/WS API, **MCP Server** cho Claude Code / Cursor / Codex / Antigravity, tích hợp CI, plugin system và bộ cài đặt native cho Windows / Linux / macOS.

---

## 3. Những thứ kiên quyết KHÔNG tự xây (No-Build List)

| Không tự viết lại | Tích hợp / Sidecar |
| :--- | :--- |
| Android virtualization engine | Google Android Emulator |
| ADB protocol từ đầu | Android Platform Tools (`adb`) |
| iOS Simulator | Apple Xcode / CoreSimulator (`simctl`, `devicectl`) |
| Android mirroring | `scrcpy` |
| HTTP(S) proxy engine | `mitmproxy` |
| Mock / Chaos engine | Mockoon / WireMock / Toxiproxy |
| UI automation runtime | `callstack/agent-device` / Maestro / Appium |
| Hosted device farm / Cloud Mac | **BYOI** (User-owned machines + LAN/Tailscale/SSH) |
