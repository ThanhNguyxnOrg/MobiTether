# 02. System Architecture & Honest Capability Matrix

## 1. Triết lý kiến trúc

1. **Orchestrator, không phải Re-implementation**: Không tự viết lại ADB protocol từ đầu, không tự build emulator, không tự viết HTTP proxy engine. MobiTether là **Core Orchestrator** chuẩn hóa trạng thái thiết bị, sự kiện, timeline và evidence, giao tiếp với các engine chuẩn qua lớp **Adapter / Sidecar**.
2. **Local-First & Lightweight**: Chọn **Tauri 2 + React/TypeScript (UI) + Rust (Core)** để giữ RAM thấp, binary gọn, chạy native trên Windows, Linux, macOS.
3. **Single Source of Truth cho cả Human & AI**: Mọi hành động (boot device, install app, start proxy, capture bug bundle) đều đi qua **Core Orchestrator**. Desktop UI (Tauri IPC), CLI, Local REST/WebSocket API và MCP Server chỉ là các *frontend* gọi chung một tập Command/Event.
4. **Honest Capability Matrix**: Không bao giờ "giả vờ hỗ trợ" hoặc báo thành công giả. Mỗi thiết bị tự khai báo năng lực thực tế (`Supported`, `Partial`, `RequiresMacOS`, `RequiresRemoteMac`, `RequiresRootOrDebuggable`, `Unsupported`) để UI bật/tắt đúng chức năng và giải thích rõ lý do.

---

## 2. Sơ đồ kiến trúc tổng thể

```mermaid
flowchart TD
    subgraph Frontends["Giao diện & Tích hợp"]
        UI["Desktop UI (Tauri 2 + React/TS)"]
        CLI["mobitether CLI"]
        MCP["MCP Server (stdio / SSE)"]
        API["Local REST + WebSocket API"]
    end

    subgraph Core["Rust Core Orchestrator (mobitether-core)"]
        REG["Device Registry & Session Lease"]
        CAP["Capability Matrix Engine"]
        BUS["Unified Event Bus (Timestamped)"]
        TL["Flight Recorder / Timeline Correlator"]
        EV["Evidence Store (SQLite + Artifacts)"]
        POL["Security & License Boundary Guard"]
    end

    subgraph Adapters["Platform & Engine Adapters (Sidecars / Subprocess)"]
        AND["Android Adapter (adb, emulator, scrcpy)"]
        APP["Apple Local Adapter (simctl, devicectl, xcrun)"]
        RMA["Remote Mac Agent (gRPC/WS over SSH/TLS)"]
        NET["Network Lab Adapter (mitmproxy + Mock/Toxiproxy)"]
        AUTO["Automation Adapter (agent-device / Maestro)"]
        DIAG["Diagnostics Adapter (Logcat, Unified Logs, Crash, Perfetto)"]
    end

    UI --> Core
    CLI --> Core
    MCP --> Core
    API --> Core

    Core --> AND
    Core --> APP
    Core --> RMA
    Core --> NET
    Core --> AUTO
    Core --> DIAG

    RMA -. "Tether (LAN / Tailscale / SSH)" .-> MAC["Remote macOS Host (Xcode + iOS Sim/Device)"]
```

---

## 3. Phân rã Module trong Rust Core (`mobitether-core`)

| Crate / Module | Trách nhiệm chính |
| :--- | :--- |
| `mobitether-domain` | Kiểu dữ liệu dùng chung: `Device`, `Platform`, `CapabilityState`, `TimelineEvent`, `Session`, `BugBundle`. |
| `mobitether-orchestrator` | Quản lý vòng đời session, device registry, event bus (broadcast channel), health check sidecars. |
| `mobitether-adapter-android` | Wrapper cho `adb`, `avdmanager`/`emulator`, `aapt2`/`bundletool`, `scrcpy` sidecar, Logcat parser & crash detector. |
| `mobitether-adapter-apple` | Wrapper cho `xcrun simctl`, `xcrun devicectl`, Apple unified log stream, `.ips` crash parser (chỉ kích hoạt trên macOS hoặc qua Remote Mac Agent). |
| `mobitether-remote-agent` | Binary nhẹ (`mobitether-agent`) chạy trên máy Mac từ xa: xác thực mTLS/token, expose device stream, `simctl`/`devicectl`, log stream và proxy tunnel về Desktop Windows/Linux. |
| `mobitether-network` | Quản lý `mitmproxy` sidecar (chế độ addon Python nhẹ đẩy JSON events qua local socket/WS), quản lý Mock rules, Chaos profiles (latency/drop/timeout), xuất HAR. |
| `mobitether-evidence` | Lưu trữ session metadata trong SQLite; lưu video/screenshot/HAR/logs theo thư mục phiên; đóng gói **Bug Evidence Bundle** (`.zip` / Markdown). |
| `mobitether-server` | Local HTTP/WS API + MCP server (JSON-RPC) dùng chung trait với Tauri commands. |

