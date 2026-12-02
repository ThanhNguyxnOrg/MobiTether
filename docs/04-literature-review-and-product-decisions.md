# 04. Evidence-Based Literature Review & Product Decisions

> Tổng hợp từ đợt rà soát học thuật trên Consensus (19 bài trọng tâm 2021–2026) và đối chiếu trực tiếp sang các quyết định thiết kế của **MobiTether**.
> Luận điểm xuyên suốt của tài liệu khoa học: **Giá trị bền vững của công cụ Mobile QA nằm ở Orchestration, Oracles và Reproducibility — không nằm ở việc tự xây Emulator hay tự vận hành Hosted Device Farm.**

---

## 1. Bảng ánh xạ Nghiên cứu → Quyết định sản phẩm (Research-to-Product Mapping)

| Nhóm chủ đề | Nghiên cứu tiêu biểu (Venue, Năm, DOI) | Phát hiện cốt lõi | Quyết định thiết kế cho **MobiTether** |
| :--- | :--- | :--- | :--- |
| **Reproducibility & Setup Tax** | **SMATA** — Elsayed & Aziz (IEEE Access 2026, `10.1109/access.2026.3692205`) | Teams tốn 30–40% nỗ lực cho setup hạ tầng; thiếu systematic event logging khiến phát hiện lỗi trở thành "one-shot". Kiến trúc chuẩn hóa đạt **88.7% bug reproducibility** và giảm **88.9% setup time** *(cần xác minh thêm quy mô lớn cho iOS)*. | Đưa **Repro Lab** (ghi đồng bộ thao tác + state + logs + network + video + cleanup) lên ưu tiên số 1 ngay sau Core Workbench. |
| **Test Maintenance Tax** | **DragonCrawl** — Puligadda et al. (ASE 2026, `10.1145/3832783.3834455`) | Bảo trì test ngốn **>30%** tổng nỗ lực QA do UI thay đổi liên tục. | Xây **Recipe Studio** theo hướng *intent-based* (YAML/JSON dùng chung intent, tách adapter theo nền tảng) thay vì hardcode tọa độ. |
| **Mobile-Side Chaos & Fault Injection** | **Scaling Mobile Chaos Testing** — Marcano et al. (ICSE-SEIP 2026, `10.1145/3786583.3786900`) | Chaos engineering phía backend không nhìn thấy lỗi UX trên mobile. Hệ thống đầu tiên ghép UI execution + service fault injection + RCA đạt **88% precision@5** *(cần full-text verification)*. | Đầu tư mạnh vào **Network & Chaos Lab** (`mitmproxy` + Mockoon/WireMock + Toxiproxy): mô phỏng latency, timeout, offline/reconnect, 5xx gắn trực tiếp với màn hình mobile. |
| **Build–Install–Launch Boundary** | **AppEval** — Xie et al. *(arXiv 2026 preprint, `10.48550/arxiv.2608.18588`)* | Agent sửa lỗi dao động **22%–90.5% Pass@1**; lỗi môi trường (thiếu SDK, device offline, pre-assertion crash) rất hay bị nhầm thành lỗi app. Kết quả định lượng hiện chỉ mới có Android. | **Environment Doctor** bắt buộc chạy pre-flight check để tách bạch rạch ròi `Environment Failure` khỏi `App Failure`. |
| **Cross-Platform iOS Asymmetry** | **LIRAT** — Yu et al. (ICSE-C 2021, `10.1109/icse43902.2021.00139`) | Image-driven replay đạt **65.85%** trên Android nhưng chỉ **35.26%** trên iOS; tuy nhiên layout giữa 2 OS rất tương đồng. | **Không hứa hẹn** "write once, run identically on Android & iOS". Dùng **Honest Capability Matrix** và **BYOI Remote Mac Agent** để phục vụ iOS một cách trung thực. |
| **Emulator Fidelity Limits** | **Virtual Device Farms** — Lin et al. (MobiCom 2023, `10.1145/3570361.3613259`) | Sai lệch lớn nhất của máy ảo đến từ vendor services/drivers và cơ chế anti-malware, không phải phần cứng. | **NO-BUILD** cho custom emulator hay hosted device farm; dùng Google Android Emulator + Apple CoreSimulator + thiết bị thật của chính user (BYOI). |
| **GUI Test Oracles (Deterministic + AI)** | **Baral et al.** (MSR 2024, `10.1145/3643991.3644930`), **Yarifard et al.** (IST 2024), **GUIPilot** (PACMSE 2025, `10.1145/3728909`), **AndroB2O** (ASE 2025), **AUITestAgent** (arXiv 2024), **PropGen** (ASE 2026) | App-independent oracles bắt 11/15 lỗi (1 FP); GUI invariants tăng 18–32% fault detection; GUIPilot đạt 99.8% precision so sánh mockup; LLM oracles đạt 61.2%–94% nhưng chưa đủ tin cậy tuyệt đối. | Xây **Oracle Studio** theo nguyên tắc: **AI chỉ đề xuất assertion & nguyên nhân khả nghi; deterministic checks hoặc con người quyết định Pass/Fail.** |
| **Whole-App Accessibility Reports** | **Swearngin et al.** (TOCHI 2024, `10.1145/3674967`) | Screen grouping đạt **96.9%** và element matching **97%**, đủ khả thi để sinh báo cáo accessibility gom nhóm toàn app. | Bổ sung **Accessibility Audit Report** khử trùng lặp vào **Oracle Studio** (Phase 5) — đòn bẩy cao, ít nặng hạ tầng cho team nhỏ. |
| **GUI Exploration (RL / Vision / LLM)** | **Yu et al. Survey** (ACM CSUR 2025), **GPTDroid** (ICSE-C 2024), **DinoDroid** (TOSEM 2024), **Fastbot2** (ASE 2022), **VTSG** (IEEE TR 2026), **TraceDroid** (PACMSE 2026) | LLM/Vision exploration vượt trội random/model-based về coverage & bug recall (GPTDroid +32% activity coverage; TraceDroid 77% recall). | Không tự train RL/VLM từ đầu; dùng lớp **Automation Adapter** tích hợp `callstack/agent-device` + Maestro, kết hợp Repro Lab để biến kết quả exploration thành bundle tái tạo được. |

