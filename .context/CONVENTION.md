# Rust convention — VipaVault

> Luật cho code Rust/Tauri trong repo này. Placement theo skvn-marine: file này là convention, `AGENTS.md` chỉ trỏ tới đây và giữ luật sản phẩm.
> Đọc mục liên quan tới task. Không copy convention WordPress của skvn-marine.
> Khi convention và `docs/vipavault-spec.md` hoặc một `RESOLVED_ACTIVE` tension lệch nhau: spec và tension đã chốt thắng. Ghi tension mới, không sửa thầm spec.

Nhãn: **MUST** bắt buộc, **SHOULD** nên làm (lệch thì ghi lý do trong commit hoặc planning note), **NEVER** cấm.

---

## 0. Đọc theo task

| Task | Đọc |
|---|---|
| Mọi thay đổi Rust | §1–§4 |
| Vault, key, SQLCipher | §5, §6 |
| Provider, sync, credential | §7 |
| Tauri command | §8 |
| Test | §9 |
| Log / error text | §4, §5 |

---

## 1. Format và crate

- **MUST** dùng `rustfmt` mặc định (edition 2021). Không thêm `rustfmt.toml` trừ khi một rule cần ngoại lệ có ghi lý do.
- **MUST** giữ crate library testable: `build_app()` trong `lib.rs`, `generate_context!()` chỉ trong `main.rs`, `[[bin]] test = false`.
- **SHOULD** chạy `cargo fmt` trước commit chạm `src-tauri/`.
- **SHOULD** để `clippy` sạch trên code mới. Không nới `allow` để giấu warning về secret hoặc `unwrap` trên file người dùng.
- **NEVER** cài Rust toolchain vào source repo. Lệnh lấy từ `.local/ENVIRONMENT.md`.

---

## 2. Layout module

```text
src-tauri/src/
  lib.rs            # build_app, module declarations
  main.rs           # binary only
  commands/         # Tauri IPC, mỏng
  vault/            # .hvault, KDF, SQLCipher, migrations, local queries
  providers/        # routing + HTTP clients (HTTP từ 0.7.0)
  sync/             # manual refresh + rate limit (từ 0.8.0)
  confuse/          # chỉ lúc gửi thông báo (từ 0.10.0)
```

- **MUST** đặt luật business ở module domain, không ở component React.
- **MUST** một file làm một việc: format file, KDF, session, migration, query dashboard tách nhau khi file vượt khoảng 300 dòng hoặc hai lý do đổi khác nhau.
- **NEVER** tạo module mới ngoài bảng `AGENTS.md` §2 khi chưa có `.context/modules/<MODULE>.md`.
- **SHOULD** để stub (`providers`, `sync`, `confuse`) trống cho đến milestone của nó, thay vì giả lập HTTP.

---

## 3. Đặt tên

- **MUST** type `PascalCase`, hàm/module `snake_case`, hằng `SCREAMING_SNAKE`.
- **MUST** tên lỗi nói trạng thái (`UnlockFailed`, `EmptyPassword`), không nhét giá trị secret vào tên hay vào `Display`.
- **SHOULD** `provider_type` và `auth_scheme` giữ đúng chuỗi spec (`cpanel`, `directadmin`, `api_token`, …).
- **NEVER** đặt tên hàm business `cpanel_*` nếu hàm đó cũng chạy cho DirectAdmin. Tên client HTTP có thể mang tên provider khi file đó chỉ là client của một provider.

---

## 4. Lỗi

- **MUST** dùng một enum lỗi (`thiserror` hoặc tương đương) ở biên module. Command map sang mã ổn định (`unlock_failed`), không trả raw SQL.
- **MUST** `Result` cho I/O, KDF, và database. `expect` chỉ cho lỗi lập trình không phụ thuộc dữ liệu người dùng (ví dụ invariant header length).
- **NEVER** đưa master password, derived key, token, hay câu SQL có key vào `Display`, `Debug`, `tracing`, hoặc chuỗi trả về IPC.
- **SHOULD** một mã lỗi cho mọi master password sai. Không báo “gần đúng”.

---

## 5. Secret và log

