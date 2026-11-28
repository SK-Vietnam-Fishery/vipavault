# VipaVault — Wireframe (terminal text)

> Bản nháp bố cục để review **trước khi** code giao diện thật.
> Không phải pixel-perfect: chỉ chốt thông tin nào hiện ở đâu, thứ tự ưu tiên,
> và cái gì bị ẩn theo `machine_role`.
>
> Nguồn: `docs/vipavault-spec.md` §6, `docs/technical-decisions.md` §3.1.
> Ký hiệu: `[nút]` · `( ) radio` · `[x] checkbox` · `▾ dropdown` · `IT` = chỉ admin thấy.

Khung tham chiếu: cửa sổ desktop tối thiểu **1100×720**.

---

## 1. Màn Login / Unlock

Thứ tự cố định: **tên vault → email operator → ô mật khẩu**. Hai dòng đầu là ngữ
cảnh read-only, không tham gia xác thực (chỉ master password mở được vault).

### 1a. Lần chạy đầu — chưa có `operator_email`

```
┌───────────────────────────────────────────────────────────────┐
│                                                               │
│                        V I P A V A U L T                      │
│                                                               │
│   ┌───────────────────────────────────────────────────────┐   │
│   │  Vault      Vipa Fishery — Hosting                    │   │
│   │  ─────────────────────────────────────────────────    │   │
│   │  Bạn là ai?                                           │   │
│   │  ┌─────────────────────────────────────────────────┐  │   │
│   │  │ tuan@vipa.vn                                    │  │   │
│   │  └─────────────────────────────────────────────────┘  │   │
│   │  Chỉ dùng để ghi nhật ký. Lưu riêng trên máy này.     │   │
│   │                                                       │   │
│   │  Mật khẩu chính                                       │   │
│   │  ┌─────────────────────────────────────────────────┐  │   │
│   │  │ ••••••••••••                              [👁]  │  │   │
│   │  └─────────────────────────────────────────────────┘  │   │
│   │                                                       │   │
│   │                        [   Mở vault   ]               │   │
│   └───────────────────────────────────────────────────────┘   │
│                                                               │
│   v0.1.0 · máy: DESKTOP-IT01 · vai trò: admin                 │
└───────────────────────────────────────────────────────────────┘
```

Regex format email kiểm khi nhập. Bỏ trống → backend fallback `whoami`.

### 1b. Lần sau — đã có `operator_email`

```
│   │  Vault      Vipa Fishery — Hosting                    │
│   │  Người mở   tuan@vipa.vn                      [đổi]  │
│   │  ─────────────────────────────────────────────────    │
│   │  Mật khẩu chính                                       │
│   │  ┌─────────────────────────────────────────────────┐  │
│   │  │ ••••••••••••                              [👁]  │  │
│   │  └─────────────────────────────────────────────────┘  │
│   │                        [   Mở vault   ]               │
```

### 1c. Có ≥ 2 vault — dropdown **chỉ** ở dòng vault

```
│   │  Vault    ▾ Vipa Fishery — Hosting                   │
│   │             ├ Vipa Fishery — Hosting                 │
│   │             └ Vipa Trading — Domains                 │
│   │  Người mở   tuan@vipa.vn                      [đổi]  │
```

### 1d. Sai mật khẩu

```
│   │  ┌─────────────────────────────────────────────────┐  │
│   │  │ ••••••••                                  [👁]  │  │
│   │  └─────────────────────────────────────────────────┘  │
│   │  ✗ Mật khẩu không đúng. Thử lại.                      │
```

Không đếm ngược, không khoá máy — Argon2id đã đủ chậm. Không có PIN quick unlock.

---

## 2. Khung chính (shell)

```
┌──────────────────────────────────────────────────────────────────────────────┐
│ VipaVault   Vipa Fishery — Hosting        tuan@vipa.vn · admin   [🔒 Khoá]   │
├────────────────┬─────────────────────────────────────────────────────────────┤
│                │                                                             │
│  ▸ Tổng quan   │                                                             │
│    Dịch vụ     │                    (nội dung màn hiện tại)                  │
│    Tên miền    │                                                             │
│    Email    IT │                                                             │
│    Nhật ký     │                                                             │
│    Cài đặt     │                                                             │
│                │                                                             │
├────────────────┴─────────────────────────────────────────────────────────────┤
│ Đồng bộ gần nhất 14:32 · 3 dịch vụ cần chú ý                    ● Kết nối OK │
└──────────────────────────────────────────────────────────────────────────────┘
```

