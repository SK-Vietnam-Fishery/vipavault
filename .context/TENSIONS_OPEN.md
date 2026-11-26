# Tensions — OPEN

> Chỉ chứa Status: OPEN entries.
> Agent luôn đọc toàn bộ file này trước mỗi task.
> Khi human resolve → move sang TENSIONS_ACTIVE.md, đổi Status: RESOLVED_ACTIVE.
> Không xóa entries — chỉ move khi resolve.

---

## 2026-11-26 | process | OPEN
Status: OPEN
Tension: Execution 0.1.0–0.4.0 viết test sau code, trong khi AGENTS.md §4 và AGENT_AUTOMATION_PLAN §1.4 bắt buộc test FAIL trước.
Context: Human yêu cầu “làm luôn test sau” và làm hết plan tới 0.4.0. Plan thay thế: `.context/planning/EXECUTION_0_1_0_TO_0_4_0.md`.
Proposal: Trong phạm vi các slice của plan đó, implement rồi mới thêm test. Vẫn bắt `cargo test` và `npm test` pass trước khi coi slice xong. Sau 0.4.0, TDD của AGENTS.md có hiệu lực lại trừ khi human gia hạn.
Constraint: AGENTS.md §4 “Viết test FAIL trước (TDD)”; AGENT_AUTOMATION_PLAN §1.4.
Severity: low
Tags: process, tdd, test-after
Milestone: V1
Decision: [human fill in]

---

## 2026-11-26 | vault | OPEN
Status: OPEN
Tension: VAULT.md yêu cầu idle timeout thì zeroize key, nhưng không có khoảng thời gian nào được chốt. Questionnaire 0.1.1-009 còn trống.
Context: Slice 0.1.1 cần lock an toàn mà không bịa policy timeout.
Proposal: 0.1.1 chỉ lock thủ công (và zeroize khi drop session). Auto-lock chờ human chọn duration, dự kiến gần 0.11.0.
Constraint: `.context/modules/VAULT.md` — “Lock/idle timeout → zeroize key trước khi đóng SQLCipher connection.”
Severity: low
Tags: vault, lock, zeroize
Milestone: V1
Decision: [human fill in]

---

## 2026-11-26T08:43 | staleness | src-tauri_src_vault
Status:     OPEN
Tension:    `[auto]` thay đổi nhưng `[manual]` chưa review
Context:    Hash mismatch trong `.context/src-tauri_src_vault.md` — `09068922` → `58d5bb6b` (built: 2026-08-14T14:26)
Proposal:   Review `[manual]` Design Decisions và Invariants của module `src-tauri_src_vault`, confirm hoặc update nếu cần, rebuild để clear warning
Constraint: `[manual]` có thể outdated so với code thực tế
Severity:   low
Tags:       staleness, src-tauri_src_vault
Milestone:  V1
Decision:   [human fill in]

---

## 2026-11-26T08:53 | staleness | src-tauri_src_commands
Status:     OPEN
Tension:    `[auto]` thay đổi nhưng `[manual]` chưa review
Context:    Hash mismatch trong `.context/src-tauri_src_commands.md` — `312c4fa3` → `5f5357a7` (built: 2026-11-26T08:43)
Proposal:   Review `[manual]` Design Decisions và Invariants của module `src-tauri_src_commands`, confirm hoặc update nếu cần, rebuild để clear warning
Constraint: `[manual]` có thể outdated so với code thực tế
Severity:   low
Tags:       staleness, src-tauri_src_commands
Milestone:  V1
Decision:   [human fill in]

---

## 2026-11-26T08:59 | staleness | src
Status:     OPEN
Tension:    `[auto]` thay đổi nhưng `[manual]` chưa review
Context:    Hash mismatch trong `.context/src.md` — `47870b74` → `3614b5dd` (built: 2026-11-26T08:52)
Proposal:   Review `[manual]` Design Decisions và Invariants của module `src`, confirm hoặc update nếu cần, rebuild để clear warning
Constraint: `[manual]` có thể outdated so với code thực tế
Severity:   low
Tags:       staleness, src
Milestone:  V1
Decision:   [human fill in]

---

## 2026-11-26T09:06 | staleness | src-tauri_src_providers
Status:     OPEN
Tension:    `[auto]` thay đổi nhưng `[manual]` chưa review
Context:    Hash mismatch trong `.context/src-tauri_src_providers.md` — `c4f7706d` → `b7e3e8cd` (built: 2026-11-26T08:58)
Proposal:   Review `[manual]` Design Decisions và Invariants của module `src-tauri_src_providers`, confirm hoặc update nếu cần, rebuild để clear warning
Constraint: `[manual]` có thể outdated so với code thực tế
Severity:   low
Tags:       staleness, src-tauri_src_providers
Milestone:  V1
Decision:   [human fill in]

---

## 2026-11-26T09:21 | staleness | src_api
Status:     OPEN
Tension:    `[auto]` thay đổi nhưng `[manual]` chưa review
Context:    Hash mismatch trong `.context/src_api.md` — `68eac97c` → `5f03c1e6` (built: 2026-11-26T09:06)
Proposal:   Review `[manual]` Design Decisions và Invariants của module `src_api`, confirm hoặc update nếu cần, rebuild để clear warning
Constraint: `[manual]` có thể outdated so với code thực tế
Severity:   low
Tags:       staleness, src_api
Milestone:  V1
Decision:   [human fill in]

---