- **NEVER** log credential, kể cả debug.
- **NEVER** lưu master password (disk, settings, profile, log).
- **NEVER** dùng `drop()` của một buffer thường làm cách xoá key. Key material **MUST** implement `zeroize` (`Zeroize` / `ZeroizeOnDrop`) và được `zeroize()` trên lock.
- **MUST** zeroize buffer password ở command sau khi derive, trong mức Rust cho phép (bản copy trong IPC stack của Tauri không xoá được từ app code — không nhân thêm bản copy).
- **NEVER** `println!` / `dbg!` / `eprintln!` giá trị vault.
- **SHOULD** `log::warn!` một dòng cố định khi bỏ qua provider chưa hỗ trợ, không kèm token.

---

## 6. Vault và SQL

- **MUST** file vault là SQLCipher. Header plaintext chỉ chứa magic, version, salt, và tham số KDF. Phần còn lại là payload SQLCipher.
- **NEVER** mở vault bằng SQLite thường, và **NEVER** nhận file bắt đầu bằng `SQLite format 3` như thể đã mã hoá.
- **MUST** salt đi cùng file `.hvault` để copy file sang máy khác vẫn unlock được.
- **MUST** tham số production đúng spec §3: Argon2id, salt 32 byte, memory 64 MiB, iterations 3. Parallelism 1 cho đến khi có quyết định khác.
- **NEVER** để đường command dùng KDF yếu. Tham số yếu chỉ tồn tại sau `#[cfg(test)]`.
- **MUST** query bằng tham số gắn (`params!` / `?1`). Không format chuỗi người dùng vào SQL.
- **SHOULD** `PRAGMA foreign_keys = ON` sau khi set key.
- **MUST** checkpoint hoặc snapshot trước khi ghi lại payload vào file bọc, để bản `.hvault` không mất trang WAL.

---

## 7. Provider routing

- **MUST** quyết định client và bảng credential từ `provider_type` + `auth_scheme` đọc từ dữ liệu, trong `providers::routing` (hoặc file kế tiếp cùng module).
- **MUST** V1 chỉ thực thi `cpanel` và `directadmin` với `api_token` → `service_credentials`.
- **MUST** `m365` / `google_workspace` trả về skip. Bảng của chúng là `oauth_credentials` (Phase 2), không phải `service_credentials`.
- **MUST** provider lạ: warning + `Ok` skip. Không panic.
- **NEVER** gọi API bằng mật khẩu chính cPanel. Chỉ API token.
- **NEVER** auto-sync. Rate limit 1 lần / 10 phút / service khi sync tồn tại.
- **NEVER** gọi provider API khi `sync_enabled = false`, kể cả admin.
- **NEVER** so khớp literal `"cpanel"` trong dashboard, sync worker, hoặc UI logic. So khớp nằm trong bảng routing.

---

## 8. IPC

- **MUST** command mới nằm trong `commands/`, được liệt kê trong `build.rs` và capability.
- **MUST** write command kiểm tra `machine_role` ở Rust. Ẩn nút trên UI không thay thế guard.
- **NEVER** thêm command đổi `machine_role` trong V1. Viewer được cấu hình bằng file trên máy đó.
- **SHOULD** DTO trả về cho viewer bỏ khối chỉ dành cho admin (email count, disk) thay vì nhờ UI giấu dữ liệu.
- **NEVER** nhận hoặc trả `access_token` dài hạn. V1 không có OAuth.

---

## 9. Test

- **MUST** test nằm cạnh crate: `src-tauri` dùng `cargo test`, UI dùng Vitest trong `src/`.
- **MUST** test vault dùng thư mục tạm. Không đụng `~/.vipavault` thật và không commit `.hvault`.
- **SHOULD** test thuần (alert, routing, role) không mở SQLCipher khi không cần.
- **MUST** có test: password không xuất hiện trong `profiles.json` hay bytes header; viewer bị từ chối write; `sync_enabled = false` chặn provider guard; alert `< 7` / `7–30` / còn lại.
- **NEVER** snapshot mù cả cây UI. Assert vai trò, text, và `data-testid` cần cho hành vi.
- Lệnh thực thi của execution 0.1.0–0.4.0: viết test **sau** code của slice (tension `test_after_execution`). Các milestone sau trở lại TDD trong `AGENTS.md` trừ khi human gia hạn tension.

---

## 10. Nguồn

Adapted from skvn-marine `.context/CONVENTION.md` (MUST/SHOULD/NEVER và “không nhét convention vào AGENTS”) và `AGENTS.md` mục trỏ convention. Nội dung lấy từ `AGENTS.md` §5–§7, `docs/vipavault-spec.md` §3–§5, và `.context/modules/VAULT.md`.