**Máy viewer (CEO):** ẩn mục `Email`, header đổi badge:

```
│ VipaVault   Vipa Fishery — Hosting     ceo@vipa.vn · CHỈ ĐỌC    [🔒 Khoá]   │
```

Chế độ chỉ đọc: mọi nút hành động biến mất (không phải disable xám), thanh
trạng thái không hiện nút đồng bộ vì `sync_enabled = false`.

---

## 3. Tổng quan (Dashboard)

Sếp và IT dùng chung màn này; IT thấy thêm hàng thẻ thứ hai + nút hành động.

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Tổng quan                                              [↻ Đồng bộ]  IT      │
│                                                                              │
│  ┌───────────────┐ ┌───────────────┐ ┌───────────────┐ ┌───────────────┐    │
│  │ Chi phí tháng │ │ Dịch vụ       │ │ Sắp hết hạn   │ │ Tài khoản mail│    │
│  │               │ │               │ │               │ │            IT │    │
│  │  12.450.000 ₫ │ │      14       │ │  🔴 2  🟡 3   │ │      37       │    │
│  │  /tháng       │ │  đang hoạt động│ │  trong 30 ngày│ │  trên 4 gói   │    │
│  └───────────────┘ └───────────────┘ └───────────────┘ └───────────────┘    │
│                                                                              │
│  Cần xử lý                                                                   │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ 🔴  vipafishery.com          Tên miền     hết hạn 3 ngày nữa   [xem]  │ │
│  │ 🔴  Hosting Mắt Bão – Gói B  Web hosting  hết hạn 6 ngày nữa   [xem]  │ │
│  │ 🟡  SSL vipa-trading.vn      Chứng chỉ    hết hạn 21 ngày nữa  [xem]  │ │
│  │ 🟡  Viettel IDC – VPS 02     VPS          hết hạn 28 ngày nữa  [xem]  │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│                                                                              │
│  Theo nhà cung cấp                        Dung lượng đĩa               IT    │
│  ┌──────────────────────────────┐  ┌──────────────────────────────────────┐ │
│  │ Mắt Bão      6   5.200.000 ₫ │  │ Gói A   ████████░░  8.1 / 10 GB      │ │
│  │ Viettel IDC  4   4.800.000 ₫ │  │ Gói B   ██████████  9.7 / 10 GB  🔴  │ │
│  │ Namecheap    4   2.450.000 ₫ │  │ Gói C   ███░░░░░░░  2.9 / 10 GB      │ │
│  └──────────────────────────────┘  └──────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────────────────────┘
```

Ngưỡng cảnh báo: 🔴 < 7 ngày · 🟡 7–30 ngày · 🟢 còn lại.

**Bản CEO** bỏ thẻ "Tài khoản mail", bỏ khối "Dung lượng đĩa", bỏ nút Đồng bộ —
còn 3 thẻ + "Cần xử lý" + "Theo nhà cung cấp".

---

## 4. Dịch vụ — danh sách

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Dịch vụ                                             [+ Thêm dịch vụ]   IT   │
│  ┌────────────────────┐  Loại ▾ Tất cả   NCC ▾ Tất cả   [x] Chỉ sắp hết hạn │
│  │ 🔍 tìm...          │                                                      │
│  └────────────────────┘                                                      │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ TÊN                  LOẠI         NCC          HẾT HẠN      CHI PHÍ    │ │
│  ├────────────────────────────────────────────────────────────────────────┤ │
│  │ 🔴 Gói B – Mắt Bão   Web hosting  Mắt Bão      06/09/2026   1.200.000 ₫│ │
│  │ 🟢 Gói A – Mắt Bão   Web hosting  Mắt Bão      14/03/2027     950.000 ₫│ │
│  │ 🟡 VPS 02            VPS          Viettel IDC  11/09/2026   2.400.000 ₫│ │
│  │ 🟢 Mail Vipa chính   Email hosting Mắt Bão     02/01/2027     600.000 ₫│ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│  14 dịch vụ · tổng 12.450.000 ₫/tháng                                        │
└──────────────────────────────────────────────────────────────────────────────┘
```

Bấm một dòng → màn chi tiết (§5). Cột "Chi phí" V1 nhập tay (`monthly_cost`).

---

