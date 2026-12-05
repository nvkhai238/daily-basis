# Daily Basis — Product Specification (PRD v2.0 — Personal Life OS)

> **Version:** 2.0 (Expanded Full-Featured Personal Life OS)  
> **Language:** Vietnamese UI (`vi-VN`), English codebase & technical docs  
> **Visual Reference:** [`stitch_tr_l_i_s_ng_s/`](../stitch_tr_l_i_s_ng_s/)

---

## 1. Product Vision & Core Philosophy

**Daily Basis** is a comprehensive, multi-user **Personal Life OS** designed for **calm daily clarity**. It unifies personal finance, time management, Vietnamese lunar almanac, habit building, deep study & knowledge retention, wellness check-ins, focus audio, and a tool-calling AI life assistant into one cohesive web platform.

### Core Design Principles
1. **Today-First Hub ("Hôm nay"):** Opening the app immediately gives a calm executive overview of the day: Solar + Lunar auspiciousness, schedule, habits, mood check-in, Pomodoro focus, quick expense logging, and today's study note.
2. **Deep Cross-Module Synergy:**
   - Natural-language chat in **Trợ lý AI** (*"Vừa ăn phở 55k bằng MoMo"*, *"Nhắc 20h ôn IELTS"*) executes real PostgreSQL mutations across Finance, Schedule, and Habits.
   - **Habit Streaks** & **Mood/Wellness** feed into the **Weekly AI Life Review**.
   - **Lunar Recurring Events** (Rằm, Mùng 1, Giỗ, sinh nhật Âm lịch) automatically project onto the Solar calendar each year.
   - **Study Notes** can generate **Flashcards** for spaced-repetition review and link to **Courses/Subjects** and **Pomodoro hours**.
   - **Pomodoro & YouTube/Ambient Audio** persist globally across route changes.
3. **Calm Minimalism at Scale:** Even with rich Life OS capabilities, every page maintains the Stitch **Calm Teal & Cushion** aesthetic (`#005454` Deep Teal, `#8E4E00` Warm Ochre, generous spacing, soft cushioned cards, `tabular-nums`, progressive disclosure via tabs/drawers so no screen feels crowded).

---

## 2. Navigation & Information Architecture

Primary top navigation keeps the clean 5-pill rhythm from Stitch, plus a compact **Thói quen & Tổng kết** (Habits & Review) section or expandable sub-tabs, and a Profile/Settings menu:

| Route | Vietnamese Label | Core Scope |
|---|---|---|
| `/` | **Hôm nay** | Daily Hub: Greeting, Lunar card, Today's Schedule, Today's Habits & Mood check-in, Pomodoro widget, Quick Expense, Quick Study Note |
| `/expenses` | **Tài chính** (Chi tiêu) | Multi-wallet (Tiền mặt/Ngân hàng/Ví), Income & Expense, Monthly & Category Budgets, Recurring Bills, Savings Goals, 6-Month Cashflow Analytics |
| `/calendar` | **Lịch & Thời gian biểu** | Integrated Lunar–Solar Grid, Auspicious Day & 24 Tiết khí Inspector, Lunar Recurring Events (Giỗ/Rằm/Mùng 1), Day Schedule Timeline, Habit Tracker & Heatmap |
| `/study` | **Góc học tập** | Deep Pomodoro, Micro-Goals, Courses/Subjects, Full-Text Searchable Daily Markdown Notebook, Spaced-Repetition Flashcards, Study Analytics |
| `/assistant` | **Trợ lý & Nhạc** | Tool-calling AI Life Assistant (log expenses/tasks/habits via chat), Weekly AI Life Review generator, Persistent YouTube Player + Saved Playlists + Ambient Sound Mixer |
| `/settings` | **Cài đặt** | Profile, Auth/Security, Wallets & Budget targets, Pomodoro presets, Theme (Light/Dark), Export/Import Data (JSON/CSV) |
| `/auth/login`, `/auth/register` | **Đăng nhập / Đăng ký** | Multi-user authentication (Email/Password + optional Google OAuth) |

---

## 3. Detailed Functional Specification by Module

