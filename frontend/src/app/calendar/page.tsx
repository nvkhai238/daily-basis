"use client";

import { useCallback, useEffect, useMemo, useState, type FormEvent } from "react";
import Link from "next/link";
import { api } from "@/lib/api";
import { getTodayISODate } from "@/lib/format";
import { Card } from "@/components/ui/Card";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { Select } from "@/components/ui/Select";
import { Modal } from "@/components/ui/Modal";
import { LinkedAgenda } from "@/components/calendar/LinkedAgenda";

type LunarEvent = { id: string; title: string; lunarDay: number; lunarMonth: number | null; isRecurringYearly: boolean; note: string | null };
type DayInfo = { date: string; solarDay: number; solarMonth: number; solarYear: number; lunar: { day: number; month: number; year: number; isLeapMonth: boolean }; canChiDay: string; canChiMonth: string; canChiYear: string; isHoangDao: boolean; hoangDaoHours: string[]; solarTerm: string; shouldDo: string[]; avoid: string[]; lunarEvents: LunarEvent[] };
type CalendarDay = { info: DayInfo; inMonth: boolean; scheduleCount: number; linkedCount: number };
type Task = { id: string; date: string; startTime: string; endTime: string | null; title: string; category: string; priority: string; status: string; recurrence: string };
type Habit = { id: string; name: string; icon: string; targetDaysPerWeek: number; isArchived: boolean; currentStreak: number; longestStreak: number; weeklyRate: number; completedDates: string[] };
type HeatmapDay = { date: string; count: number };
const card = "rounded-[20px] bg-surface-lowest p-5 shadow-card sm:p-6";
const recurrenceLabels: Record<string, string> = { daily: "Hằng ngày", weekly: "Hằng tuần", monthly: "Hằng tháng" };
const weekDays = ["T2", "T3", "T4", "T5", "T6", "T7", "CN"];
const isoDate = (date: Date) => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`;
const asDate = (value: string) => new Date(`${value}T12:00:00`);
const monthKey = (date: Date) => `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}`;

export default function CalendarPage() {
  const today = getTodayISODate();
  const [tab, setTab] = useState<"calendar" | "habits">("calendar");
  const [month, setMonth] = useState(() => asDate(today));
  const [selected, setSelected] = useState(today);
  const [days, setDays] = useState<CalendarDay[]>([]);
  const [tasks, setTasks] = useState<Task[]>([]);
  const [habits, setHabits] = useState<Habit[]>([]);
  const [heatDays, setHeatDays] = useState<HeatmapDay[]>([]);
  const [eventModal, setEventModal] = useState(false);
  const [habitModal, setHabitModal] = useState(false);
  const [archiveModal, setArchiveModal] = useState(false);
  const [deletingTask, setDeletingTask] = useState<Task | null>(null);
  const [showArchived, setShowArchived] = useState(false);
  const selectedDay = days.find((day) => day.info.date === selected)?.info;

  const loadMonth = useCallback(async () => {
    const result = await api<{ days: CalendarDay[] }>(`/lunar?year=${month.getFullYear()}&month=${month.getMonth() + 1}`);
    setDays(result.days);
  }, [month]);
  const loadTasks = useCallback(async () => {
    const result = await api<{ tasks: Task[] }>(`/tasks?date=${selected}`);
    setTasks(result.tasks);
  }, [selected]);
  const loadHabits = useCallback(async () => {
    const result = await api<{ habits: Habit[]; days: HeatmapDay[] }>("/habits/heatmap?weeks=12");
    setHabits(result.habits);
    setHeatDays(result.days);
  }, []);
  useEffect(() => { void loadMonth(); }, [loadMonth]);
  useEffect(() => { void loadTasks(); }, [loadTasks]);
  useEffect(() => { void loadHabits(); }, [loadHabits]);

  const selectedTasks = useMemo(() => [...tasks].sort((a, b) => a.startTime.localeCompare(b.startTime)), [tasks]);
  async function addTask(event: FormEvent<HTMLFormElement>) {
    event.preventDefault(); const element = event.currentTarget; const form = new FormData(element);
    await api("/tasks", { method: "POST", body: JSON.stringify({ date: selected, startTime: form.get("startTime"), title: form.get("title"), category: form.get("category"), priority: "medium", recurrence: form.get("recurrence") }) });
    element.reset(); await loadTasks(); await loadMonth();
  }
  async function toggleTask(task: Task) { await api(`/tasks/${task.id}`, { method: "PATCH", body: JSON.stringify({ status: task.status === "done" ? "todo" : "done" }) }); await loadTasks(); }
  async function deleteTask(task: Task, scope = "one") { await api(`/tasks/${task.id}?scope=${scope}`, { method: "DELETE" }); setDeletingTask(null); await loadTasks(); await loadMonth(); }
  async function createEvent(event: FormEvent<HTMLFormElement>) {
    event.preventDefault(); const form = new FormData(event.currentTarget);
    await api("/lunar/events", { method: "POST", body: JSON.stringify({ title: form.get("title"), lunarDay: Number(form.get("lunarDay")), lunarMonth: form.get("lunarMonth") ? Number(form.get("lunarMonth")) : null, note: form.get("note"), isRecurringYearly: true }) });
    setEventModal(false); await loadMonth();
  }
  async function deleteEvent(event: LunarEvent) { await api(`/lunar/events?id=${event.id}`, { method: "DELETE" }); await loadMonth(); }
  async function createHabit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault(); const form = new FormData(event.currentTarget);
    await api("/habits", { method: "POST", body: JSON.stringify({ name: form.get("name"), icon: form.get("icon"), targetDaysPerWeek: Number(form.get("targetDaysPerWeek")) }) });
    setHabitModal(false); await loadHabits();
  }
  async function archiveHabit(habit: Habit, isArchived: boolean) { await api(`/habits/${habit.id}`, { method: "PATCH", body: JSON.stringify({ isArchived }) }); await loadHabits(); }
  async function toggleHabit(habit: Habit) { await api(`/habits/${habit.id}/toggle?date=${today}`, { method: "POST" }); await loadHabits(); }
  const shownHabits = habits.filter((habit) => showArchived || !habit.isArchived);
  const heatWeeks = useMemo(() => Array.from({ length: 12 }, (_, week) => heatDays.slice(week * 7, week * 7 + 7)), [heatDays]);
  function moveMonth(offset: number) { const next = new Date(month.getFullYear(), month.getMonth() + offset, 1); setMonth(next); setSelected(isoDate(next)); }

  return <div className="flex w-full flex-col gap-6">
    <header className="flex flex-wrap items-end justify-between gap-4"><div><h1 className="font-display text-4xl">Lịch &amp; Thói quen</h1><p className="mt-2 text-on-surface-variant">Một nhịp sống có kế hoạch, vẫn đủ khoảng thở cho mỗi ngày.</p></div><div className="flex gap-1 rounded-full bg-surface-low p-1" role="tablist" aria-label="Lịch và thói quen"><button role="tab" aria-selected={tab === "calendar"} onClick={() => setTab("calendar")} className={`rounded-full px-4 py-2 text-sm ${tab === "calendar" ? "bg-primary text-on-primary" : "text-on-surface-variant"}`}>Lịch &amp; Thời gian biểu</button><button role="tab" aria-selected={tab === "habits"} onClick={() => setTab("habits")} className={`rounded-full px-4 py-2 text-sm ${tab === "habits" ? "bg-primary text-on-primary" : "text-on-surface-variant"}`}>Thói quen</button></div></header>

    {tab === "calendar" ? <div className="grid gap-6 lg:grid-cols-12">
      <Card className="lg:col-span-7"><div className="mb-5 flex flex-wrap items-center justify-between gap-3"><div><h2 className="text-xl font-semibold">{month.toLocaleDateString("vi-VN", { month: "long", year: "numeric" })}</h2><p className="mt-1 text-sm text-on-surface-variant">Lịch âm dương và những dấu mốc của bạn. <Link href="/settings#lien-ket-lich" className="text-primary underline underline-offset-2">Liên kết lịch</Link></p></div><div className="flex items-center gap-2"><Button variant="secondary" aria-label="Tháng trước" onClick={() => moveMonth(-1)}>←</Button><Button variant="secondary" onClick={() => { const d = asDate(today); setMonth(d); setSelected(today); }}>Hôm nay</Button><Button variant="secondary" aria-label="Tháng sau" onClick={() => moveMonth(1)}>→</Button></div></div>
        <div className="mb-2 grid grid-cols-7 text-center text-xs font-semibold text-on-surface-variant">{weekDays.map((day) => <span key={day} className="py-2">{day}</span>)}</div><div className="grid grid-cols-7 gap-1.5">{days.map(({ info, inMonth, scheduleCount, linkedCount }) => <button key={info.date} onClick={() => setSelected(info.date)} className={`relative flex min-h-[82px] flex-col items-center rounded-2xl border p-2 transition hover:bg-surface-low ${selected === info.date ? "border-primary bg-primary/5 ring-1 ring-primary" : "border-transparent"} ${inMonth ? "text-on-surface" : "text-on-surface-variant/45"}`}><span className="font-mono text-sm tabular-nums">{info.solarDay}</span><span className="mt-1 font-mono text-[10px] tabular-nums text-on-surface-variant">{info.lunar.day}/{info.lunar.month}</span><span className="mt-auto flex h-2.5 items-center gap-1">{info.isHoangDao && <i className="h-1.5 w-1.5 rounded-full bg-secondary" title="Ngày Hoàng Đạo" />}{scheduleCount > 0 && <i className="h-1.5 w-1.5 rounded-full bg-primary" title="Có lịch trình" />}{linkedCount > 0 && <i className="h-1.5 w-1.5 rounded-full bg-success" title="Lịch liên kết, hóa đơn hoặc mục tiêu" />}{info.lunarEvents.length > 0 && <i className="h-1.5 w-1.5 rounded-full bg-error" title="Sự kiện âm lịch" />}</span></button>)}</div><div className="mt-4 flex flex-wrap gap-4 text-xs text-on-surface-variant"><span className="flex items-center gap-2"><i className="h-2 w-2 rounded-full bg-secondary"/>Ngày Hoàng Đạo</span><span className="flex items-center gap-2"><i className="h-2 w-2 rounded-full bg-primary"/>Có lịch trình</span><span className="flex items-center gap-2"><i className="h-2 w-2 rounded-full bg-success"/>Lịch liên kết và tài chính</span><span className="flex items-center gap-2"><i className="h-2 w-2 rounded-full bg-error"/>Sự kiện âm lịch</span></div>
      </Card>
      <div className="flex flex-col gap-6 lg:col-span-5">
        <Card><div className="mb-4 flex items-start justify-between gap-3"><div><p className="text-sm text-on-surface-variant">{selected}</p><h2 className="mt-1 text-xl font-semibold">{selectedDay ? `${selectedDay.solarDay}/${selectedDay.solarMonth} · ${selectedDay.canChiDay}` : "Thông tin ngày"}</h2></div>{selectedDay && <span className={`rounded-full px-3 py-1 text-xs font-medium ${selectedDay.isHoangDao ? "bg-secondary/10 text-secondary" : "bg-surface-low text-on-surface-variant"}`}>{selectedDay.isHoangDao ? "Hoàng Đạo" : "Hắc Đạo"}</span>}</div>{selectedDay && <><p className="text-sm text-on-surface-variant">{selectedDay.lunar.day}/{selectedDay.lunar.month} âm lịch{selectedDay.lunar.isLeapMonth ? " (tháng nhuận)" : ""} · {selectedDay.canChiMonth} · {selectedDay.canChiYear}</p><div className="mt-4 grid grid-cols-2 gap-3 text-sm"><div className="rounded-2xl bg-surface-low p-3"><span className="text-xs text-on-surface-variant">Giờ Hoàng Đạo</span><p className="mt-1 leading-6">{selectedDay.hoangDaoHours.join(" · ")}</p></div><div className="rounded-2xl bg-surface-low p-3"><span className="text-xs text-on-surface-variant">24 Tiết khí</span><p className="mt-1">{selectedDay.solarTerm}</p></div></div><div className="mt-3 grid grid-cols-2 gap-3 text-sm"><div><span className="font-medium text-primary">Nên làm</span><p className="mt-1 text-on-surface-variant">{selectedDay.shouldDo.join(" · ")}</p></div><div><span className="font-medium text-secondary">Tránh</span><p className="mt-1 text-on-surface-variant">{selectedDay.avoid.join(" · ")}</p></div></div><div className="mt-4 border-t border-outline-variant/30 pt-4"><div className="mb-3 flex items-center justify-between"><h3 className="font-semibold">Sự kiện âm lịch</h3><Button variant="secondary" onClick={() => setEventModal(true)}>＋ Thêm</Button></div>{selectedDay.lunarEvents.length ? selectedDay.lunarEvents.map((event) => <div key={event.id} className="mb-2 flex items-center justify-between rounded-xl bg-surface-low px-3 py-2 text-sm"><span>{event.title}</span><button aria-label={`Xóa ${event.title}`} onClick={() => void deleteEvent(event)} className="rounded-full px-2 text-on-surface-variant hover:text-error">×</button></div>) : <p className="text-sm text-on-surface-variant">Chưa có sự kiện cho ngày này.</p>}</div></>}</Card>
        <Card><div className="mb-4 flex items-center justify-between"><div><h2 className="text-xl font-semibold">Lịch trình trong ngày</h2><p className="mt-1 text-sm text-on-surface-variant">{selectedTasks.length} hoạt động</p></div></div><ul className="space-y-2">{selectedTasks.map((task) => <li key={task.id} className="flex items-center gap-3 rounded-2xl bg-surface-low p-3"><input aria-label={`Hoàn thành ${task.title}`} type="checkbox" checked={task.status === "done"} onChange={() => void toggleTask(task)} className="h-4 w-4 accent-primary"/><span className="w-12 shrink-0 font-mono text-xs tabular-nums text-primary">{task.startTime}</span><span className={`min-w-0 flex-1 text-sm ${task.status === "done" ? "text-on-surface-variant line-through" : ""}`}>{task.title}{task.recurrence !== "none" && <span className="ml-2 inline-block rounded-full bg-primary/10 px-2 py-0.5 text-[11px] text-primary">{recurrenceLabels[task.recurrence]}</span>}</span><button onClick={() => { if (task.recurrence === "none") void deleteTask(task); else setDeletingTask(task); }} aria-label={`Xóa ${task.title}`} className="px-2 text-on-surface-variant hover:text-error">×</button></li>)}{!selectedTasks.length && <li className="py-3 text-center text-sm text-on-surface-variant">Ngày này chưa có lịch trình.</li>}</ul><form onSubmit={(event) => void addTask(event)} className="mt-4 flex flex-wrap gap-2"><Input type="time" name="startTime" aria-label="Giờ bắt đầu" defaultValue="16:30" className="w-32" required/><Input name="title" aria-label="Tên lịch trình" placeholder="Thêm lịch cho ngày này..." className="min-w-[160px] flex-1" required/><Select name="category" aria-label="Danh mục" className="w-32"><option>Học tập</option><option>Công việc</option><option>Cá nhân</option></Select><Select name="recurrence" aria-label="Lặp lại" className="w-40"><option value="none">Không lặp</option>{Object.entries(recurrenceLabels).map(([value, label]) => <option key={value} value={value}>{label}</option>)}</Select><Button type="submit">Thêm</Button></form><LinkedAgenda date={selected} /></Card>
      </div>
    </div> : <div className="space-y-6"><Card><div className="flex flex-wrap items-center justify-between gap-3"><div><h2 className="text-xl font-semibold">Thói quen nhỏ, ngày dài nhẹ hơn</h2><p className="mt-1 text-sm text-on-surface-variant">Theo dõi nhịp đều đặn của bạn trong 12 tuần gần nhất.</p></div><div className="flex gap-2"><Button variant="secondary" onClick={() => setArchiveModal(true)}>Quản lý lưu trữ</Button><Button onClick={() => setHabitModal(true)}>＋ Tạo thói quen</Button></div></div><div className="mt-5 grid gap-3 sm:grid-cols-2 xl:grid-cols-3">{shownHabits.map((habit) => <article key={habit.id} className="rounded-2xl bg-surface-low p-4"><div className="flex items-start justify-between"><div><span className="text-2xl" aria-hidden="true">{habit.icon}</span><h3 className="mt-2 font-semibold">{habit.name}</h3></div><span className="text-xs text-on-surface-variant">{habit.targetDaysPerWeek}/7 ngày</span></div><div className="mt-4 grid grid-cols-3 gap-2 text-center"><div><strong className="block font-mono text-lg tabular-nums">{habit.currentStreak}</strong><span className="text-xs text-on-surface-variant">Chuỗi hiện tại</span></div><div><strong className="block font-mono text-lg tabular-nums">{habit.longestStreak}</strong><span className="text-xs text-on-surface-variant">Dài nhất</span></div><div><strong className="block font-mono text-lg tabular-nums">{habit.weeklyRate}%</strong><span className="text-xs text-on-surface-variant">Mục tiêu tuần</span></div></div>{!habit.isArchived && <Button variant="secondary" className="mt-4 w-full" onClick={() => void toggleHabit(habit)}>{habit.completedDates.includes(today) ? "Đã hoàn thành hôm nay ✓" : "Đánh dấu hôm nay"}</Button>}</article>)}{!shownHabits.length && <p className="py-8 text-center text-sm text-on-surface-variant sm:col-span-2 xl:col-span-3">Chưa có thói quen. Hãy bắt đầu với một điều nhỏ.</p>}</div></Card>
      <Card><div className="mb-4 flex items-center justify-between"><div><h2 className="font-semibold">Bản đồ 12 tuần</h2><p className="mt-1 text-sm text-on-surface-variant">Mỗi ô là số thói quen bạn hoàn thành trong ngày.</p></div><span className="text-xs text-on-surface-variant">Ít <i className="mx-1 inline-block h-3 w-3 rounded bg-primary/10"/><i className="mr-1 inline-block h-3 w-3 rounded bg-primary/35"/><i className="mr-1 inline-block h-3 w-3 rounded bg-primary/65"/><i className="inline-block h-3 w-3 rounded bg-primary"/> Nhiều</span></div><div className="overflow-x-auto pb-2"><div className="grid w-max grid-flow-col grid-rows-7 gap-1">{heatWeeks.flat().map((day) => <span key={day.date} title={`${day.date}: ${day.count} lần hoàn thành`} className={`h-4 w-4 rounded-[4px] ${day.count === 0 ? "bg-surface-low" : day.count === 1 ? "bg-primary/25" : day.count === 2 ? "bg-primary/50" : day.count === 3 ? "bg-primary/75" : "bg-primary"}`}/>)}</div></div></Card></div>}

    <Modal open={eventModal} onClose={() => setEventModal(false)} title="Thêm sự kiện âm lịch"><form onSubmit={(event) => void createEvent(event)} className="space-y-4"><Input name="title" placeholder="Ví dụ: Giỗ ông nội" required/><div className="grid grid-cols-2 gap-3"><label className="space-y-1 text-sm">Ngày âm lịch<Input name="lunarDay" type="number" min="1" max="30" required defaultValue={selectedDay?.lunar.day}/></label><label className="space-y-1 text-sm">Tháng âm lịch<Input name="lunarMonth" type="number" min="1" max="12" placeholder="Tùy chọn" defaultValue={selectedDay?.lunar.month}/></label></div><Input name="note" placeholder="Ghi chú (không bắt buộc)"/><Button type="submit" className="w-full">Lưu sự kiện</Button></form></Modal>
    <Modal open={deletingTask !== null} onClose={() => setDeletingTask(null)} title="Xóa lịch lặp lại">{deletingTask && <><p className="mb-4 text-sm text-on-surface-variant">“{deletingTask.title}” đang lặp lại {recurrenceLabels[deletingTask.recurrence]?.toLocaleLowerCase("vi")}. Những ngày đã hoàn thành sau đó vẫn được giữ.</p><div className="flex flex-wrap gap-2"><Button variant="secondary" onClick={() => void deleteTask(deletingTask)}>Chỉ xóa ngày này</Button><Button variant="danger" onClick={() => void deleteTask(deletingTask, "future")}>Xóa từ ngày này trở đi</Button></div></>}</Modal>
    <Modal open={habitModal} onClose={() => setHabitModal(false)} title="Tạo thói quen"><form onSubmit={(event) => void createHabit(event)} className="space-y-4"><Input name="name" placeholder="Ví dụ: Đọc sách 20 phút" required/><label className="block space-y-1 text-sm">Biểu tượng<Input name="icon" defaultValue="🌱"/></label><Select name="targetDaysPerWeek" aria-label="Mục tiêu mỗi tuần"><option value="7">7 ngày mỗi tuần</option><option value="5">5 ngày mỗi tuần</option><option value="3">3 ngày mỗi tuần</option><option value="1">1 ngày mỗi tuần</option></Select><Button type="submit" className="w-full">Tạo thói quen</Button></form></Modal>
    <Modal open={archiveModal} onClose={() => setArchiveModal(false)} title="Lưu trữ thói quen"><p className="mb-4 text-sm text-on-surface-variant">Lịch sử và chuỗi hoàn thành vẫn được giữ lại.</p><div className="max-h-80 space-y-2 overflow-y-auto">{habits.map((habit) => <div key={habit.id} className="flex items-center justify-between gap-3 rounded-xl bg-surface-low p-3"><span className="text-sm">{habit.icon} {habit.name}</span><Button variant="secondary" className="px-3 text-xs" onClick={() => void archiveHabit(habit, !habit.isArchived)}>{habit.isArchived ? "Khôi phục" : "Lưu trữ"}</Button></div>)}{!habits.length && <p className="py-6 text-center text-sm text-on-surface-variant">Chưa có thói quen.</p>}</div></Modal>
  </div>;
}