## 5. Dịch vụ — chi tiết

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  ‹ Dịch vụ    Gói B – Mắt Bão                          [Sửa]  [Xoá]     IT   │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ Loại        Web hosting          Trạng thái   ● Đang hoạt động         │ │
│  │ Nhà cung cấp Mắt Bão (cpanel)    Hết hạn      06/09/2026  🔴 3 ngày    │ │
│  │ Tên miền chính vipafishery.com   Tự gia hạn   Không                    │ │
│  │ IP máy chủ  103.x.x.x            Chi phí      1.200.000 ₫/tháng        │ │
│  │ Portal      https://…:2083  [↗]  Nameserver   ns1/ns2.matbao.net       │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│                                                                              │
│  Thông tin đăng nhập                                    [+ Thêm]        IT   │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ cPanel Admin   vipafish        ••••••••  [👁 Hiện]  [⧉ Chép]          │ │
│  │ FTP backup     vipafish_bak    ••••••••  [👁 Hiện]  [⧉ Chép]          │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│  Bấm "Hiện" được ghi vào nhật ký. Tự ẩn lại sau 30 giây.                     │
│                                                                              │
│  Email trên gói này (12)                             [Xem tất cả ›]     IT   │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ ketoan@vipafishery.com     Kế toán      420 / 500 MB   ● hoạt động     │ │
│  │ sales@vipafishery.com      Kinh doanh   180 / 500 MB   ● hoạt động     │ │
│  │ …                                                                       │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│                                                                              │
│  Đồng bộ  Cập nhật lúc 14:32 hôm nay          [↻ Đồng bộ từ cPanel]     IT   │
└──────────────────────────────────────────────────────────────────────────────┘
```

Khi bị rate limit (1 lần / 10 phút / dịch vụ):

```
│  Đồng bộ  Cập nhật lúc 14:32 hôm nay          [↻ Đồng bộ]  chờ 7:12 nữa     │
```

**Bản CEO:** mất khối "Thông tin đăng nhập", mất khối email, mất hàng đồng bộ,
mất `[Sửa] [Xoá]`. Còn lại bảng thông tin chung.

---

## 6. Email — danh sách (IT)

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Email                                              [+ Tạo email mới]        │
│  Gói ▾ Tất cả    ┌──────────────────┐   [x] Chỉ tài khoản chờ đồng bộ        │
│                  │ 🔍 tìm...        │                                        │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ ĐỊA CHỈ                  NGƯỜI DÙNG      DUNG LƯỢNG   TRẠNG THÁI       │ │
│  ├────────────────────────────────────────────────────────────────────────┤ │
│  │ ketoan@vipafishery.com   Nguyễn Văn A    420/500 MB   ● hoạt động      │ │
│  │ sales@vipafishery.com    Trần Thị B      180/500 MB   ● hoạt động      │ │
│  │ kho@vipafishery.com      Lê Văn C          0/500 MB   ⧗ chờ đồng bộ    │ │
│  │ cũ@vipafishery.com       —               310/500 MB   ○ đã tắt         │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│  ⧗ 1 tài khoản chờ đẩy lên cPanel                    [Áp dụng lên cPanel]    │
└──────────────────────────────────────────────────────────────────────────────┘
```

Luồng: tạo → lưu local `pending_sync` → IT review → **Áp dụng lên cPanel**.
Không auto-sync.

---

## 7. Tạo email mới (IT)

```
┌────────────────────────────────────────────────────────────┐
│  Tạo email mới                                       [✕]   │
│  ─────────────────────────────────────────────────────────  │
│  Gói hosting   ▾ Gói B – Mắt Bão (vipafishery.com)         │
│                                                            │
│  Địa chỉ       ┌──────────────┐ @ vipafishery.com          │
│                │ kho          │                            │
│                └──────────────┘                            │
│  Tên hiển thị  ┌────────────────────────────────────────┐  │
│                │ Lê Văn C - Kho                         │  │
│                └────────────────────────────────────────┘  │
│  Bộ phận       ┌────────────────────────────────────────┐  │
│                │ Kho vận                                │  │
│                └────────────────────────────────────────┘  │
│  Dung lượng    ┌────────┐ MB                               │
│                │ 500    │                                  │
│                └────────┘                                  │
│  Mật khẩu      ┌──────────────────────────┐ [⟳ Sinh][⧉]   │
│                │ Kd#9mNpQ                 │                │
│                └──────────────────────────┘                │
│                Sinh ngẫu nhiên CSPRNG · 12 ký tự           │
│  [x] Bắt đổi mật khẩu ở lần đăng nhập đầu                  │
│  ─────────────────────────────────────────────────────────  │
│  Lưu vào vault trước, đẩy lên cPanel sau khi bạn duyệt.    │
│                             [Huỷ]  [   Lưu (chờ đồng bộ) ] │
└────────────────────────────────────────────────────────────┘
```

