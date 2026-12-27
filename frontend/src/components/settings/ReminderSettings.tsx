"use client";

import { useEffect, useState } from "react";
import { Icon } from "@/components/ui/Icon";
import { Select } from "@/components/ui/Select";
import { getReminderLead, setReminderLead } from "@/lib/reminders";

export function ReminderSettings({ className }: { className: string }) {
  const [lead, setLead] = useState(0);
  const [permission, setPermission] = useState<NotificationPermission | "unsupported">("default");
  useEffect(() => {
    setLead(getReminderLead());
    setPermission("Notification" in window ? Notification.permission : "unsupported");
  }, []);
  async function change(minutes: number) {
    setLead(minutes); setReminderLead(minutes);
    if (!minutes) return;
    if ("Notification" in window) setPermission(await Notification.requestPermission());
    window.dispatchEvent(new Event("daily-basis-reminders"));
  }
  return <section className={className}><div className="mb-5 flex items-center gap-3"><span className="grid h-10 w-10 place-items-center rounded-2xl bg-secondary/10 text-secondary"><Icon name="notifications" /></span><div><h2 className="font-semibold">Nhắc nhở</h2><p className="text-sm text-on-surface-variant">Lịch trình, hóa đơn đến hạn và sự kiện âm lịch. Cài đặt riêng cho thiết bị này.</p></div></div>
    <label className="block max-w-sm text-sm">Nhắc trước<Select className="mt-1" value={lead} onChange={(event) => void change(Number(event.target.value))}><option value={0}>Tắt nhắc nhở</option>{[5, 10, 15, 30, 60].map((minutes) => <option key={minutes} value={minutes}>{minutes} phút</option>)}</Select></label>
    <p className="mt-3 text-xs text-on-surface-variant">{lead > 0 && (permission === "denied" || permission === "unsupported") ? "Trình duyệt không cho gửi thông báo hệ thống, nên nhắc nhở chỉ hiện bên trong ứng dụng." : "Nhắc nhở hoạt động khi Daily Basis đang mở trong một thẻ trình duyệt."}</p>
  </section>;
}
