import { formatVND } from "./format";
import type { Agenda } from "@/types/agenda";

const LEAD_KEY = "daily-basis-reminder-lead";

export interface Reminder { key: string; title: string; body: string }

/** Minutes of advance notice on this device, or 0 when reminders are off. */
export function getReminderLead(): number {
  return Number(localStorage.getItem(LEAD_KEY)) || 0;
}
export function setReminderLead(minutes: number) {
  localStorage.setItem(LEAD_KEY, String(minutes));
}

const minuteOf = (time: string) => Number(time.slice(0, 2)) * 60 + Number(time.slice(3, 5));

/** Reminders to show at `now` (HH:mm). Keys start with the item's date so old ones can be forgotten. */
export function dueReminders(today: Agenda, tomorrow: Agenda, now: string, lead: number): Reminder[] {
  const reminders: Reminder[] = [];
  for (const [agenda, offset] of [[today, 0], [tomorrow, 24 * 60]] as const) {
    for (const item of [...agenda.tasks, ...agenda.events]) {
      if (!item.startTime) continue;
      const wait = minuteOf(item.startTime) + offset - minuteOf(now);
      if (wait >= 0 && wait <= lead)
        reminders.push({ key: `${agenda.date}:${item.id}:${item.startTime}`, title: item.title, body: wait ? `Bắt đầu lúc ${item.startTime}, còn ${wait} phút` : "Bắt đầu bây giờ" });
    }
    const when = offset ? "Ngày mai" : "Hôm nay";
    for (const bill of agenda.bills)
      reminders.push({ key: `${agenda.date}:${offset}:${bill.id}`, title: bill.description, body: `${bill.dueDate < agenda.date ? "Đã quá hạn" : `${when} đến hạn`}: ${formatVND(bill.amount)}` });
    for (const event of agenda.lunarEvents)
      reminders.push({ key: `${agenda.date}:${offset}:${event.id}`, title: event.title, body: `${when}, theo lịch âm` });
  }
  return reminders;
}