---

## 8. Bàn giao mật khẩu — Confuse Engine (IT)

> ⚠️ **Không thuộc V1.** Confuse đã bị cắt khỏi V1 (human chốt 2026-07-13,
> `docs/reviews/pm-review-solutions.md` §7). Giữ lại đây làm tham khảo Phase 2+.
> Xem §12 mục R1.

```
┌────────────────────────────────────────────────────────────┐
│  Gửi thông tin cho kho@vipafishery.com               [✕]   │
│  ─────────────────────────────────────────────────────────  │
│  Kênh gửi     (•) Zalo / tin nhắn      ( ) Email           │
│                                                            │
│  Nội dung sẽ chép                                          │
│  ┌──────────────────────────────────────────────────────┐  │
│  │ Email:   kho@vipafishery.com                         │  │
│  │ Mật khẩu: helloKd#9mNpQ2025abc                       │  │
│  │ (bỏ 5 ký tự đầu và 7 ký tự cuối)                     │  │
│  │ Webmail: https://vipafishery.com/webmail             │  │
│  └──────────────────────────────────────────────────────┘  │
│  Quy tắc: tiền tố "hello" · hậu tố "2025abc"   [Đổi ›]     │
│                                                            │
│  ⚠ Mật khẩu thật không bao giờ nằm nguyên trong tin nhắn.  │
│                             [Huỷ]  [ ⧉ Chép nội dung ]     │
└────────────────────────────────────────────────────────────┘
```

Chọn **Email** → khối nội dung bỏ hẳn dòng mật khẩu, chỉ còn địa chỉ + webmail
+ hướng dẫn cài đặt. Mỗi lần chép ghi `confuse_used` vào `activity_log`.

---

