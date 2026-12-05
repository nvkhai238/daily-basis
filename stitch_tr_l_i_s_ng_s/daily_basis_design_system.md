---
name: "daily basis — Calm Teal & Cushion"
description: "A calm, light-first editorial bento design system for daily basis, pairing Deep Teal focus tones with warm ochre accents, Fraunces serif headlines, and soft cushioned surfaces."
---

## Overview

**daily basis** is an all-in-one personal life hub built for calm daily clarity. Its visual language blends **Warm Minimalism** with **Pill & Cushion** softness: generous breathing room, crisp Vietnamese typography, and cushioned white cards resting on a cool-tinted mist canvas. Rather than overwhelming the user with dense spreadsheets or noisy dashboards, the interface separates life contexts gently through tonal elevation and restrained color accents—Deep Teal for focus and primary actions, and Warm Ochre for auspicious lunar highlights and financial awareness.

## Colors

The palette anchors on **Deep Teal Calm** (`#005454` primary, `#0F6E6E` primary container) to evoke clarity, steadiness, and focus during study sessions. **Warm Ochre** (`#8E4E00` secondary, `#C87D32` accent) adds human warmth for auspicious calendar highlights and budget indicators, while a cool-mist neutral canvas (`#F7FAFA`) keeps long reading and planning sessions restful on the eyes.

- **Primary:** Deep Teal for primary actions, active navigation pills, and Pomodoro focus controls.
- **Secondary & Accent:** Warm Ochre for lunar auspicious indicators ("Ngày Hoàng Đạo") and subtle financial highlights.
- **Surfaces:** Cool-mist canvas (`surface`) with pure white (`surface-container-lowest`) cushioned cards and soft slate-tinted containers (`surface-container-low`) for grouped secondary widgets.

```yaml
colors:
  accent: "#C87D32"
  success: "#1B6E4A"
  warning: "#A66000"
  light:
    primary: "#005454"
    on-primary: "#FFFFFF"
    primary-container: "#0F6E6E"
    on-primary-container: "#9EEDEC"
    secondary: "#8E4E00"
    on-secondary: "#FFFFFF"
    secondary-container: "#FDA95A"
    on-secondary-container: "#723E00"
    tertiary: "#743C1D"
    on-tertiary: "#FFFFFF"
    tertiary-container: "#915332"
    on-tertiary-container: "#FFD8C6"
    error: "#BA1A1A"
    on-error: "#FFFFFF"
    error-container: "#FFDAD6"
    on-error-container: "#93000A"
    background: "#F7FAFA"
    on-background: "#181C1D"
    surface: "#F7FAFA"
    surface-dim: "#D7DBDB"
    surface-bright: "#F7FAFA"
    surface-container-lowest: "#FFFFFF"
    surface-container-low: "#F1F4F4"
    surface-container: "#EBEEEE"
    surface-container-high: "#E6E9E9"
    surface-container-highest: "#E0E3E3"
    on-surface: "#181C1D"
    surface-variant: "#DAE5E4"
    on-surface-variant: "#3E4948"
    outline: "#6E7979"
    outline-variant: "#BEC9C8"
    inverse-surface: "#2D3131"
    inverse-on-surface: "#EEF1F1"
    inverse-primary: "#85D4D3"
  dark:
    primary: "#85D4D3"
    on-primary: "#003737"
    primary-container: "#0F6E6E"
    on-primary-container: "#9EEDEC"
    secondary: "#FFB778"
    on-secondary: "#4C2700"
    secondary-container: "#8E4E00"
    on-secondary-container: "#FFCFA8"
    tertiary: "#FFB692"
    on-tertiary: "#532205"
    tertiary-container: "#915332"
    on-tertiary-container: "#FFD8C6"
    error: "#FFB4AB"
    on-error: "#690005"
    error-container: "#93000A"
    on-error-container: "#FFDAD6"
    background: "#101414"
    on-background: "#E0E3E3"
    surface: "#101414"
    surface-dim: "#101414"
    surface-bright: "#363A3A"
    surface-container-lowest: "#0B0F0F"
    surface-container-low: "#181C1D"
    surface-container: "#1C2021"
    surface-container-high: "#272B2B"
    surface-container-highest: "#313536"
    on-surface: "#E0E3E3"
    surface-variant: "#3E4948"
    on-surface-variant: "#BEC9C8"
    outline: "#889392"
    outline-variant: "#3E4948"
    inverse-surface: "#E0E3E3"
    inverse-on-surface: "#2D3131"
    inverse-primary: "#03696A"
```

## Typography

**daily basis** pairs **Fraunces** (an expressive, soft-serif display face) for greetings and key daily anchors with **Geologica** (a clean, legible geometric sans-serif with full Vietnamese diacritic support) for schedules, notes, and controls. **Azeret Mono** handles Pomodoro countdowns, timestamps, and VND currency figures with `tabular-nums` alignment.

