# Daily Basis — Design System Mapping ("Calm Teal & Cushion")

> **Canonical Source:** [`stitch_tr_l_i_s_ng_s/daily_basis_design_system.md`](../stitch_tr_l_i_s_ng_s/daily_basis_design_system.md)  
> **HTML Mockups:** [`stitch_tr_l_i_s_ng_s/`](../stitch_tr_l_i_s_ng_s/)

This document translates the Stitch design tokens into production CSS variables, Tailwind utilities, and reusable React UI primitives so Light and Dark modes work seamlessly without duplicating `light-*` / `dark-*` classes everywhere.

---

## 1. Semantic CSS Variables (`src/app/globals.css`)

Define semantic tokens on `:root` (Light Mode) and `.dark` (Dark Mode), then map them in Tailwind config so components simply use `bg-surface`, `bg-card`, `text-primary`, `bg-secondary`, etc.:

```css
:root {
  --color-primary: #005454;
  --color-on-primary: #ffffff;
  --color-primary-container: #0f6e6e;
  --color-on-primary-container: #9eedec;

  --color-secondary: #8e4e00;
  --color-on-secondary: #ffffff;
  --color-secondary-container: #fda95a;
  --color-on-secondary-container: #723e00;

  --color-accent: #c87d32;
  --color-success: #1b6e4a;
  --color-warning: #a66000;
  --color-error: #ba1a1a;
  --color-on-error: #ffffff;

  --color-surface: #f7fafa;
  --color-surface-lowest: #ffffff;       /* Primary cushioned bento cards */
  --color-surface-low: #f1f4f4;          /* Inset items, inputs, secondary blocks */
  --color-surface-container: #ebeeee;    /* Dividers, subtle hover states */
  --color-surface-high: #e6e9e9;
  --color-surface-variant: #dae5e4;      /* Active/highlighted list item, tag pills */

  --color-on-surface: #181c1d;
  --color-on-surface-variant: #3e4948;
  --color-outline: #6e7979;
  --color-outline-variant: #bec9c8;

  --shadow-card: 0 8px 28px -6px rgba(15, 110, 110, 0.08);
}

.dark {
  --color-primary: #85d4d3;
  --color-on-primary: #003737;
  --color-primary-container: #0f6e6e;
  --color-on-primary-container: #9eedec;

  --color-secondary: #ffb778;
  --color-on-secondary: #4c2700;
  --color-secondary-container: #8e4e00;
  --color-on-secondary-container: #ffcfa8;

  --color-error: #ffb4ab;
  --color-on-error: #690005;

  --color-surface: #101414;
  --color-surface-lowest: #161b1c;
  --color-surface-low: #1c2223;
  --color-surface-container: #242a2b;
  --color-surface-high: #2b3233;
  --color-surface-variant: #233838;

  --color-on-surface: #e0e3e3;
  --color-on-surface-variant: #bec9c8;
  --color-outline: #889392;
  --color-outline-variant: #3e4948;

  --shadow-card: 0 8px 28px -6px rgba(0, 0, 0, 0.35);
}
```

---

## 2. Typography Setup (`src/app/layout.tsx`)

Load all three Google Fonts with Vietnamese subset support via `next/font/google`:
- **Display & Headlines:** `Fraunces` (weights `500`, `600`, CSS var `--font-fraunces`)
- **UI & Body:** `Geologica` (weights `400`, `500`, `600`, CSS var `--font-geologica`, `subsets: ['latin', 'vietnamese']`)
- **Timers, Timestamps, VND:** `Azeret_Mono` (weights `500`, `600`, CSS var `--font-azeret-mono`)

Rules:
- Every monetary figure (`145.000₫`), timer (`25:00`), timestamp (`08:00 – 09:15`), and calendar day number MUST use `font-mono tabular-nums`.
- Sentence case for all Vietnamese labels and buttons (*"Bắt đầu 25:00"*, *"Ghi chi tiêu"*, *"Lưu ghi chú"*).