### Module 1: Hôm nay — Daily Hub (`/`)
**Stitch Reference:** [`daily_basis_h_m_nay/code.html`](../stitch_tr_l_i_s_ng_s/daily_basis_h_m_nay/code.html)

- **Greeting & Daily Pulse:** Time-aware Vietnamese greeting + Solar date + live summary (remaining tasks, habits left, study sessions today).
- **Lunar & Auspicious Card:** Today's Lunar date, Can Chi, Hoàng Đạo / Hắc Đạo badge, top Giờ Hoàng Đạo, concise Nên làm / Nên tránh, plus alert if today is Rằm / Mùng 1 / user's Lunar Event.
- **Today's Schedule:** Sorted timeline with priority indicator (`Cao`, `Trung bình`, `Thấp`), completion checkbox, inline quick-add (`HH:mm` + title + category), and "Gắn vào Pomodoro" quick button.
- **Daily Habits & Mood Check-in Strip:** Compact cushioned card showing today's active habits (1-click check-off + streak badge `🔥 7 ngày`) and 1-click daily mood selector (`Rất tốt`, `Ổn định`, `Bình thường`, `Mệt mỏi`, `Căng thẳng`) + water/sleep quick log.
- **Daily Study Note Quick Card:** Synced 1:1 with `/study` for today's date, tags, debounced auto-save + manual save.
- **Pomodoro Focus Widget:** Shared global timer (25/5/15 or custom from Settings), linked task, Focus Mode (dims non-focus widgets).
- **Daily Expense & Quick Add:** Today's spending vs daily limit bar, wallet selector, recent items, inline quick-add form.

---

### Module 2: Tài chính — Personal Finance Suite (`/expenses`)
**Stitch Reference:** [`daily_basis_chi_ti_u/code.html`](../stitch_tr_l_i_s_ng_s/daily_basis_chi_ti_u/code.html)

Sub-tabs inside `/expenses` keep the main view clean while unlocking full financial power:
1. **Tổng quan & Giao dịch (Overview — Default):**
   - Month cycle selector (`Chu kỳ: 01/MM – DD/MM`).
   - 3 Summary Cards: **Đã chi tháng** (vs prev month %), **Ngân sách còn lại** (progress bar), **Thu nhập / Số dư ròng** (or Trung bình/ngày).
   - **Wallets Strip (Ví tiền):** Cards for `Tiền mặt`, `Ngân hàng`, `Ví điện tử` showing current balance (auto-updated on income/expense/transfer).
   - **Transaction History:** Grouped by date, filterable by type (`Tất cả`, `Chi tiêu`, `Thu nhập`), category, wallet, and search query. Supports edit & delete.
   - **Add Transaction Form:** Toggle `Chi tiêu` / `Thu nhập`, VND amount, description, category pills, wallet selector, date/time.
   - **Category Allocation:** Progress bars vs monthly category budgets (editable).
2. **Định kỳ & Tiết kiệm (Recurring & Savings):**
   - **Recurring Bills/Income:** Monthly/weekly items (e.g., Tiền nhà, Internet, Lương) with next due date and 1-click "Ghi nhận kỳ này".
   - **Savings Goals (Mục tiêu tiết kiệm):** Target VND, current saved VND, target date, progress bar, and "Nạp thêm" action.
3. **Phân tích (Analytics):**
   - 6-month Income vs Expense bar chart (Recharts), Category spending breakdown chart, CSV export for selected month.

---

### Module 3: Lịch, Âm lịch & Thói quen (`/calendar`)
**Stitch Reference:** [`daily_basis_l_ch_th_i_gian_bi_u/code.html`](../stitch_tr_l_i_s_ng_s/daily_basis_l_ch_th_i_gian_bi_u/code.html)

