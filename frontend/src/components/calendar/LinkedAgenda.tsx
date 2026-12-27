"use client";

import Link from "next/link";
import { useEffect, useState } from "react";
import { Icon } from "@/components/ui/Icon";
import { api } from "@/lib/api";
import { formatVND } from "@/lib/format";
import type { Agenda } from "@/types/agenda";

const row = "flex items-center gap-3 rounded-2xl bg-surface-low px-3 py-2 text-sm";

/** Read-only items of one day coming from linked calendars and the finance module. */
export function LinkedAgenda({ date }: { date: string }) {
  const [agenda, setAgenda] = useState<Agenda | null>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let current = true;
    setFailed(false);
    api<Agenda>(`/agenda?date=${date}`).then((result) => { if (current) setAgenda(result); }).catch(() => { if (current) setFailed(true); });
    return () => { current = false; };
  }, [date]);
  if (failed) return <p role="alert" className="mt-3 text-sm text-error">Chưa tải được lịch đã liên kết.</p>;
  if (agenda?.date !== date || !(agenda.events.length + agenda.bills.length + agenda.goals.length)) return null;
  return <div className="mt-4 border-t border-outline-variant/30 pt-4"><h3 className="mb-2 text-sm font-semibold">Từ lịch và tài chính đã liên kết</h3><ul className="space-y-2">
    {agenda.events.map((event) => <li key={event.id} className={row}><Icon name="event" className="text-secondary" /><span className="shrink-0 font-mono text-xs tabular-nums text-on-surface-variant">{event.startTime ? `${event.startTime}${event.endTime ? `–${event.endTime}` : ""}` : event.endTime ? `đến ${event.endTime}` : "Cả ngày"}</span><span className="min-w-0 flex-1"><span className="block break-words">{event.title || "Bận"}</span><span className="block truncate text-xs text-on-surface-variant">{event.feedName}{event.location ? ` · ${event.location}` : ""}</span></span></li>)}
    {agenda.bills.map((bill) => <li key={bill.id}><Link href="/expenses" className={`${row} hover:bg-surface-variant`}><Icon name="receipt_long" className="text-secondary" /><span className="min-w-0 flex-1"><span className="block break-words">{bill.description}</span><span className="block text-xs text-on-surface-variant">{bill.dueDate < agenda.date ? "Đã quá hạn" : "Đến hạn"}</span></span><span className="font-mono text-xs tabular-nums">{bill.type === "income" ? "+" : "−"}{formatVND(bill.amount)}</span></Link></li>)}
    {agenda.goals.map((goal) => <li key={goal.id} className={row}><Icon name="savings" className="text-secondary" /><span>Hạn mục tiêu tiết kiệm: {goal.name}</span></li>)}
  </ul></div>;
}
