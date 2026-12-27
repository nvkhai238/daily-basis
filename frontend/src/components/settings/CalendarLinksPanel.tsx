"use client";

import { useCallback, useEffect, useState, type FormEvent } from "react";
import { Button } from "@/components/ui/Button";
import { Icon } from "@/components/ui/Icon";
import { Input } from "@/components/ui/Input";
import { api } from "@/lib/api";

type Feed = { id: string; name: string; lastSyncedAt: string | null; lastError: string | null; eventCount: number };
const formatTime = (value: string) => new Intl.DateTimeFormat("vi-VN", { timeZone: "Asia/Ho_Chi_Minh", dateStyle: "short", timeStyle: "short" }).format(new Date(value));

export function CalendarLinksPanel({ className }: { className: string }) {
  const [feeds, setFeeds] = useState<Feed[]>([]);
  const [shared, setShared] = useState(false);
  const [shareUrl, setShareUrl] = useState("");
  const [copied, setCopied] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");

  const load = useCallback(async () => {
    const [list, share] = await Promise.all([api<{ feeds: Feed[] }>("/calendar/feeds"), api<{ enabled: boolean }>("/calendar/share")]);
    setFeeds(list.feeds); setShared(share.enabled);
  }, []);
  /** Runs an action, then reloads even on failure because a failed sync records its reason. */
  const run = useCallback(async (action?: () => Promise<unknown>) => {
    setBusy(true); setError("");
    const fail = (caught: unknown) => setError(caught instanceof Error ? caught.message : "Chưa thực hiện được. Vui lòng thử lại.");
    try { await action?.(); } catch (caught) { fail(caught); }
    try { await load(); } catch (caught) { fail(caught); }
    setBusy(false);
  }, [load]);
  useEffect(() => { void run(); }, [run]);

  function addFeed(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const element = event.currentTarget;
    const form = new FormData(element);
    void run(async () => {
      await api("/calendar/feeds", { method: "POST", body: JSON.stringify({ name: form.get("name"), url: form.get("url") }) });
      element.reset();
    });
  }
  function createShare() {
    if (shared && !window.confirm("Tạo liên kết mới sẽ làm liên kết cũ ngừng hoạt động. Tiếp tục?")) return;
    void run(async () => {
      const { path } = await api<{ path: string }>("/calendar/share", { method: "POST" });
      setShareUrl(`${window.location.origin}${path}`); setCopied(false);
    });
  }

  return <section id="lien-ket-lich" className={`${className} scroll-mt-24`}><div className="mb-5 flex items-center gap-3"><span className="grid h-10 w-10 place-items-center rounded-2xl bg-primary/10 text-primary"><Icon name="calendar_month" /></span><div><h2 className="font-semibold">Liên kết lịch</h2><p className="text-sm text-on-surface-variant">Kết nối Google Calendar, Apple Calendar hoặc Outlook bằng địa chỉ iCal.</p></div></div>
    {error && <p role="alert" className="mb-4 text-sm text-error">{error}</p>}
    <h3 className="text-sm font-semibold">Xem lịch khác trong Daily Basis</h3>
    <p className="mt-1 text-xs text-on-surface-variant">Trong Google Calendar trên máy tính: Cài đặt lịch, mục Tích hợp lịch, sao chép “Địa chỉ bí mật ở định dạng iCal”. Lịch tự cập nhật mỗi 30 phút và chỉ để xem.</p>
    <ul className="mt-3 space-y-2">{feeds.map((feed) => <li key={feed.id} className="flex flex-wrap items-center gap-3 rounded-2xl bg-surface-low p-3"><span className="min-w-0 flex-1"><span className="block break-words text-sm font-medium">{feed.name}</span><span className={`block text-xs ${feed.lastError ? "text-error" : "text-on-surface-variant"}`}>{feed.lastError ?? `${feed.eventCount} sự kiện${feed.lastSyncedAt ? ` · cập nhật ${formatTime(feed.lastSyncedAt)}` : ""}`}</span></span>
      <Button variant="ghost" disabled={busy} onClick={() => void run(() => api(`/calendar/feeds/${feed.id}/sync`, { method: "POST" }))}>Cập nhật</Button>
      <Button variant="ghost" disabled={busy} aria-label={`Gỡ ${feed.name}`} onClick={() => { if (window.confirm(`Gỡ lịch “${feed.name}” khỏi Daily Basis?`)) void run(() => api(`/calendar/feeds/${feed.id}`, { method: "DELETE" })); }}>Gỡ</Button></li>)}</ul>
    <form onSubmit={addFeed} className="mt-3 grid gap-2 sm:grid-cols-[1fr_2fr_auto]"><Input name="name" aria-label="Tên lịch" placeholder="Tên, ví dụ: Công việc" maxLength={80} required /><Input name="url" aria-label="Địa chỉ iCal" placeholder="https://… hoặc webcal://…" autoComplete="off" required /><Button type="submit" disabled={busy}>{busy ? "Đang xử lý…" : "Liên kết"}</Button></form>
    <div className="mt-6 border-t border-outline-variant/30 pt-5"><h3 className="text-sm font-semibold">Xem Daily Basis trong ứng dụng lịch khác</h3>
      <p className="mt-1 text-xs text-on-surface-variant">Gồm lịch trình, hóa đơn đến hạn và sự kiện âm lịch. Ai có liên kết đều xem được, nên hãy giữ kín. Google và Outlook chỉ đọc được khi Daily Basis chạy trên một tên miền công khai.</p>
      {shareUrl && <div className="mt-3 flex flex-wrap gap-2"><Input readOnly aria-label="Liên kết lịch Daily Basis" value={shareUrl} onFocus={(event) => event.target.select()} className="min-w-0 flex-1 basis-60 font-mono text-xs" /><Button variant="secondary" onClick={() => void navigator.clipboard.writeText(shareUrl).then(() => setCopied(true), () => setError("Chưa sao chép được. Hãy chọn và sao chép thủ công."))}>{copied ? "Đã sao chép" : "Sao chép"}</Button><p className="w-full text-xs text-on-surface-variant">Liên kết chỉ hiện một lần, hãy lưu lại ngay.</p></div>}
      <div className="mt-3 flex flex-wrap gap-2"><Button variant="secondary" disabled={busy} onClick={createShare}>{shared ? "Tạo liên kết mới" : "Tạo liên kết"}</Button>{shared && <Button variant="ghost" disabled={busy} onClick={() => void run(async () => { await api("/calendar/share", { method: "DELETE" }); setShareUrl(""); })}>Tắt chia sẻ</Button>}</div>
    </div>
  </section>;
}
