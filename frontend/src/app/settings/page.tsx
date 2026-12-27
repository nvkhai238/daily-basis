"use client";

import { useEffect, useState, type FormEvent } from "react";
import { api } from "@/lib/api";
import { useAuth } from "@/components/auth/AuthProvider";
import { usePomodoroStore } from "@/stores/usePomodoroStore";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { Icon } from "@/components/ui/Icon";
import { CalendarLinksPanel } from "@/components/settings/CalendarLinksPanel";
import { ReminderSettings } from "@/components/settings/ReminderSettings";

type Settings = {
  displayName: string; dailyExpenseLimit: number; monthlyExpenseLimit: number;
  dailyPomodoroTarget: number; pomodoroFocusMinutes: number; pomodoroShortBreakMinutes: number;
  pomodoroLongBreakMinutes: number; themePreference: "light" | "dark" | "system";
};
const defaults: Settings = { displayName: "", dailyExpenseLimit: 300000, monthlyExpenseLimit: 10000000, dailyPomodoroTarget: 4, pomodoroFocusMinutes: 25, pomodoroShortBreakMinutes: 5, pomodoroLongBreakMinutes: 15, themePreference: "light" };
const cardClass = "rounded-[20px] bg-surface-lowest p-5 shadow-card sm:p-6";

