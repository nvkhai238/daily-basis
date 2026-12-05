# Daily Basis — Kế hoạch Tích hợp Tài khoản Ngân hàng Cá nhân (Vietnam Bank Sync)

> **Trạng thái:** Đề xuất Kiến trúc & Lộ trình Triển khai (Phase 7)  
> **Phạm vi:** Các ngân hàng Việt Nam (Vietcombank, Techcombank, MB Bank, ACB, TPBank, VPBank, BIDV, VietinBank, VIB, MoMo...)  
> **Nguyên tắc bảo mật cốt lõi:** **KHÔNG BAO GIỜ** thu thập, lưu trữ hay yêu cầu mật khẩu Internet Banking / mã PIN / OTP của người dùng.

---

## 1. Thực tế tích hợp Ngân hàng tại Việt Nam & 3 Kênh An toàn nhất

Tại Việt Nam, các ngân hàng thương mại hiện chưa mở Open Banking OAuth trực tiếp cho ứng dụng cá nhân nhỏ lẻ (theo lộ trình Thông tư 64/2024/TT-NHNN đang triển khai dần). Vì vậy, để tích hợp **an toàn – hợp pháp – ổn định lâu dài** cho Daily Basis, ta thiết kế kiến trúc **Multi-Source Bank Ingestion** theo 3 kênh từ dễ đến tự động hoàn toàn:

| Kênh tích hợp | Cách hoạt động | Ưu điểm | Phù hợp với |
|---|---|---|---|
| **Kênh A: Webhook SePay / Casso (Khuyên dùng cho tự động 100%)** | Người dùng kết nối TK ngân hàng trên SePay hoặc Casso, dán Webhook URL + Secret của Daily Basis. Mỗi khi có biến động số dư, SePay/Casso đẩy JSON real-time về Rust Backend. | Real-time (1–3 giây), hỗ trợ hầu hết ngân hàng lớn (VCB, TCB, MB, ACB, TPBank, BIDV, VPBank...), không lo bị khóa TK, không cần nuôi session scraping. | Tài khoản chính giao dịch hằng ngày (chuyển khoản, nhận lương, QR). |
| **Kênh B: Push Notification / Email Forwarder cá nhân (Miễn phí 100%)** | Dùng **iOS Shortcuts / Android MacroDroid** hoặc **Google Apps Script (Gmail)** tự động chuyển tiếp nội dung thông báo/email biến động số dư về endpoint riêng của user trên Daily Basis (`POST /api/integrations/bank/ingest`). | **Miễn phí hoàn toàn**, dùng được cả với **thẻ tín dụng (Credit Card)** & **ví MoMo/ZaloPay** vốn SePay/Casso ít hỗ trợ. | Người dùng muốn miễn phí hoặc theo dõi thêm quẹt thẻ tín dụng / ví điện tử. |
| **Kênh C: Nhập sao kê thông minh (CSV / Excel Bank Statement)** | Tải sao kê tháng từ App/Web ngân hàng (VCB, TCB, MB, ACB...) rồi kéo thả vào Daily Basis. Rust parser tự bóc tách, lọc trùng và gợi ý danh mục. | Hỗ trợ **100% mọi ngân hàng**, cực tốt để đồng bộ dữ liệu lịch sử 3–12 tháng trước đó. | Khởi tạo dữ liệu lịch sử hoặc đối soát cuối tháng. |

> **Sẵn sàng cho tương lai (Open Banking):** Tầng Rust backend định nghĩa trait `BankSourceAdapter`, nên khi ngân hàng/NAPAS mở Open Banking OAuth API cho cá nhân, chỉ cần thêm 1 adapter mới mà không phải sửa DB hay UI.

---

## 2. Kiến trúc Hệ thống (Rust Axum + PostgreSQL 16)

```mermaid
flowchart LR
  subgraph Sources["Nguồn biến động Ngân hàng"]
    S1["SePay / Casso Webhook\n(HTTPS + HMAC/API Key)"]
    S2["iOS Shortcuts / Android / Gmail Script\n(Personal Ingest Token)"]
    S3["Upload Sao kê CSV / XLSX\n(VCB, TCB, MB, ACB...)"]
  end

  subgraph RustBE["Rust Backend (Axum · /api/integrations/bank/*)"]
    Auth["Verify HMAC / Token\n+ Rate Limit"]
    Parser["Bank Parser Engine\n(Regex Bank Templates + Gemini Fallback)"]
    Dedup["Idempotency & Dedup\n(external_tx_id / sha256 hash)"]
    Rules["Auto-Categorization Engine\n(User Rules -> Keyword Map -> AI)"]
    Queue["Review Queue hoặc Auto-Commit\n(PostgreSQL ACID TX)"]
  end

  subgraph PG["PostgreSQL 16"]
    T1[("bank_connections")]
    T2[("pending_bank_transactions")]
    T3[("categorization_rules")]
    T4[("transactions + wallets")]
  end

  S1 --> Auth --> Parser --> Dedup --> Rules --> Queue
  S2 --> Auth
  S3 --> Parser
  Queue --> T2
  Queue --> T4
  T1 -.-> Auth
  T3 -.-> Rules
```