```yaml
typography:
  display-lg:
    fontFamily: "Fraunces"
    fontSize: 40px
    fontWeight: 600
    lineHeight: 48px
    letterSpacing: -0.5px
  display-lg-mobile:
    fontFamily: "Fraunces"
    fontSize: 28px
    fontWeight: 600
    lineHeight: 36px
    letterSpacing: -0.25px
  headline-lg:
    fontFamily: "Fraunces"
    fontSize: 32px
    fontWeight: 600
    lineHeight: 40px
    letterSpacing: -0.25px
  headline-md:
    fontFamily: "Fraunces"
    fontSize: 24px
    fontWeight: 600
    lineHeight: 32px
    letterSpacing: -0.15px
  title-lg:
    fontFamily: "Geologica"
    fontSize: 20px
    fontWeight: 600
    lineHeight: 28px
    letterSpacing: 0px
  title-md:
    fontFamily: "Geologica"
    fontSize: 16px
    fontWeight: 600
    lineHeight: 24px
    letterSpacing: 0px
  body-lg:
    fontFamily: "Geologica"
    fontSize: 16px
    fontWeight: 400
    lineHeight: 24px
    letterSpacing: 0px
  body-md:
    fontFamily: "Geologica"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 22px
    letterSpacing: 0px
  body-sm:
    fontFamily: "Geologica"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 18px
    letterSpacing: 0.1px
  label-lg:
    fontFamily: "Geologica"
    fontSize: 14px
    fontWeight: 500
    lineHeight: 20px
    letterSpacing: 0.1px
  label-md:
    fontFamily: "Geologica"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0.2px
  label-sm:
    fontFamily: "Geologica"
    fontSize: 11px
    fontWeight: 500
    lineHeight: 14px
    letterSpacing: 0.25px
  mono-lg:
    fontFamily: "Azeret Mono"
    fontSize: 36px
    fontWeight: 600
    lineHeight: 44px
    letterSpacing: -0.5px
  mono-lg-mobile:
    fontFamily: "Azeret Mono"
    fontSize: 28px
    fontWeight: 600
    lineHeight: 34px
    letterSpacing: -0.25px
  mono-md:
    fontFamily: "Azeret Mono"
    fontSize: 16px
    fontWeight: 500
    lineHeight: 24px
    letterSpacing: 0px
  mono-sm:
    fontFamily: "Azeret Mono"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 18px
    letterSpacing: 0px
```

## Layout & Spacing

The desktop web shell uses a **Fixed-Max-Width Grid** (`max-w-[1280px]`, centered) with a compact top navigation bar and a **7/5 Focus-First Split** for the Daily Hub: the left 7 columns hold Today's Schedule timeline and Daily Study Notes, while the right 5 columns anchor the Pomodoro Focus widget, Daily Expense summary with Quick Add, and the Lunar/Auspicious Day card. On smaller viewports (`< 1024px`), columns collapse cleanly into a single stack. Spacing follows an 8px base rhythm (`4px` micro-step).

```yaml
spacing:
  gutter-xs: 4px
  gutter-sm: 8px
  gutter-md: 16px
  gutter-lg: 24px
  gutter-xl: 32px
  section: 40px
  page-margin: 32px
```

## Elevation & Depth

Hierarchy relies on **tonal surface layering paired with soft ambient shadows** rather than heavy borders. Primary bento cards sit on `surface-container-lowest` (`#FFFFFF`) with a diffused, low-opacity teal-tinted ambient shadow (`0 8px 28px -6px rgba(15, 110, 110, 0.08)`), resting over the `surface` (`#F7FAFA`) canvas. Secondary inset blocks (such as individual schedule slots or quick-note previews) use `surface-container-low` (`#F1F4F4`) with no borders.

## Shapes

The **Pill & Cushion** shape language uses generous, friendly radii: `20px` (`lg`) for primary bento cards, `12px` (`md`) for nested list items and inputs, and `9999px` (`full`) for all action buttons, navigation tabs, and status chips.

```yaml
rounded:
  sm: 8px
  DEFAULT: 12px
  md: 14px
  lg: 20px
  xl: 24px
  full: 9999px
```

## Motion & Micro-interaction

Motion is calm, tactile, and unhurried. Button presses and pill tab switches respond within `120ms`, while card hover lifts and modal/panel reveals ease out over `220ms`. Nothing loops or pulses unless a Pomodoro timer is actively counting down.

```yaml
motion:
  state-change:
    duration: 120ms
    delay: 0ms
    timingFunction: ease-out
  surface-enter:
    duration: 220ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
  surface-exit:
    duration: 150ms
    delay: 0ms
    timingFunction: cubic-bezier(0.3, 0, 1, 1)
```

## Voice & Content Strategy

- **Tone:** Calm, encouraging, and practical Vietnamese—like a thoughtful personal assistant, never preachy or robotic.
- **Capitalisation:** Sentence case across all headings, navigation pills, and buttons (e.g., *"Bắt đầu phiên tập trung"*, *"Ghi chi tiêu nhanh"*).
- **Numbers & Dates:** Currency uses Vietnamese Dong formatting with dot separators (`145.000₫`), dates follow `Thứ Bảy, 05/12/2026`, and lunar dates pair cleanly (`15/10 Âm lịch · Ngày Hoàng Đạo`). All numbers use `tabular-nums`.
- **Action Labels:** Specific verb phrases (*"Bắt đầu 25:00"*, *"Thêm khoản chi"*, *"Lưu ghi chú"*).

## Components

Component implementations live as individual HTML sticker sheet files in
`components/`. Each file contains the canonical, styled HTML components with
`<!-- COMPONENT: name -->` comment markers. Read each file before use.

- **Button** → `@components/button.html` — `button-primary`, `button-icon`, `button-with-icon`
- **Card** → `@components/card.html` — `card-elevated`, `card-action`, `card-interactive`, `card-interactive-2`
- **Chip** → `@components/chip.html` — `chip-action`, `chip-input`, `chip-with-icon`
- **Input Field** → `@components/input-field.html` — `input-field-text`, `input-field-icon`
- **Typography** → `@components/typography.html` — `typography-display`, `typography-body`, `typography-label`