Sub-tabs: **Lịch & Thời gian biểu** | **Thói quen (Habits)**
1. **Integrated Lunar–Solar Calendar:**
   - Monday–Sunday monthly grid with Solar date, Lunar date, indicator dots for **Ngày Hoàng Đạo** (ochre), **Có lịch trình** (teal), and **Sự kiện Âm lịch** (accent star).
   - **Auspicious Day Inspector:** Can Chi (Ngày/Tháng/Năm), Hoàng Đạo / Hắc Đạo, full Giờ Hoàng Đạo, Tiết khí (Solar Term), Tuổi xung, Nên làm / Nên tránh.
   - **Lunar Recurring Events Manager:** Add custom lunar-date events (e.g., *Giỗ ông nội — 12/08 Âm lịch*, *Cúng Rằm*) that automatically highlight on the corresponding Solar date every year.
   - **Day Schedule Timeline:** View, add, edit, toggle, delete tasks (with start/end time, priority, recurrence) for the selected date.
2. **Habit Tracker & Streaks:**
   - Create daily/weekly habits with icon, color tone, and weekly target (e.g., 5/7 days).
   - Interactive 12-week completion heatmap (Teal intensity), current streak, longest streak, and completion rate %.

---

### Module 4: Góc học tập — Study & Knowledge OS (`/study`)
**Stitch Reference:** [`daily_basis_g_c_h_c_t_p/code.html`](../stitch_tr_l_i_s_ng_s/daily_basis_g_c_h_c_t_p/code.html)

Sub-tabs: **Tập trung & Sổ tay** | **Thẻ ghi nhớ (Flashcards)** | **Môn học & Thống kê**
1. **Deep Focus Pomodoro + Micro-Goals + Daily Study Notebook:**
   - Shares global Pomodoro store; allows selecting **Subject/Course** (e.g., `IELTS Reading`, `System Design`) and task to log focus time accurately.
   - Session Micro-Goals checklist.
   - **Daily Study Notebook:** Title, Subject selector, Tags, Markdown editor with preview toggle, debounced auto-save, and **PostgreSQL Full-Text Search** across all past notes (search by keyword or tag).
2. **Flashcards (Spaced Repetition — SM-2 Lite):**
   - Deck per Subject/Tag; create cards manually or highlight/quick-add from Study Notes (`Mặt trước` / `Mặt sau`).
   - Review mode showing due cards today with 4 calm recall buttons (`Quên`, `Khó`, `Nhớ`, `Rất dễ`) that schedule `nextReviewAt` automatically.
3. **Subjects & Study Analytics:**
   - Track subjects/courses with target study hours and progress bar.
   - Weekly focus minutes chart & study day streak.

---

### Module 5: Trợ lý AI & Không gian Âm nhạc (`/assistant`)
**Stitch Reference:** [`daily_basis_tr_l_nh_c/code.html`](../stitch_tr_l_i_s_ng_s/daily_basis_tr_l_nh_c/code.html)

- **Context-Aware Tool-Calling AI Assistant:**
  - Reads live PostgreSQL snapshot (schedule, wallets/expenses, habits, lunar info, study hours, flashcards due, mood).
  - **Executable Tools:** `create_expense`, `create_task`, `check_habit`, `create_flashcard`, `play_music`, `generate_weekly_review`.
  - **Weekly AI Life Review:** 1-click button *"Tổng kết tuần này"* generates and saves a structured weekly reflection (Finance health, Task completion, Habit streaks, Study hours, Suggestions for next week).
  - **Graceful Local Fallback:** Works deterministically in Vietnamese with real PostgreSQL data even if `GEMINI_API_KEY` is not provided.
- **Persistent YouTube Focus Player + Ambient Sound Mixer:**
  - Official YouTube IFrame Player mounted in persistent `AppShell`.
  - Save custom YouTube URLs/playlists into PostgreSQL (`music_playlists`).
  - Optional built-in **Ambient Sound Mixer** (gentle Web Audio synthesized rain / brown noise / soft binaural hum) with independent volume sliders.

---

### Module 6: Cài đặt & Dữ liệu (`/settings`) & Auth (`/auth/*`)
- **Multi-user Auth:** Email + Password (Argon2/bcrypt via Auth.js v5) + optional Google OAuth, plus a 1-click **"Dùng tài khoản Demo (Minh)"** button in dev mode so testing is effortless.
- **Preferences:** Display name, daily/monthly expense limits, Pomodoro focus/break minutes, Light/Dark mode.
- **Data Portability:** Export all user data as JSON backup, or export monthly transactions as CSV.