---

## 3. Mở rộng Database Schema (`backend/migrations/0002_bank_sync.sql`)

### 3.1 Cột bổ sung trên `transactions`
- `source VARCHAR(24) NOT NULL DEFAULT 'manual'` (`manual | sepay | casso | notification | csv_import`)
- `external_tx_id VARCHAR(160)` — Mã giao dịch ngân hàng hoặc SHA-256 dedup hash
- `bank_connection_id UUID REFERENCES bank_connections(id) ON DELETE SET NULL`
- Unique partial index: `CREATE UNIQUE INDEX idx_tx_user_external ON transactions(user_id, external_tx_id) WHERE external_tx_id IS NOT NULL;` → **chống ghi trùng 100% ở tầng PostgreSQL**.

### 3.2 Các bảng mới
1. **`bank_connections`**:
   - `id UUID PK`, `user_id UUID FK`, `wallet_id UUID FK` (map 1 tài khoản bank → 1 Ví trong Daily Basis, ví dụ `Ngân hàng Vietcombank`)
   - `provider VARCHAR(24)` (`sepay | casso | forwarder | csv`)
   - `bank_code VARCHAR(24)` (`VCB | TCB | MB | ACB | TPB | VPB | BIDV | VIB | MOMO`)
   - `account_mask VARCHAR(32)` (chỉ lưu 4 số cuối, ví dụ `•••• 8821`)
   - `webhook_secret_enc TEXT` (mã hóa AES-256-GCM bằng `ENCRYPTION_KEY` server-side)
   - `auto_approve BOOLEAN NOT NULL DEFAULT FALSE` (nếu `false` → đưa vào Hộp chờ duyệt; nếu `true` → ghi thẳng vào Ví)
   - `last_synced_at TIMESTAMPTZ`, `is_active BOOLEAN DEFAULT TRUE`, `created_at TIMESTAMPTZ`
2. **`pending_bank_transactions`** *(Hộp chờ đối soát — Inbox)*:
   - `id UUID PK`, `user_id UUID FK`, `bank_connection_id UUID FK`, `wallet_id UUID FK`
   - `external_tx_id VARCHAR(160)`, `tx_type VARCHAR(16)` (`expense | income`), `amount BIGINT`, `tx_date VARCHAR(10)`, `tx_time VARCHAR(5)`
   - `raw_description TEXT`, `suggested_description VARCHAR(240)`, `suggested_category VARCHAR(40)`, `confidence REAL`
   - `balance_after BIGINT` (optional, để cảnh báo lệch số dư với Ví)
   - `status VARCHAR(16) DEFAULT 'pending'` (`pending | approved | ignored`)
   - `created_at TIMESTAMPTZ`
3. **`categorization_rules`** *(Luật tự phân loại thông minh)*:
   - `id UUID PK`, `user_id UUID FK`
   - `keyword VARCHAR(120)` (ví dụ: `HIGHLANDS`, `GRAB`, `SHOPEE`, `TIEN DIEN`, `LUONG`)
   - `match_type VARCHAR(16) DEFAULT 'contains'` (`contains | regex`)
   - `target_category VARCHAR(40)`, `clean_description VARCHAR(120)` (tự làm đẹp tên giao dịch từ `"VCB.MB.GRABFOOD.12345"` → `"GrabFood"`)
   - `priority INT DEFAULT 0`

---

## 4. API Endpoints mới (Rust Backend)

| Endpoint | Chức năng |
|---|---|
| `GET/POST /api/integrations/bank/connections` | Danh sách kết nối ngân hàng; tạo kết nối mới (sinh `webhookUrl` + `webhookSecret` hiển thị 1 lần) |
| `PATCH/DELETE /api/integrations/bank/connections/{id}` | Bật/tắt `autoApprove`, đổi ví liên kết, xoay (rotate) secret, xóa kết nối |
| `POST /api/integrations/bank/webhook/{connection_id}` | Nhận Webhook từ SePay/Casso (xác thực `Authorization: Apikey ...` / HMAC header) → dedup → auto-categorize → lưu pending hoặc ACID commit |
| `POST /api/integrations/bank/ingest/{connection_id}` | Nhận text biến động số dư từ iOS Shortcuts / Android MacroDroid / Gmail Apps Script → Rust regex/AI parser bóc tách số tiền + loại giao dịch |
| `POST /api/integrations/bank/import-csv` | Upload sao kê CSV (VCB/TCB/MB/ACB/chung) → trả về preview + danh sách trùng lặp để user xác nhận nhập hàng loạt |
| `GET /api/integrations/bank/pending` | Lấy danh sách giao dịch trong **Hộp chờ đối soát** |
| `POST /api/integrations/bank/pending/{id}/approve` | Duyệt giao dịch (cho phép sửa nhanh danh mục/mô tả + tùy chọn *"Tạo luật tự động cho lần sau"*) → ghi vào `transactions` + cập nhật `wallets.balance` trong 1 ACID TX |
| `POST /api/integrations/bank/pending/{id}/ignore` | Bỏ qua giao dịch (ví dụ chuyển tiền nội bộ giữa 2 ví của chính mình) |
| `GET/POST/DELETE /api/integrations/bank/rules` | Quản lý luật tự phân loại từ khóa |

