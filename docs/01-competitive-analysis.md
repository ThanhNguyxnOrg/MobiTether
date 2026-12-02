# 01. Competitive Analysis & Technical Research Dossier

> Cập nhật dựa trên khảo sát trực tiếp repository GitHub ngày **2026-12-02**.
> Mục tiêu: đối chiếu kiến trúc, tính năng, license và khoảng trống thực tế của 4 dự án gần với **MobiTether** nhất để quyết định chính xác **tận dụng gì, học gì, tự xây gì và tránh gì**.

---

## 1. Bức tranh toàn cảnh (Snapshot 12/2026)

| Dự án | Stars / Forks | Ngôn ngữ / Stack | License | Định vị chính | Host OS chính thức |
| :--- | :---: | :--- | :---: | :--- | :--- |
| **[callstack/agent-device](https://github.com/callstack/agent-device)** | 5,595 ★ / 441 | TypeScript / Node.js + Swift/Kotlin helpers | **MIT** | Headless device layer (CLI + MCP + SDK) cho AI coding agents | macOS, Linux, Windows (iOS cần macOS) |
| **[dungngminh/simutil](https://github.com/dungngminh/simutil)** | 1,233 ★ / 142 | Dart / Flutter (Desktop + CLI + TUI) | **MIT** | Multi-device launcher, live streaming (`scrcpy`), recording, YAML scenario | macOS, Windows, Linux (iOS cần macOS) |
| **[pranshuchittora/simvyn](https://github.com/pranshuchittora/simvyn)** | 451 ★ / 31 | TypeScript (Web Dashboard + CLI) | **MIT** | Universal mobile devtool dashboard (14 modules) | macOS (full), Linux (Android); chưa chính thức Windows |
| **[quern-dev/quern](https://github.com/quern-dev/quern)** | 56 ★ / 5 | Python + Swift (Menu Bar + Daemon) | **Apache-2.0** | Local debug server cho AI agents (Logs + `mitmproxy` + UI + Profiling + Remote Mac) | macOS (hỗ trợ pair remote Mac) |
| **[mobile-next/mobilecli](https://github.com/mobile-next/mobilecli)** | 334 ★ / 57 | Go (CLI) | **FSL-1.1 / Apache-2.0 Future** | CLI quản lý iOS/Android devices, apps, logs, WebView | Cross-platform *(lưu ý giới hạn Competing Use)* |
| **[Droidective/Droidective](https://github.com/Droidective/Droidective)** | 65 ★ / 6 | Swift 6 + SwiftUI | **MIT** | Native macOS command palette (58 tools over ADB) cho Android & RN | macOS (Windows/Linux beta) |
| **[Miraitwo/DeviceDock](https://github.com/Miraitwo/DeviceDock)** | 0 ★ / 0 | Swift | **MIT** | Native macOS workspace cho multi-AVD Android (APK, QR camera injection, mock location, Charles proxy) | macOS (Apple Silicon, chỉ Android) |

*Sản phẩm liền kề*: **TestDock** (ứng dụng mobile phục vụ manual QA: deep links, push, test scenarios, báo cáo) — không phải desktop device orchestrator nhưng đáng tham khảo UX ghi nhận pass/fail/skip.

---

## 2. Phân tích sâu 4 dự án trọng tâm

### 2.1. `pranshuchittora/simvyn` — Benchmark tốt nhất về Web Devtool Dashboard
- **Cấu trúc monorepo**: `packages/{cli, core, dashboard, modules, server, types}` + `extensions/`.
- **14 module thực tế**: `device-management`, `app-management`, `log-viewer`, `location`, `device-settings`, `screenshot`, `deep-links`, `database` (SQLite/SharedPrefs/NSUserDefaults), `file-system`, `push`, `collections`, `crash-logs`, `clipboard`, `media`.
- **Điểm mạnh cần học**:
  - Phân tách module rất sạch: mỗi capability là một plugin/module độc lập nối vào `core` và `server`.
  - Trải nghiệm Devtool tập trung (command palette, keyboard nav, drag-and-drop install, collections chạy chuỗi thao tác trên nhiều thiết bị).
  - Mọi tính năng trên GUI đều có tương đương ở CLI (`simvyn <command>`).
- **Khoảng trống (Gaps)**:
  - **Không có Network / HTTP Traffic Inspector** (không intercept/mock/replay API).
  - **Không có Live Screen Mirroring / Interactive Stream** trong dashboard.
  - **Không có Windows host support chính thức** và không có cơ chế Remote Mac Agent.
  - Không có **Unified Timeline** ghép log + network + screenshot + crash để xuất bug report.

### 2.2. `dungngminh/simutil` — Benchmark tốt nhất về Multi-Device Streaming & Cross-Platform Desktop
- **Cấu trúc monorepo**: `packages/{simutil, simutil_adb, simutil_apple, simutil_core, simutil_h264, simutil_plugins, simutil_shared}` + Flutter `app/` (Windows, Linux, macOS).
- **Điểm mạnh cần học**:
  - Tách riêng protocol package (`simutil_adb`, `simutil_apple`, `simutil_h264`, `simutil_plugins`) dùng chung cho cả Desktop App, CLI và TUI.
  - **Nhúng sẵn `scrcpy` server** và giải mã H.264 trực tiếp, stream nhiều thiết bị cùng lúc dạng grid/spotlight, tương tác cảm ứng/bàn phím mượt, ghi hình 60fps.
  - Tính năng thực chiến rất hay: Wireless ADB qua QR code, Slim iOS Simulators (~1GB RAM thay vì 4GB), Scenario Studio (YAML), MCP server tích hợp sẵn, installer tự cài `adb`/`ffmpeg`.
- **Khoảng trống (Gaps)**:
  - **Không có Network Workbench** (không capture/mock/chaos HTTP).
  - **Không có Deep Debugging** (không Database/File Explorer, không Crash analyzer, Logcat hiện chủ yếu nằm ở CLI).
  - **Windows/Linux hoàn toàn không dùng được iOS** vì chưa có kiến trúc Remote Mac Bridge.

### 2.3. `quern-dev/quern` — Benchmark tốt nhất về Debugging, Network Interception & Remote Mac
- **Cấu trúc**: Python daemon (`server/{api, device, proxy, profiling, recording, remote, session_registry.py, screenshot_timeline.py, knowledge, ...}`), `mcp/`, `macos/{QuernMedia, QuernMenuBar}`, `tools/{sim-bridge.swift, ios-preview, ...}`.
- **Điểm mạnh cần học**:
  - **Network proxy thực chiến bằng `mitmproxy`**: capture, query, intercept, mock, replay. Đặc biệt hỗ trợ capture **per-app trên iOS Simulator mà không cần chỉnh system proxy**.
  - **Session Registry & Device Reservation**: nhiều agent/client dùng chung server không dẫm chân nhau, tự dọn app cài tạm khi kết thúc session.
  - **Paired Remote Server (`--remote NAME`)**: cho phép gọi thiết bị trên một máy Mac khác.
  - **App Knowledge Base**: lưu bản đồ màn hình (screens, pop-ups, navigation) ngay trong repo để AI agent không phải học lại từ đầu mỗi phiên.
  - **Profiling & Diagnostics**: Perfetto (Android) + Instruments (iOS) + thread stacks + `screenshot_timeline.py`.
- **Khoảng trống (Gaps)**:
  - **macOS-only daemon + menu bar**, không phải một Desktop GUI Workbench đa nền tảng (Windows/Linux/macOS).
  - Thiên về headless backend cho AI agent; thiếu GUI trực quan kiểu Proxyman/HTTP Toolkit/SimUtil cho human developer & QA thao tác hàng ngày.

### 2.4. `callstack/agent-device` — Chuẩn công nghiệp cho Automation Runtime
- **Cấu trúc**: Monorepo cực lớn (~40 packages: `platform-android`, `platform-apple`, `platform-web`, `maestro`, `proxy`, `capture-kit`, `selectors`, `session-journal`, `daemon`, `remote`, `react-native`, ...) + native helpers (`apple/{runner, snapshot-bridge}`, `android/{ime-helper, snapshot-helper}`).
- **Điểm mạnh cần tận dụng (không viết lại!)**:
  - **Accessibility Snapshot + Diff với Ref (`@e2`)** và `--settle`: tiết kiệm token và ổn định hơn nhiều so với đoán tọa độ qua screenshot.
  - **Session Journal & Replay**: lưu chuỗi hành động có thể phát lại trên CI.
  - Hỗ trợ cả CLI, MCP server và typed Node.js SDK (`createAgentDeviceClient()`), có sẵn plugin cho Maestro và cloud providers.
- **Khoảng trống (Gaps)**:
  - **Hoàn toàn headless** — không có Desktop GUI, không có Network/Proxy Workbench trực quan, không có File/DB inspector hay màn hình manual QA studio.

---

## 3. Ma trận so sánh tính năng (Feature Comparison & Gap Analysis)

| Capability | Simvyn | SimUtil | Quern | agent-device | **MobiTether (Mục tiêu)** |
| :--- | :---: | :---: | :---: | :---: | :---: |
| Desktop GUI (Win / Linux / macOS) | Web (Mac/Linux) | Native (Flutter) | Menu Bar (Mac) | Không | **Native (Tauri 2 + React)** |
| Device & App Lifecycle | Rất tốt | Tốt | Tốt | Tốt (CLI) | **MVP (Phase 1)** |
| Live Screen Mirroring / Multi-device | Không | Rất tốt (`scrcpy`) | Preview cơ bản | Không | **Phase 1–2 (`scrcpy` sidecar)** |
| **Remote Mac Tether (iOS từ Win/Linux)** | Không | Không | Có (Mac↔Mac) | Cloud/Remote | **Core Differentiator (Phase 3)** |
| **Network Traffic Inspector + Mock + Chaos** | Không | Không | Có (API/MCP) | Cơ bản | **Visual Workbench (`mitmproxy`, Phase 2)** |
| **Unified Timeline & Bug Evidence Bundle** | Không | Không | Một phần (MCP) | Replay/Trace | **Core Differentiator (Phase 2)** |
| Live Logs & Crash Reports | Tốt | CLI only | Rất tốt | Tốt (CLI) | **MVP (Phase 1)** |
| DB / File / Storage Inspector | Tốt | Không | Không | Không | **Phase 4** |
| UI Automation (YAML / Accessibility / AI) | Collections | YAML Studio | MCP + Knowledge | Rất mạnh | **Adapter tới `agent-device` / Maestro (Phase 4)** |
| CLI + Local REST API + MCP Server | CLI | CLI + MCP | REST + MCP | CLI + MCP + SDK | **Đồng bộ từ Core Orchestrator (Phase 4)** |
| Honest Capability Matrix trên UI | Không | Một phần | Một phần | Một phần | **Bắt buộc từ Phase 1** |

---

## 4. Kiểm tra License & Rủi ro pháp lý khi tích hợp

| Thành phần | License | Chiến lược tích hợp an toàn cho MobiTether |
| :--- | :---: | :--- |
| `scrcpy`, `Appium`, `Maestro`, `Perfetto`, `WireMock` | **Apache-2.0** | An toàn để bundle/sidecar hoặc gọi qua subprocess, giữ notice. |
| `mitmproxy`, `Toxiproxy`, `Mockoon`, `Bruno`, `agent-device`, `go-ios` | **MIT** | An toàn để tích hợp trực tiếp hoặc dùng làm sidecar/adapter. |
| `libimobiledevice` | **LGPL-2.1** | Chỉ dùng dạng dynamic library hoặc external CLI process, không static link nếu giữ mã nguồn đóng. |
| `MobSF`, `pymobiledevice3` | **GPL-3.0** | **Không nhúng code trực tiếp** vào core nếu MobiTether dự định thương mại/proprietary. Chỉ tích hợp dạng external optional tool / REST API do user tự chạy. |
| `mobilecli` | **FSL-1.1** | **Tránh copy/nhúng code** do điều khoản *Competing Use*. |

---

## 5. Kết luận định vị: MobiTether thắng ở đâu?

Thay vì cố làm "một bản sao có đủ 12 tab của mọi tool", **MobiTether** đánh thẳng vào **3 khoảng trống rõ rệt nhất** mà cả 4 dự án trên chưa giải quyết trọn vẹn cùng lúc:

1. **Cross-Platform Desktop thực sự + Remote Mac Tether**: Developer dùng **Windows hoặc Linux** có một desktop app nhẹ (Tauri 2) chạy Android local mượt mà, đồng thời **tether** sang máy Mac (LAN / SSH / Tailscale) để điều khiển iOS Simulator & iPhone ngay trong cùng một giao diện.
2. **Flight Recorder (Unified Session Timeline & 1-Click Bug Bundle)**: Mọi phiên test đồng bộ theo mốc thời gian **Video/Screenshot + Logcat/Unified Logs + HTTP Traffic (`mitmproxy`) + Crash** trên một timeline duy nhất. Bấm 1 nút xuất ra gói **Bug Evidence** (HAR + logs + video + steps + device state) gửi thẳng vào GitHub/Jira hoặc đưa cho AI coding agent debug.
3. **Human-First GUI + Agent-Ready Backend**: Cùng một Rust Core Orchestrator phục vụ cả **Desktop GUI** (cho dev/QA thao tác trực quan) lẫn **CLI / REST / MCP** (cho Claude Code, Cursor, Codex, CI), tái sử dụng các engine chuẩn (`adb`, `scrcpy`, `mitmproxy`, `simctl`/`devicectl`, `agent-device`/`Maestro`) qua lớp Adapter sạch.