---

## 4. Honest Capability Matrix (Nguyên tắc thiết kế bắt buộc)

Mỗi trạng thái có mã chuẩn:
- `SUPPORTED`: Hoạt động đầy đủ local.
- `PARTIAL`: Hoạt động một phần (UI phải hiển thị rõ giới hạn).
- `REMOTE_MAC`: Khả dụng khi kết nối tới **Remote Mac Agent**.
- `REQUIRES_DEBUG_BUILD`: Yêu cầu app debuggable / authorized build / CA trust.
- `UNSUPPORTED`: Không hỗ trợ về mặt kỹ thuật trên cấu hình hiện tại.

### 4.1. Theo Host OS

| Chức năng | Android (Win/Linux/macOS) | iOS trên macOS (Local) | iOS trên Win/Linux (Không có Mac) | iOS trên Win/Linux (+ Remote Mac Agent) |
| :--- | :---: | :---: | :---: | :---: |
| Phát hiện & quản lý Emulator / Simulator | `SUPPORTED` | `SUPPORTED` | `UNSUPPORTED` | `REMOTE_MAC` |
| Phát hiện thiết bị thật qua USB | `SUPPORTED` | `SUPPORTED` | `PARTIAL` *(libimobiledevice/go-ios)* | `REMOTE_MAC` |
| Cài đặt / Gỡ app (APK/AAB vs IPA/.app) | `SUPPORTED` | `SUPPORTED` | `PARTIAL` *(IPA ký sẵn)* | `REMOTE_MAC` |
| Screen Mirroring & Điều khiển | `SUPPORTED` (`scrcpy`) | `SUPPORTED` (Sim) / `PARTIAL` (Real) | `UNSUPPORTED` | `REMOTE_MAC` |
| Screenshot & Screen Recording | `SUPPORTED` | `SUPPORTED` | `UNSUPPORTED` | `REMOTE_MAC` |
| Live Logs (Logcat / Unified Logs) | `SUPPORTED` | `SUPPORTED` | `PARTIAL` *(syslog)* | `REMOTE_MAC` |
| Crash Reports | `SUPPORTED` | `SUPPORTED` (`.ips`) | `PARTIAL` | `REMOTE_MAC` |
| HTTP/HTTPS Network Inspector | `REQUIRES_DEBUG_BUILD`* | `REQUIRES_DEBUG_BUILD`* | `PARTIAL` *(Wi-Fi proxy)* | `REMOTE_MAC` |
| DB / App Sandbox Explorer | `REQUIRES_DEBUG_BUILD` | `SUPPORTED` (Sim) / `PARTIAL` (Real) | `UNSUPPORTED` | `REMOTE_MAC` |
| UI Automation (`agent-device`/Maestro) | `SUPPORTED` | `SUPPORTED` | `UNSUPPORTED` | `REMOTE_MAC` |

*\*Lưu ý minh bạch về Network Interception*: Với HTTPS, app có **Certificate Pinning**, dùng **raw TCP/UDP socket**, hoặc Android API 24+ không cấu hình `network_security_config` tin user CA sẽ **không thể giải mã TLS**. UI của MobiTether **bắt buộc** gắn nhãn rõ `TLS Handshake Failed / Pinned` thay vì im lặng bỏ qua hoặc báo thành công.

---

## 5. Thiết kế Flight Recorder (Unified Session Timeline)

Đây là điểm khác biệt lớn nhất về trải nghiệm của MobiTether:

```text
Session: "login-bug-2026-12-02" (Pixel 8 API 35 — com.acme.app v2.4.1)
00:00.000 [SESSION]  Started recording (1080x2400 @ 30fps, mitmproxy :8888, logcat pid=14203)
00:02.140 [ACTION]   User tap (540, 1820) — button "Sign In"
00:02.210 [NETWORK]  POST https://api.acme.com/v1/auth/login -> 500 Internal Server Error (342ms)
00:02.218 [LOG/E]    AuthRepo: Unexpected response body: null
00:02.235 [CRASH]    FATAL EXCEPTION: NullPointerException at LoginViewModel.kt:84
00:02.250 [CAPTURE]  Auto-snapshot screenshot + crash tombstone attached
```

- Mọi nguồn dữ liệu (Log, HTTP Request/Response, Crash, Screenshot, UI Action) đều chuẩn hóa về chung một schema `TimelineEvent { id, session_id, ts_ms, kind, severity, summary, payload_ref }`.
- Khi bấm **Export Bug Bundle**, MobiTether tạo ra một thư mục / file `.zip` gồm:
  - `report.md` (tóm tắt device info, app version, timeline sự kiện, stack trace, curl lệnh lỗi — copy thẳng vào GitHub Issue / Jira).
  - `network.har` (toàn bộ HTTP traffic đã lọc sensitive headers tùy chọn).
  - `logs.jsonl` & `crash.txt`.
  - `recording.mp4` + keyframe screenshots.
  - `manifest.json` (machine-readable để AI agent đọc trực tiếp qua MCP).

---

## 6. Thiết kế BYOI Remote Mac Agent (`mobitether-agent`) & Connection Wizard

- **Triết lý BYOI (Bring Your Own Infrastructure)**: *Your devices. Your machines. Your control.* MobiTether **không** vận hành device farm, **không** host máy Mac hộ người dùng, và **không** yêu cầu tài khoản cloud trung tâm.
- **5 phương thức kết nối trong Remote Connection Wizard**:

| Phương thức | Khi nào dùng | Cơ chế / Yêu cầu | Mức độ khuyên dùng |
| :--- | :--- | :--- | :---: |
| **Same LAN** | PC Windows/Linux và Mac cùng mạng Wi-Fi/LAN | Tự khám phá bằng **Bonjour / mDNS** *(xử lý rõ quyền Local Network)* | Dễ nhất |
| **Tailscale** | Mac ở nhà, PC ở văn phòng/trường học | Chạy qua tailnet riêng của user + Tailscale Access Grants *(có setup wizard hướng dẫn)* | **Khuyên dùng** |
| **WireGuard** | User đã có VPN nội bộ tự quản lý | Endpoint + cấu hình VPN của user | Tốt |
| **SSH / Custom Agent** | Có Mac server riêng | SSH tunnel / private network + one-time pairing token | Tốt |
| **My Cloud Mac** | User tự thuê Mac cloud từ bên thứ 3 | User tự cài `mobitether-agent` trên instance của họ | Linh hoạt |

- **Luồng UX thông minh (không chỉ là 1 ô nhập IP)**:
  1. Workbench phát hiện máy không có iOS execution backend → hiển thị rõ: `iOS testing requires a Mac with Xcode`.
  2. Hướng dẫn cài `mobitether-agent` trên máy Mac của người dùng.
  3. Chọn phương thức kết nối (LAN / Tailscale / WireGuard / SSH / Cloud Mac) và pair bằng **one-time token / mTLS**.
  4. Tự chạy **Remote Environment Doctor** xác nhận: Xcode active path, iOS Simulator runtimes, trạng thái pair thiết bị thật, Developer Mode & signing.
  5. Cập nhật **Capability Matrix** thực tế cho từng thiết bị iOS vừa tether.
- **Nguyên tắc bảo mật bắt buộc**:
  - **Không bao giờ** yêu cầu user mở port ADB, SSH hay Worker API trực tiếp ra Public Internet.
  - Kết nối private (LAN/VPN/SSH tunnel), xác thực bằng key/one-time token, cấp quyền theo job, **device lease** (tránh 2 người dùng đè nhau), **audit log**, giới hạn thao tác phá hủy (`erase`/`uninstall`), và không lưu mật khẩu/private key của user lên bất kỳ server bên ngoài nào.
- **Kênh dữ liệu (WebSocket / gRPC multiplexed)**:
  - **Control channel**: `simctl`/`devicectl`, capability discovery, chunked upload `.app`/`.ipa`.
  - **Telemetry channel**: unified logs, crash `.ips`, proxy traffic events.
  - **Media channel**: H.264 / adaptive FPS frame stream + input forwarding (tap/swipe/keyboard).