---

## 5. Trải nghiệm Giao diện (UI/UX — giữ vững phong cách Calm Teal)

Thêm tab thứ 4 trong `/expenses`: **`Kết nối Ngân hàng`** (hoặc nút cấu hình ngay trong thanh Ví):
1. **Thẻ Kết nối Ngân hàng:** Hiển thị các ngân hàng đã gắn với Ví (logo/mã bank, 4 số cuối `•••• 8821`, trạng thái `Đang đồng bộ`, thời gian sync gần nhất, nút *"Cấu hình Webhook / Shortcut"* có hướng dẫn từng bước bằng tiếng Việt).
2. **Hộp chờ đối soát (Pending Inbox):** Badge đếm số giao dịch mới từ ngân hàng. Mỗi dòng cho phép 1 bấm **Duyệt** (hoặc chọn lại danh mục + tick *"Nhớ cho lần sau"*) hoặc **Bỏ qua** (chuyển khoản nội bộ).
3. **Nút "Nhập sao kê CSV":** Kéo thả file sao kê từ VCB/TCB/MB → xem bảng preview (tự bôi mờ các dòng đã tồn tại) → bấm **"Nhập N giao dịch"**.
4. **Cảnh báo lệch số dư thông minh:** Nếu tin nhắn ngân hàng có `balance_after` khác với `wallets.balance`, hiển thị gợi ý nhẹ *"Số dư thực tế ngân hàng là 18.250.000₫ — Điều chỉnh khớp số dư?"*.

---

## 6. Lộ trình Triển khai (Phase 7 — chia 3 bước nhỏ)

- **Phase 7.1 — Nền tảng DB + Nhập sao kê CSV + Luật phân loại (An toàn, dùng ngay cho mọi ngân hàng):**
  - Migration `0002_bank_sync.sql`, `bank_connections`, `pending_bank_transactions`, `categorization_rules`.
  - Rust parser sao kê CSV (template VCB, TCB, MB, ACB + mapping cột tùy chỉnh) + SHA-256 dedup + Unit tests.
  - UI tab `Kết nối Ngân hàng` + Modal nhập sao kê + Hộp chờ đối soát.
- **Phase 7.2 — Real-time Webhook (SePay / Casso) + Mobile/Gmail Forwarder:**
  - Endpoint `POST /api/integrations/bank/webhook/{id}` (verify signature/API key) & `POST /api/integrations/bank/ingest/{id}` (Rust regex parser cho SMS/Notification tiếng Việt của VCB, TCB, MB, ACB, TPBank, MoMo).
  - Xử lý **Chuyển khoản nội bộ** (tự nhận diện khi 1 ví trừ X₫ và ví kia cộng X₫ trong vòng 5 phút để không tính nhầm vào Chi tiêu tháng!).
- **Phase 7.3 — Tự phân loại bằng AI & Đối soát số dư:**
  - Nếu không khớp `categorization_rules`, gọi Gemini (nếu có key) để đoán danh mục & làm sạch tên merchant.
  - Tự động nhắc khi lệch số dư Ví và tổng hợp nguồn giao dịch trong Weekly AI Review.

---

## 7. Checklist Bảo mật Bắt buộc
1. **Zero Banking Credentials:** Không bao giờ có form nhập username/password/OTP ngân hàng.
2. **Encrypted Secrets:** `webhook_secret_enc` mã hóa bằng AES-256-GCM với `ENCRYPTION_KEY` từ `.env` (không bao giờ trả raw secret lại qua `GET`).
3. **Constant-Time Verification:** So sánh HMAC/API Key bằng constant-time compare (`subtle` crate) để chống timing attack.
4. **Strict Idempotency:** Unique index `(user_id, external_tx_id)` + ACID `SELECT ... FOR UPDATE` trên `wallets` đảm bảo webhook bắn lại (retry) không bao giờ trừ tiền 2 lần.
5. **HTTPS Reverse Proxy khi mở ra Internet:** Khi deploy VPS/Cloud để nhận Webhook từ SePay/Casso hoặc iOS Shortcuts, chạy qua Caddy / Nginx / Cloudflare Tunnel với TLS 1.3.