---

## 2. Những tuyên bố cần xác minh toàn văn (Claims Needing Full-Text Verification)

Khi trích dẫn các con số học thuật vào tài liệu kỹ thuật hoặc benchmark của MobiTether, cần đánh dấu và đọc full-text để kiểm tra điều kiện thực nghiệm đối với:
1. Con số **50.8% developer-fixed crashes** của **Fastbot2** (ASE 2022) — cần kiểm tra định nghĩa mẫu số trong CI của ByteDance.
2. Con số **<3% coverage delta** giữa iOS và Android của **SMATA** (IEEE Access 2026) — chính tác giả lưu ý cần đánh giá trên tập ứng dụng lớn hơn.
3. Con số **88% precision@5** trong tự động quy nguyên nhân (RCA) của **Scaling Mobile Chaos Testing** (ICSE-SEIP 2026).
4. Toàn bộ số liệu của **AppEval** (arXiv 2026) — hiện là **preprint** và phần định lượng mới chỉ áp dụng cho phân vùng Android.

---

## 3. Bộ chỉ số thực nghiệm để kiểm chứng giá trị của MobiTether

Để chứng minh MobiTether tạo ra khác biệt thực sự (không chỉ là một GUI wrapper đẹp hơn), ta sẽ đo đạc theo 5 nhóm metric gắn với tài liệu nghiên cứu:
1. **Time-to-First-Run (Setup Overhead)**: Thời gian từ lúc mở app lần đầu đến khi cài & chạy được app trên Android local và iOS qua BYOI Mac Agent (so với cấu hình thủ công).
2. **Bug Reproducibility Rate & Time-to-Reproduce**: Tỉ lệ tái tạo thành công lỗi từ **Reproduction Bundle** trên một máy khác (mục tiêu tiến gần chuẩn SMATA >85%) và thời gian trung bình để tái tạo.
3. **Platform-Split Replay Success Rate**: Đo riêng tỷ lệ replay thành công trên **Android** và **iOS** (tránh che giấu khoảng cách iOS như LIRAT đã chỉ ra).
4. **Oracle Precision / Recall & False-Positive Rate**: Tỷ lệ báo động giả trên các rule của Oracle Studio (nhắm mức FP rất thấp như Baral et al. / GUIPilot).
5. **Chaos & Fault Visibility Rate**: Tỷ lệ lỗi mobile UX phát hiện được khi bật Network & Chaos Lab (timeout, 500, offline/reconnect) kèm độ chính xác của cảnh báo TLS pinning.