### Icons
- Load `Material Symbols Outlined` via `<link>` in `app/layout.tsx` (matching Stitch HTML) OR wrap cleanly in a `<Icon name="timer" />` component so icon sizing (`1em`, `vertical-align: middle`) is consistent everywhere.

---

## 3. Core Layout & Shape Rules

- **Desktop Container:** `max-w-[1280px] mx-auto px-4 sm:px-6 lg:px-8`
- **Primary Bento Split:** `grid grid-cols-1 lg:grid-cols-12 gap-6 items-start`
  - `/` (`Hôm nay`), `/expenses`, `/calendar`, `/assistant`: **7 / 5 split** (`lg:col-span-7` + `lg:col-span-5`)
  - `/study` (`Góc học tập`): **5 / 7 split** (Pomodoro + Micro-goals on left 5 cols, Study Notebook on right 7 cols)
- **Pill & Cushion Radii:**
  - Primary bento cards: `rounded-[20px]` (`rounded-lg` in Stitch config) + `bg-surface-lowest` + `shadow-[var(--shadow-card)]` (no heavy borders!)
  - Inset rows & input fields: `rounded-[14px]` (`rounded-md`) + `bg-surface-low` + `border-0` + `focus:bg-surface-lowest focus:ring-2 focus:ring-primary`
  - All buttons, nav tabs, and chips: `rounded-full`
- **Mobile Navigation (`< md`):**
  - Sticky bottom navigation bar with the 5 tabs (icon + short label: `Hôm nay`, `Chi tiêu`, `Lịch`, `Học tập`, `Trợ lý`) so mobile users can navigate effortlessly with one thumb.

---

## 4. Reusable UI Primitives (`src/components/ui/`)

Build these small, composable primitives first in Phase 0:
1. **`Card.tsx`** — Cushioned card container (`rounded-[20px] bg-surface-lowest p-6 shadow-card`).
2. **`Button.tsx`** — Variants: `primary` (Deep Teal pill), `secondary` (`surface-low` pill), `ghost`, `danger`, `icon` (circular icon button). Includes `active:scale-[0.98] transition-all duration-150`.
3. **`Chip.tsx`** — Filter & category pills with `aria-pressed` active state (`bg-primary text-on-primary` vs `bg-surface-low text-on-surface-variant`).
4. **`Input.tsx` & `Select.tsx`** — Borderless cushioned fields (`bg-surface-low rounded-[14px] focus:bg-surface-lowest focus:ring-2 focus:ring-primary`).
5. **`ProgressBar.tsx`** — Soft pill track (`h-2 rounded-full bg-surface-low overflow-hidden`) with smooth width transition and tone variants (`primary`, `secondary`, `warning`, `error`).
6. **`Tabs.tsx`** — Pill-segmented sub-navigation matching the top navbar (`bg-surface-low p-1 rounded-full`) used for sub-views inside `/expenses`, `/calendar`, and `/study` to keep complex Life OS modules visually calm.
7. **`Modal.tsx`** — Accessible dialog with soft backdrop blur, `rounded-[24px]` cushioned surface, ESC-to-close, and focus trap.
8. **`Icon.tsx`** — Renders `<span className="material-symbols-outlined ..." aria-hidden="true">{name}</span>`.

## 5. Data Visualization Palette (Recharts & Heatmaps)
- **Income / Positive / Habit Completed:** `var(--color-primary)` (`#005454` light / `#85D4D3` dark)
- **Expense / Auspicious Highlight:** `var(--color-secondary)` (`#8E4E00` light / `#FFB778` dark)
- **Accent / Secondary Series:** `var(--color-accent)` (`#C87D32`)
- **Habit Heatmap Scale (0 → 4):** `surface-low` → `#CFE4E3` → `#7EBABA` → `#0F6E6E` → `#005454` (dark mode inverted softly with teal opacity steps).
