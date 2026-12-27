"use client";

import { useEffect, useState } from "react";
import { useAuth } from "@/components/auth/AuthProvider";
import { Icon } from "@/components/ui/Icon";
import { api } from "@/lib/api";
import { getTodayISODate } from "@/lib/format";
import { dueReminders, getReminderLead, type Reminder } from "@/lib/reminders";
import type { Agenda } from "@/types/agenda";

const SEEN_KEY = "daily-basis-reminders-seen";

function readSeen(): string[] {
  try { return JSON.parse(localStorage.getItem(SEEN_KEY) ?? "[]") as string[]; }
  catch { return []; }
}

export function ReminderCenter() {
  const { user } = useAuth();
  const userId = user?.id;
  const [toasts, setToasts] = useState<Reminder[]>([]);
  useEffect(() => {
    if (!userId) return;
    async function check() {
      const lead = getReminderLead();
      if (!lead) return;
      const now = new Date();
      const today = getTodayISODate(now);
      const tomorrow = getTodayISODate(new Date(now.getTime() + 86_400_000));
      const agendas = await Promise.all([today, tomorrow].map((date) => api<Agenda>(`/agenda?date=${date}`)));
      const time = new Intl.DateTimeFormat("en-GB", { timeZone: "Asia/Ho_Chi_Minh", hour: "2-digit", minute: "2-digit", hourCycle: "h23" }).format(now);
      const seen = readSeen().filter((key) => key >= today);
      const fresh = dueReminders(agendas[0], agendas[1], time, lead).filter((item) => !seen.includes(item.key));
      if (!fresh.length) return;
      localStorage.setItem(SEEN_KEY, JSON.stringify([...seen, ...fresh.map((item) => item.key)]));
      setToasts((old) => [...old, ...fresh]);
      if ("Notification" in window && Notification.permission === "granted") {
        // Chrome on Android throws here without a service worker; the toast above still shows.
        try { fresh.forEach((item) => new Notification(item.title, { body: item.body, tag: item.key })); } catch { }
      }
    }
    // A failed check is simply retried a minute later.
    const run = () => void check().catch(() => undefined);
    run();
    const timer = window.setInterval(run, 60_000);
    window.addEventListener("daily-basis-reminders", run);
    return () => { window.clearInterval(timer); window.removeEventListener("daily-basis-reminders", run); };
  }, [userId]);

  return <div role="status" aria-label="Nhắc nhở" className="fixed right-4 top-20 z-40 max-h-[70vh] w-[min(92vw,340px)] space-y-2 overflow-y-auto">
    {toasts.map((item) => <div key={item.key} className="flex items-start gap-3 rounded-[20px] bg-surface-lowest p-4 shadow-card">
      <Icon name="notifications" className="text-primary" />
      <div className="min-w-0 flex-1"><p className="break-words text-sm font-medium">{item.title}</p><p className="mt-1 text-xs text-on-surface-variant">{item.body}</p></div>
      <button aria-label={`Đóng nhắc nhở ${item.title}`} className="rounded-full px-2 text-on-surface-variant hover:bg-surface-low" onClick={() => setToasts((old) => old.filter((other) => other.key !== item.key))}>×</button>
    </div>)}
  </div>;
}