## 9. Nhật ký hoạt động

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Nhật ký                     Loại ▾ Tất cả   Thời gian ▾ 30 ngày             │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ 14/08 14:33  đổi mật khẩu   kho@vipafishery.com   ***abc → ***9pQ  tuan│ │
│  │ 14/08 14:32  đồng bộ        Gói B – Mắt Bão       12 email         tuan│ │
│  │ 14/08 14:20  xem mật khẩu   cPanel Admin (Gói B)  —                tuan│ │
│  │ 13/08 09:11  tạo            sales@vipafishery.com —                tuan│ │
│  └────────────────────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────────────────────┘
```

Chỉ lưu gợi ý 3 ký tự cuối (`old_value_hint`), không bao giờ lưu mật khẩu cũ.
CEO xem được nhật ký (chỉ đọc) nhưng không thấy dòng loại `viewed_password`.

---

## 10. Cài đặt

```
┌──────────────────────────────────────────────────────────────────────────────┐
│  Cài đặt                                                                     │
│  Máy này                                                                     │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ Vai trò        admin            (đặt trong app_settings.json trên máy) │ │
│  │ Người dùng     tuan@vipa.vn                                     [đổi]  │ │
│  │ Đồng bộ API    [x] bật                                             IT  │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│  Vault                                                                       │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ Tệp        ~/.vipavault/vipa-hosting.hvault                            │ │
│  │ Tự khoá    ▾ sau 15 phút không dùng                                    │ │
│  │            [Đổi mật khẩu chính]   [Sao lưu vault…]                 IT  │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
│  Quy tắc bàn giao mật khẩu   ← Phase 2+, bỏ khỏi V1 (§12 R1)           IT    │
│  ┌────────────────────────────────────────────────────────────────────────┐ │
│  │ Tiền tố  ┌──────────┐    Hậu tố  ┌──────────┐                          │ │
│  │          │ hello    │            │ 2025abc  │                          │ │
│  │          └──────────┘            └──────────┘                          │ │
│  └────────────────────────────────────────────────────────────────────────┘ │
└──────────────────────────────────────────────────────────────────────────────┘
```

---

## 11. Trạng thái rìa (edge states)

**Vault trống, chưa có dịch vụ nào**

```
│                                                                    │
│                        Chưa có dịch vụ nào                         │
│         Thêm gói hosting hoặc tên miền đầu tiên để bắt đầu.        │
│                        [+ Thêm dịch vụ]                            │
```

**Đồng bộ lỗi**

```
│  Đồng bộ  ✗ Không kết nối được cPanel (401)  15:02   [↻ Thử lại]  │
│           Kiểm tra API token trong phần Thông tin đăng nhập.       │
```

**Vault tự khoá**

```
│                     🔒  Vault đã khoá do không dùng                │
│                        [ Nhập mật khẩu để mở ]                     │
```

---

## Điểm cần chốt trước khi code

1. Tiền tệ VND định dạng `12.450.000 ₫` — đúng ý chưa?
2. Ngày hết hạn `06/09/2026` (dd/mm/yyyy) kèm số ngày còn lại — đủ chưa?
3. "Hiện mật khẩu" tự ẩn sau 30 giây — con số này hợp lý?
4. CEO có được xem nhật ký không, hay ẩn luôn mục này?
5. Điều hướng: sidebar dọc (bản này) hay tab ngang trên đầu?

---

## 12. Rà soát vs spec — 2026-08-14

> Kết quả đối chiếu bản nháp trên với `vipavault-spec.md`,
> `technical-decisions.md`, `design/wireframe-inventory.md`,
> `reviews/pm-review-solutions.md`, `.context/planning/MILESTONES_REFERENCE.md`.
> Mỗi mục có mã (R1, S1, D1…) để tiện tham chiếu khi sửa wireframe.

### 12.1 🔴 Xung đột với quyết định đã chốt — phải sửa

| # | Chỗ | Vấn đề | Nguồn |
|---|-----|--------|-------|
| **R1** | §8 + khối "Quy tắc bàn giao mật khẩu" §10 | Confuse Engine **đã cắt khỏi V1** (human chốt 2026-07-13), chuyển Phase 2+ kèm điều kiện *threat model phải rõ trước khi implement*. Wireframe vẫn vẽ như tính năng V1. Ngoài ra dòng "Mỗi lần chép ghi `confuse_used`" mâu thuẫn ghi chú schema: cột `confuse_used` **giữ trong schema V1 nhưng V1 không ghi giá trị** | `pm-review-solutions.md` §7 |
| **R2** | §2 | Wireframe ghi *"mọi nút hành động biến mất (không phải disable xám)"*; spec ghi *"Tất cả nút write bị **disabled**"*. Hai hành vi UX khác nhau — chốt một, sửa bên còn lại | spec §2, inventory §1 |
| **R3** | §2 | Badge viewer dùng chữ `CHỈ ĐỌC`; spec + inventory chốt là **"Chế độ xem"** | spec §2, inventory §1 |
| **R4** | §5 khối "Thông tin đăng nhập" | Thiếu **watermark tên IT** khi reveal password — đây là biện pháp bắt buộc trong bảng rủi ro của spec, không phải tuỳ chọn. Cần vẽ overlay reveal riêng | spec §3, inventory §6 |
| **R5** | §5 + §6 cột dung lượng `420 / 500 MB` | **Không có nguồn dữ liệu**: `email_accounts` chỉ có `quota_mb`; `cpanel_sync_cache.disk_used_mb` là mức *service*, không phải mức hộp thư. Hoặc thêm cột vào schema **trước khi 0.2.0 đóng băng migration**, hoặc chỉ hiện quota | spec §4 schema |

### 12.2 🟡 Lệch scope / thiếu màn

| # | Chỗ | Vấn đề | Nguồn |
|---|-----|--------|-------|
| **S1** | §5 `[↻ Đồng bộ từ cPanel]`, §6 `[Áp dụng lên cPanel]` | Thuộc 0.8.0 / 0.9.0 — **sau mốc dogfood 0.6.0**, và chỉ build nếu sau ≥1 tháng dùng thật vẫn thấy đau khi thao tác cPanel tay. Nên đánh dấu conditional để layout không phụ thuộc | `MILESTONES_REFERENCE.md`, pm-review §10 |
| **S2** | §3 bản CEO | Thiếu **banner tuổi dữ liệu** "Dữ liệu tại ngày DD/MM" + đỏ khi file cũ >14 ngày. pm-review đánh giá là *bắt buộc bất kể chọn phương án nào* (scope Dashboard 0.4.0) — vì cảnh báo hết hạn trên dữ liệu cũ 2 tháng tệ hơn không có cảnh báo | pm-review §2a, inventory §13.11 |
| **S3** | §1 | Thiếu **màn tạo vault lần đầu** (tên vault + master password) và **Emergency Kit** in được — cả hai thuộc 0.1.1, milestone đang active | inventory §3, pm-review §4a |
| **S4** | §1a | Luồng lần đầu khác `technical-decisions.md` §3.1.2: TD vẽ **2 bước** (ô email → `[Tiếp tục]` → màn có ô master password), wireframe gộp 1 màn. TD là source of truth → sửa wireframe, hoặc mở tension để đổi TD | TD §3.1.2 |
| **S5** | §1a caption "Chỉ dùng để ghi nhật ký" | TD chốt audit dùng `activity_log.actor_note`, **không có** `actor_email`. Nếu operator_email làm nội dung log thì phải ghi rõ mapping (`actor_note` ← `operator_email`) | TD §3.2 |
| **S6** | Sidebar §2 | Có mục "Tên miền" nhưng **không có wireframe** cho domain; `ssl_certs` cũng chỉ xuất hiện gián tiếp trong "Cần xử lý". Field đầy đủ ở inventory §8 | inventory §8 |
| **S7** | §6 cột "TRẠNG THÁI" | Trộn 2 field: `● hoạt động` / `○ đã tắt` là `is_active`; `⧗ chờ đồng bộ` là `sync_status` (`local_only\|pending_sync\|synced\|sync_error`, 0.2.0). Tài khoản vừa tắt vừa chờ đồng bộ không hiển thị được → tách 2 cột | inventory §7 |
| **S8** | §6 | Thiếu **dialog Apply**. Inventory chốt: dialog hiện **địa chỉ email, không hiện password** | inventory §7 |
| **S9** | §10 `[Đổi mật khẩu chính]` | Đúng hướng (pm-review §6b) nhưng thuộc scope **0.10.0 hardening**, không phải màn Cài đặt V1 sớm — nên ghi chú milestone | pm-review §6 |
| **S10** | §4, §5 cột tiền | Định dạng `12.450.000 ₫` (không thập phân) khớp khuyến nghị đổi cột tiền sang `INTEGER` VND, **nhưng spec §4 vẫn đang là `REAL`**. Việc sửa spec phải xong **trước khi 0.2.0 viết migration** | pm-review §8a |

### 12.3 🟢 Wireframe đã trả lời câu hỏi treo — đẩy ngược vào inventory §13

Không sai, nhưng là **quyết định mới** chưa có trong spec/inventory. Ghi lại kẻo mất:

| inventory §13 | Wireframe chốt ngầm | Ở đâu |
|---|---|---|
| #2 alert áp bảng nào | Cả `services` + `domains` + `ssl_certs` | §3 "Cần xử lý" |
| #5 tree vs master-detail vs list | List + filter, có màn detail riêng | §4, §5 |
| #6 viewer thấy danh sách không | Có — CEO chỉ bị ẩn mục Email | §2 |
| #8 empty vault CTA | Có | §11 |
| #9 reveal timeout / copy | Auto-hide 30 giây + nút Chép | §5 |
| #12 settings trong app hay sửa file tay | Có màn Cài đặt trong app: sửa `sync_enabled`, auto-lock 15 phút | §10 |

Ngoài ra wireframe chốt thêm: CEO **xem được** nhật ký (chỉ đọc) nhưng ẩn dòng
`viewed_password` (§9) — câu này inventory chưa hỏi.

### 12.4 Câu hỏi vẫn chưa trả lời

| inventory §13 | Câu hỏi |
|---|---|
| #3 | `expires_at` null hiển thị sao — xám "chưa có ngày" / ẩn / xanh? |
| #4 | Disk/email chưa sync: "Chưa sync" hay N/A? |
| #7 | Timezone hiển thị: `Asia/Ho_Chi_Minh`? |
| #10 | Ngôn ngữ UI: Việt only? |

Cộng thêm: `machine_role` **không phải ranh giới bảo mật** (pm-review §3a) — màn
Cài đặt §10 cho bật/tắt `sync_enabled` ngay trong app, cần nhất quán với thông
điệp này khi viết copy.
