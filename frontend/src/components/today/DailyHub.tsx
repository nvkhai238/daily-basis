"use client";
import { useCallback, useEffect, useMemo, useState } from "react";
import { Card } from "@/components/ui/Card";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { ProgressBar } from "@/components/ui/ProgressBar";
import { Icon } from "@/components/ui/Icon";
import { LinkedAgenda } from "@/components/calendar/LinkedAgenda";
import { api } from "@/lib/api";
import {
  formatVND,
  formatVietnameseDate,
  getTodayISODate,
  formatTimer,
} from "@/lib/format";
import type { HubData, HubTask, HubWellness } from "@/types/hub";
import { usePomodoroStore } from "@/stores/usePomodoroStore";
import { curatedPlaylists, useMusicStore } from "@/stores/useMusicStore";
export function DailyHub() {
  const [data, setData] = useState<HubData | null>(null);
  const [error, setError] = useState("");
  const [newTitle, setNewTitle] = useState("");
  const [newTime, setNewTime] = useState("16:00");
  const [noteText, setNoteText] = useState("");
  const [noteTitle, setNoteTitle] = useState("");
  const [saved, setSaved] = useState("");
  const [mood, setMood] = useState("");
  const [sleep, setSleep] = useState("");
  const [savingWellness, setSavingWellness] = useState(false);
  const [expenseText, setExpenseText] = useState("");
  const [expenseAmount, setExpenseAmount] = useState("");
  const [category, setCategory] = useState("Ăn uống");
  const [wallet, setWallet] = useState("");
  const [taskBusy, setTaskBusy] = useState(false);
  const mode = usePomodoroStore((s) => s.mode);
  const mins = usePomodoroStore((s) => s.durationMinutes);
  const seconds = usePomodoroStore((s) => s.remainingSeconds);
  const running = usePomodoroStore((s) => s.targetEndTime !== null);
  const toggleTimer = usePomodoroStore((s) => s.toggle);
  const reset = usePomodoroStore((s) => s.reset);
  const setMode = usePomodoroStore((s) => s.setMode);
  const linkTask = usePomodoroStore((s) => s.linkTask);
  const linkedTaskId = usePomodoroStore((s) => s.linkedTaskId);
  const focus = usePomodoroStore((s) => s.focusMode);
  const toggleFocus = usePomodoroStore((s) => s.toggleFocus);
  const play = useMusicStore((s) => s.play);
  const setPlaying = useMusicStore((s) => s.setPlaying);
  const setAmbient = useMusicStore((s) => s.setAmbient);
  const rain = useMusicStore((s) => s.ambientRain);
  const noise = useMusicStore((s) => s.ambientNoise);
  const hum = useMusicStore((s) => s.ambientHum);
  const selectedPlaylist = useMusicStore((s) => (s.playing ? s.playlist : null));
  const refresh = useCallback(async () => {
    try {
      const result = await api<HubData>(`/today?date=${getTodayISODate()}`);
      setData(result);
      setError("");
      setNoteText(result.note?.content || "");
      setNoteTitle(result.note?.title || "");
      setMood(result.wellness?.mood || "");
      setSleep(
        result.wellness?.sleepHours ? String(result.wellness.sleepHours) : "",
      );
    } catch (e) {
      setError(
        e instanceof Error ? e.message : "Không tải được dữ liệu hôm nay",
      );
    }
  }, []);
  useEffect(() => {
    void refresh();
  }, [refresh]);
  useEffect(() => {
    const handle = () => void refresh();
    window.addEventListener("daily-basis-refresh", handle);
    return () => window.removeEventListener("daily-basis-refresh", handle);
  }, [refresh]);
  const patchTask = async (task: HubTask, status: string) => {
    await api(`/tasks/${task.id}`, {
      method: "PATCH",
      body: JSON.stringify({ status }),
    });
    await refresh();
  };
  const addTask = async () => {
    if (!newTitle.trim() || !data) return;
    setTaskBusy(true);
    try {
      await api("/tasks", {
        method: "POST",
        body: JSON.stringify({
          date: data.date,
          startTime: newTime,
          title: newTitle,
          category: "Học tập",
          priority: "medium",
        }),
      });
      setNewTitle("");
      await refresh();
    } finally {
      setTaskBusy(false);
    }
  };
  const saveNote = useCallback(async () => {
    if (!data) return;
    await api(`/notes/${data.date}`, {
      method: "PUT",
      body: JSON.stringify({
        title: noteTitle || "Ghi chú hôm nay",
        content: noteText,
        tags: [],
      }),
    });
    setSaved("Đã lưu");
    window.setTimeout(() => setSaved(""), 1800);
  }, [data, noteTitle, noteText]);
  useEffect(() => {
    if (!data) return;
    const t = window.setTimeout(() => {
      if (
        noteText !== (data.note?.content || "") ||
        noteTitle !== (data.note?.title || "")
      )
        void saveNote().catch(() => setSaved("Chưa lưu được"));
    }, 1100);
    return () => window.clearTimeout(t);
  }, [noteText, noteTitle, data, saveNote]);
  const saveWellness = async (patch: Partial<HubWellness>) => {
    if (!data) return;
    setSavingWellness(true);
    const next = {
      mood: mood || "Bình thường",
      waterGlasses: data.wellness?.waterGlasses || 0,
      sleepHours: sleep ? Number(sleep) : null,
      ...patch,
    };
    try {
      await api("/wellness", {
        method: "PUT",
        body: JSON.stringify({ date: data.date, ...next }),
      });
      await refresh();
    } finally {
      setSavingWellness(false);
    }
  };
  const addExpense = async () => {
    if (
      !data ||
      !expenseText.trim() ||
      Number(expenseAmount) <= 0 ||
      !data.wallets[0]
    )
      return;
    await api("/expenses", {
      method: "POST",
      body: JSON.stringify({
        walletId:
          wallet ||
          data.wallets.find((x) => x.isDefault)?.id ||
          data.wallets[0].id,
        description: expenseText,
        amount: Number(expenseAmount),
        category,
      }),
    });
    setExpenseText("");
    setExpenseAmount("");
    await refresh();
  };
  const greeting = useMemo(() => {
    const h = Number(
      new Intl.DateTimeFormat("en", {
        hour: "2-digit",
        hour12: false,
        timeZone: "Asia/Ho_Chi_Minh",
      }).format(new Date()),
    );
    return h < 11
      ? "Chào buổi sáng"
      : h < 18
        ? "Chào buổi chiều"
        : "Chào buổi tối";
  }, []);
  if (error)
    return (
      <Card>
        <p className="text-error">{error}</p>
        <Button className="mt-4" onClick={() => void refresh()}>
          Thử tải lại
        </Button>
      </Card>
    );
  if (!data)
    return (
      <div className="animate-pulse rounded-[20px] bg-surface-low p-8 text-on-surface-variant">
        Đang chuẩn bị ngày hôm nay…
      </div>
    );
  const completed = data.tasks.filter(
    (t) => t.status === "done" || t.status === "completed",
  ).length;
  const linkedTask = data.tasks.find((task) => task.id === linkedTaskId);
  return (
    <div className="space-y-6">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="text-sm font-medium text-primary">
            {formatVietnameseDate(new Date(`${data.date}T12:00:00+07:00`))}
          </p>
          <h1 className="mt-1 font-display text-4xl font-semibold sm:text-5xl">
            {greeting}, {data.user.displayName}
          </h1>
          <p className="mt-2 text-on-surface-variant">
            {data.tasks.length - completed} việc còn lại ·{" "}
            {data.habits.filter((h) => !h.completed).length} thói quen ·{" "}
            {data.pomodoroStats.completedSessions} phiên tập trung
          </p>
        </div>
        <div className="rounded-full bg-primary/10 px-4 py-2 text-sm text-primary">
          Một nhịp nhỏ cũng là tiến bước
        </div>
      </header>
      <div className="grid gap-5 lg:grid-cols-12">
        <Card
          className={`lg:col-span-4 transition-opacity ${focus ? "opacity-40" : ""}`}
        >
          <div className="flex items-start justify-between">
            <div>
              <p className="text-sm text-on-surface-variant">
                Âm lịch · {data.lunar.solarTerm}
              </p>
              <p className="mt-1 font-display text-3xl">
                {data.lunar.day}/{data.lunar.month} âm lịch
              </p>
            </div>
            <Icon name="dark_mode" className="text-3xl text-secondary" />
          </div>
          <p className="mt-2 text-sm">
            {data.lunar.canChiDay} · {data.lunar.canChiYear}
          </p>
          <span className="mt-3 inline-block rounded-full bg-secondary/10 px-3 py-1 text-sm text-secondary">
            {data.lunar.isHoangDao ? "Ngày hoàng đạo" : "Ngày hắc đạo"}
          </span>
          <p className="mt-4 text-sm text-on-surface-variant">
            Giờ tốt: {data.lunar.hoangDaoHours.slice(0, 3).join(" · ")}
          </p>
          {data.lunarEvents.map((e) => (
            <p key={e.id} className="mt-2 text-sm font-medium text-primary">
              <Icon name="event" /> {e.title}
            </p>
          ))}
        </Card>
        <Card
          className={`lg:col-span-8 transition-opacity ${focus ? "opacity-40" : ""}`}
        >
          <div className="flex items-center justify-between">
            <div>
              <h2 className="font-display text-2xl">Lịch trình hôm nay</h2>
              <p className="mt-1 text-sm text-on-surface-variant">
                {completed}/{data.tasks.length} việc đã xong
              </p>
            </div>
            <Icon name="event_note" className="text-2xl text-primary" />
          </div>
          <ul className="mt-4 space-y-2">
            {data.tasks.map((task) => (
              <li
                key={task.id}
                className="flex items-center gap-3 rounded-2xl bg-surface-low px-3 py-2"
              >
                <input
                  aria-label={`Hoàn thành ${task.title}`}
                  type="checkbox"
                  checked={
                    task.status === "done" || task.status === "completed"
                  }
                  onChange={(e) =>
                    void patchTask(task, e.target.checked ? "done" : "todo")
                  }
                  className="h-5 w-5 accent-primary"
                />
                <span className="w-12 font-mono text-sm tabular-nums text-on-surface-variant">
                  {task.startTime}
                </span>
                <span
                  className={`min-w-0 flex-1 truncate text-sm ${task.status === "done" ? "text-on-surface-variant line-through" : ""}`}
                >
                  {task.title}
                </span>
                <span className="hidden rounded-full bg-surface-container px-3 py-1 text-xs sm:block">
                  {task.priority === "high"
                    ? "Cao"
                    : task.priority === "low"
                      ? "Thấp"
                      : "Trung bình"}
                </span>
                <Button
                  variant="ghost"
                  className="min-h-9 px-3"
                  onClick={() => linkTask(task.id)}
                  aria-label={`Gắn ${task.title} vào Pomodoro`}
                >
                  <Icon name="timer" />
                </Button>
              </li>
            ))}
          </ul>
          <div className="mt-3 flex gap-2">
            <Input
              type="time"
              aria-label="Giờ bắt đầu"
              value={newTime}
              onChange={(e) => setNewTime(e.target.value)}
              className="max-w-32 font-mono tabular-nums"
            />
            <Input
              aria-label="Tên công việc mới"
              placeholder="Thêm việc cần làm…"
              value={newTitle}
              onChange={(e) => setNewTitle(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  void addTask();
                }
              }}
            />
            <Button
              disabled={taskBusy || !newTitle.trim()}
              onClick={() => void addTask()}
            >
              <Icon name="add" />
              Thêm
            </Button>
          </div>
          <LinkedAgenda date={data.date} />
        </Card>
        <Card
          className={`lg:col-span-5 transition-opacity ${focus ? "opacity-40" : ""}`}
        >
          <h2 className="font-display text-2xl">Thói quen & sức khỏe</h2>
          <div className="mt-3 space-y-2">
            {data.habits.map((h) => (
              <button
                key={h.id}
                onClick={async () => {
                  await api(`/habits/${h.id}/toggle?date=${data.date}`, {
                    method: "POST",
                  });
                  await refresh();
                }}
                className="flex w-full items-center gap-3 rounded-2xl bg-surface-low p-3 text-left"
              >
                <span
                  className={`grid h-9 w-9 place-items-center rounded-full ${h.completed ? "bg-primary text-on-primary" : "bg-surface-container text-primary"}`}
                >
                  <Icon
                    name={h.completed ? "check" : "radio_button_unchecked"}
                  />
                </span>
                <span className="flex-1 text-sm">{h.name}</span>
                <span className="text-xs text-secondary">
                  🔥 {h.currentStreak} ngày
                </span>
              </button>
            ))}
          </div>
          <p className="mt-5 text-sm font-medium">Tâm trạng hôm nay</p>
          <div className="mt-2 flex flex-wrap gap-2">
            {["Rất tốt", "Ổn định", "Bình thường", "Mệt mỏi", "Căng thẳng"].map(
              (x) => (
                <button
                  key={x}
                  aria-pressed={mood === x}
                  onClick={() => {
                    setMood(x);
                    void saveWellness({ mood: x });
                  }}
                  className={`rounded-full px-3 py-2 text-xs ${mood === x ? "bg-primary text-on-primary" : "bg-surface-low text-on-surface-variant"}`}
                >
                  {x}
                </button>
              ),
            )}
          </div>
          <div className="mt-3 flex items-center gap-2 text-sm">
            <span className="flex-1">
              💧 {data.wellness?.waterGlasses || 0} ly nước
            </span>
            <Button
              variant="secondary"
              className="min-h-9 px-3"
              disabled={savingWellness}
              onClick={() =>
                void saveWellness({
                  waterGlasses: (data.wellness?.waterGlasses || 0) + 1,
                })
              }
            >
              +1 ly
            </Button>
            <Input
              aria-label="Số giờ ngủ"
              type="number"
              step="0.5"
              min="0"
              max="24"
              placeholder="Giờ ngủ"
              value={sleep}
              onChange={(e) => setSleep(e.target.value)}
              onBlur={() => {
                if (sleep) void saveWellness({ sleepHours: Number(sleep) });
              }}
              className="max-w-28"
            />
          </div>
        </Card>
        <Card
          className={`lg:col-span-4 transition-opacity ${focus ? "opacity-40" : ""}`}
        >
          <div className="flex items-center justify-between">
            <h2 className="font-display text-2xl">Ghi chú học tập</h2>
            <span
              aria-live="polite"
              className="text-xs text-on-surface-variant"
            >
              {saved || "Tự động lưu"}
            </span>
          </div>
          <Input
            aria-label="Tiêu đề ghi chú"
            placeholder="Tiêu đề ghi chú"
            value={noteTitle}
            onChange={(e) => setNoteTitle(e.target.value)}
            className="mt-3"
          />
          <textarea
            aria-label="Nội dung ghi chú"
            value={noteText}
            onChange={(e) => setNoteText(e.target.value)}
            placeholder="Một điều bạn muốn ghi nhớ hôm nay…"
            className="mt-2 min-h-36 w-full resize-y rounded-2xl bg-surface-low p-4 text-sm outline-none focus:ring-2 focus:ring-primary"
          />
          <div className="mt-2 flex justify-end">
            <Button variant="secondary" onClick={() => void saveNote()}>
              Lưu ngay
            </Button>
          </div>
        </Card>
        <Card className="lg:col-span-3">
          <div className="flex items-center justify-between">
            <h2 className="font-display text-2xl">Tập trung</h2>
            <button
              aria-pressed={focus}
              onClick={toggleFocus}
              className="rounded-full bg-surface-low px-3 py-2 text-xs"
            >
              Focus Mode
            </button>
          </div>
          <div className="mt-2 flex gap-2">
            {(
              [
                ["focus", 25],
                ["shortBreak", 5],
                ["longBreak", 15],
              ] as const
            ).map(([m, n]) => (
              <button
                key={m}
                aria-pressed={mode === m}
                onClick={() => setMode(m, n)}
                className={`rounded-full px-3 py-1.5 text-xs ${mode === m ? "bg-primary text-on-primary" : "bg-surface-low"}`}
              >
                {n} phút
              </button>
            ))}
          </div>
          <p className="my-4 text-center font-mono text-5xl tabular-nums">
            {formatTimer(seconds)}
          </p>
          <ProgressBar
            value={mins * 60 - seconds}
            max={mins * 60}
            label="Tiến độ phiên tập trung"
          />
          <div className="mt-4 flex justify-between">
            <Button onClick={toggleTimer}>
              <Icon name={running ? "pause" : "play_arrow"} />
              {running ? "Tạm dừng" : "Bắt đầu"}
            </Button>
            <Button variant="secondary" onClick={reset}>
              Đặt lại
            </Button>
          </div>
          <p className="mt-3 text-xs text-on-surface-variant">
            {linkedTask
              ? `Đang gắn với: ${linkedTask.title}`
              : "Chưa gắn công việc"}{" "}
            · {data.pomodoroStats.completedSessions} phiên hôm nay / mục tiêu{" "}
            {data.pomodoroStats.target}
          </p>
          <div className="mt-3 flex items-center gap-2">
            <span className="text-xs">Nhạc</span>
            <select
              aria-label="Chọn nhạc tập trung"
              value={selectedPlaylist?.youtubeId || ""}
              onChange={(e) => {
                const x = curatedPlaylists.find(
                  (p) => p.youtubeId === e.target.value,
                );
                if (x) play(x);
                else setPlaying(false);
              }}
              className="min-w-0 flex-1 rounded-full bg-surface-low px-2 py-2 text-xs"
            >
              <option value="">Tắt nhạc</option>
              {selectedPlaylist &&
                !curatedPlaylists.some(
                  (p) => p.youtubeId === selectedPlaylist.youtubeId,
                ) && (
                  <option value={selectedPlaylist.youtubeId}>
                    {selectedPlaylist.title}
                  </option>
                )}
              {curatedPlaylists.map((p) => (
                <option key={p.youtubeId} value={p.youtubeId}>
                  {p.title}
                </option>
              ))}
            </select>
          </div>
          <details className="mt-3">
            <summary className="cursor-pointer text-xs text-on-surface-variant">
              Âm thanh nền
            </summary>
            <div className="mt-2 grid gap-2 text-xs sm:grid-cols-3">
              {(
                [
                  ["Tiếng mưa", "ambientRain", rain],
                  ["Tiếng ồn nâu", "ambientNoise", noise],
                  ["Âm nền dịu", "ambientHum", hum],
                ] as const
              ).map(([label, key, value]) => (
                <label key={key} className="flex items-center gap-2">
                  {label}
                  <input
                    aria-label={label}
                    type="range"
                    min="0"
                    max="100"
                    value={value}
                    onChange={(e) => setAmbient(key, Number(e.target.value))}
                    className="min-w-0 flex-1 accent-primary"
                  />
                </label>
              ))}
            </div>
          </details>
        </Card>
        <Card
          className={`lg:col-span-12 transition-opacity ${focus ? "opacity-40" : ""}`}
        >
          <div className="flex items-center justify-between">
            <div>
              <h2 className="font-display text-2xl">Chi tiêu hôm nay</h2>
              <p className="mt-1 text-sm text-on-surface-variant">
                Hạn mức {formatVND(data.dailyExpenseLimit)}
              </p>
            </div>
            <p className="font-mono text-2xl tabular-nums">
              {formatVND(data.dailyExpenseTotal)}
            </p>
          </div>
          <div className="mt-3">
            <ProgressBar
              value={data.dailyExpenseTotal}
              max={data.dailyExpenseLimit}
              label="Tỷ lệ chi tiêu trong hạn mức"
            />
          </div>
          <div className="mt-4 grid gap-5 lg:grid-cols-2">
            <div className="space-y-2">
              {data.expenses.slice(0, 4).map((e) => (
                <div
                  key={e.id}
                  className="flex justify-between rounded-xl bg-surface-low px-3 py-2 text-sm"
                >
                  <span>
                    {e.description}{" "}
                    <span className="text-xs text-on-surface-variant">
                      · {e.category}
                    </span>
                  </span>
                  <span className="font-mono tabular-nums">
                    {formatVND(e.amount)}
                  </span>
                </div>
              ))}
              {data.expenses.length === 0 && (
                <p className="text-sm text-on-surface-variant">
                  Hôm nay chưa có khoản chi nào.
                </p>
              )}
              {data.wallets.length > 0 && (
                <div className="text-xs text-on-surface-variant">
                  {data.wallets.map((w) => (
                    <span key={w.id} className="mr-3">
                      {w.name}: {formatVND(w.balance)}
                    </span>
                  ))}
                </div>
              )}
            </div>
            <div className="space-y-2">
              <div className="flex gap-2">
                <Input
                  aria-label="Mô tả khoản chi"
                  placeholder="Tên khoản chi…"
                  value={expenseText}
                  onChange={(e) => setExpenseText(e.target.value)}
                />
                <Input
                  aria-label="Số tiền khoản chi"
                  type="number"
                  min="1"
                  placeholder="Số tiền"
                  value={expenseAmount}
                  onChange={(e) => setExpenseAmount(e.target.value)}
                  className="max-w-36 font-mono tabular-nums"
                />
              </div>
              <div className="flex flex-wrap items-center gap-2">
                <select
                  aria-label="Chọn ví"
                  value={wallet}
                  onChange={(e) => setWallet(e.target.value)}
                  className="rounded-full bg-surface-low px-3 py-2 text-xs"
                >
                  {data.wallets.map((w) => (
                    <option key={w.id} value={w.id}>
                      {w.name}
                    </option>
                  ))}
                </select>
                {["Ăn uống", "Di chuyển", "Học tập"].map((c) => (
                  <button
                    key={c}
                    aria-pressed={category === c}
                    onClick={() => setCategory(c)}
                    className={`rounded-full px-3 py-2 text-xs ${category === c ? "bg-primary text-on-primary" : "bg-surface-low"}`}
                  >
                    {c}
                  </button>
                ))}
                <Button
                  className="ml-auto"
                  onClick={() => void addExpense()}
                  disabled={!expenseText.trim() || Number(expenseAmount) <= 0}
                >
                  Thêm
                </Button>
              </div>
            </div>
          </div>
        </Card>
      </div>
    </div>
  );
}