export default function SettingsPage() {
  const { user, refresh } = useAuth();
  const [settings, setSettings] = useState<Settings>(defaults);
  const [loading, setLoading] = useState(true);
  const [saving, setSaving] = useState(false);
  const [notice, setNotice] = useState("");
  const [error, setError] = useState("");
  useEffect(() => { void api<Settings>("/settings").then((data) => { setSettings(data); applyTheme(data.themePreference); applyPomodoro(data); }).catch(() => setError("Chưa tải được cài đặt tài khoản.")).finally(() => setLoading(false)); }, []);
  function applyPomodoro(value: Settings) {
    const timer = usePomodoroStore.getState();
    if (timer.targetEndTime) return;
    const minutes = timer.mode === "focus" ? value.pomodoroFocusMinutes : timer.mode === "shortBreak" ? value.pomodoroShortBreakMinutes : value.pomodoroLongBreakMinutes;
    timer.setMode(timer.mode, minutes);
  }
  function applyTheme(theme: Settings["themePreference"]) {
    const dark = theme === "dark" || (theme === "system" && window.matchMedia("(prefers-color-scheme: dark)").matches);
    document.documentElement.classList.toggle("dark", dark);
    localStorage.setItem("daily-basis-theme", dark ? "dark" : "light");
  }
  function update<K extends keyof Settings>(key: K, value: Settings[K]) { setSettings((old) => ({ ...old, [key]: value })); }
  async function save(event: FormEvent) {
    event.preventDefault(); setSaving(true); setError(""); setNotice("");
    try {
      const saved = await api<Settings>("/settings", { method: "PATCH", body: JSON.stringify(settings) });
      setSettings(saved); applyTheme(saved.themePreference); applyPomodoro(saved); await refresh(); setNotice("Cài đặt đã được lưu.");
    } catch { setError("Chưa lưu được cài đặt. Vui lòng kiểm tra lại thông tin."); }
    finally { setSaving(false); }
  }
  const field = "mt-1 min-h-11 w-full rounded-xl border border-outline-variant/50 bg-surface px-3 text-sm outline-none focus:border-primary focus:ring-2 focus:ring-primary/15";
  return <div className="mx-auto max-w-4xl space-y-6">
    <header><p className="mb-2 text-sm font-medium text-primary">Cá nhân hóa không gian</p><h1 className="font-display text-3xl font-semibold sm:text-4xl">Cài đặt</h1><p className="mt-2 text-sm text-on-surface-variant">Điều chỉnh nhịp sinh hoạt và giữ bản sao dữ liệu của bạn.</p></header>
    <form onSubmit={(event) => void save(event)} className="space-y-6">
      <section className={cardClass}><div className="mb-5 flex items-center gap-3"><span className="grid h-10 w-10 place-items-center rounded-2xl bg-primary/10 text-primary"><Icon name="person" /></span><div><h2 className="font-semibold">Hồ sơ cá nhân</h2><p className="text-sm text-on-surface-variant">Thông tin hiển thị trong Daily Basis.</p></div></div>
        <div className="grid gap-4 sm:grid-cols-2"><label className="text-sm">Tên hiển thị<input className={field} value={settings.displayName} onChange={(event) => update("displayName", event.target.value)} maxLength={120} required /></label><label className="text-sm">Địa chỉ email<input className={`${field} opacity-70`} value={user?.email ?? ""} readOnly /></label></div>
      </section>
      <section className={cardClass}><div className="mb-5 flex items-center gap-3"><span className="grid h-10 w-10 place-items-center rounded-2xl bg-secondary/10 text-secondary"><Icon name="account_balance_wallet" /></span><div><h2 className="font-semibold">Ngân sách chi tiêu</h2><p className="text-sm text-on-surface-variant">Đặt hạn mức nhắc nhở phù hợp với bạn.</p></div></div>
        <div className="grid gap-4 sm:grid-cols-2"><label className="text-sm">Hạn mức mỗi ngày (₫)<input className={`${field} font-mono tabular-nums`} type="number" min="0" step="1000" value={settings.dailyExpenseLimit} onChange={(event) => update("dailyExpenseLimit", Number(event.target.value))} /></label><label className="text-sm">Hạn mức mỗi tháng (₫)<input className={`${field} font-mono tabular-nums`} type="number" min="0" step="10000" value={settings.monthlyExpenseLimit} onChange={(event) => update("monthlyExpenseLimit", Number(event.target.value))} /></label></div>
      </section>
      <section className={cardClass}><div className="mb-5 flex items-center gap-3"><span className="grid h-10 w-10 place-items-center rounded-2xl bg-primary/10 text-primary"><Icon name="timer" /></span><div><h2 className="font-semibold">Nhịp Pomodoro</h2><p className="text-sm text-on-surface-variant">Chọn thời lượng tập trung và nghỉ ngơi.</p></div></div>
        <div className="grid gap-4 sm:grid-cols-2"><label className="text-sm">Số phiên mục tiêu mỗi ngày<input className={field} type="number" min="1" max="24" value={settings.dailyPomodoroTarget} onChange={(event) => update("dailyPomodoroTarget", Number(event.target.value))} /></label><label className="text-sm">Tập trung (phút)<input className={field} type="number" min="1" max="180" value={settings.pomodoroFocusMinutes} onChange={(event) => update("pomodoroFocusMinutes", Number(event.target.value))} /></label><label className="text-sm">Nghỉ ngắn (phút)<input className={field} type="number" min="1" max="60" value={settings.pomodoroShortBreakMinutes} onChange={(event) => update("pomodoroShortBreakMinutes", Number(event.target.value))} /></label><label className="text-sm">Nghỉ dài (phút)<input className={field} type="number" min="1" max="120" value={settings.pomodoroLongBreakMinutes} onChange={(event) => update("pomodoroLongBreakMinutes", Number(event.target.value))} /></label></div>
      </section>
      <section className={cardClass}><div className="mb-4 flex items-center gap-3"><span className="grid h-10 w-10 place-items-center rounded-2xl bg-surface-variant text-primary"><Icon name="palette" /></span><div><h2 className="font-semibold">Giao diện</h2><p className="text-sm text-on-surface-variant">Chọn sáng, tối hoặc theo thiết bị.</p></div></div><div className="grid gap-2 sm:grid-cols-3">{([["light", "Sáng", "light_mode"], ["dark", "Tối", "dark_mode"], ["system", "Theo thiết bị", "settings_brightness"]] as const).map(([value, label, icon]) => <label key={value} className={`flex cursor-pointer items-center gap-3 rounded-xl border p-3 text-sm ${settings.themePreference === value ? "border-primary bg-primary/5 text-primary" : "border-outline-variant/40"}`}><input type="radio" name="theme" value={value} checked={settings.themePreference === value} onChange={() => { update("themePreference", value); applyTheme(value); }} /><Icon name={icon} />{label}</label>)}</div></section>
      {error && <p role="alert" className="text-sm text-error">{error}</p>}{notice && <p role="status" className="text-sm text-success">{notice}</p>}
      <div className="flex justify-end"><Button type="submit" disabled={saving || loading}>{saving ? "Đang lưu…" : "Lưu cài đặt"}</Button></div>
    </form>
    <ReminderSettings className={cardClass} />
    <CalendarLinksPanel className={cardClass} />
    <section className={cardClass}><div className="mb-5 flex items-center gap-3"><span className="grid h-10 w-10 place-items-center rounded-2xl bg-primary/10 text-primary"><Icon name="database" /></span><div><h2 className="font-semibold">Dữ liệu của bạn</h2><p className="text-sm text-on-surface-variant">Tải xuống bản sao cá nhân hoặc giao dịch theo tháng.</p></div></div><div className="flex flex-wrap gap-3"><a href="/api/export?format=json" download className="inline-flex min-h-11 items-center gap-2 rounded-full bg-primary px-5 text-sm font-medium text-on-primary"><Icon name="download" /> Tải bản sao JSON</a><a href={`/api/export?format=csv&month=${new Date().toLocaleDateString("sv-SE", { timeZone: "Asia/Ho_Chi_Minh" }).slice(0, 7)}`} download className="inline-flex min-h-11 items-center gap-2 rounded-full bg-surface-low px-5 text-sm font-medium hover:bg-surface-variant"><Icon name="table_view" /> Xuất CSV tháng này</a></div><p className="mt-3 text-xs text-on-surface-variant">Bản JSON gồm hồ sơ và toàn bộ dữ liệu trong tài khoản. Bản CSV chỉ gồm giao dịch tháng đang chọn.</p></section>
  </div>;
}
