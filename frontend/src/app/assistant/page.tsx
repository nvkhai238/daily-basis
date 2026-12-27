"use client";

import { useEffect, useState, type FormEvent } from "react";
import { useRouter } from "next/navigation";
import { api } from "@/lib/api";
import { localTracks, useMusicStore } from "@/stores/useMusicStore";
import { Button } from "@/components/ui/Button";
import { Card } from "@/components/ui/Card";
import { Icon } from "@/components/ui/Icon";
import type { Playlist } from "@/stores/useMusicStore";

type Message = { id: string; role: "user" | "assistant"; content: string; actions: Action[]; createdAt: string };
type Action = { type: string; label: string; path?: string; youtubeId?: string; title?: string; channel?: string; durationLabel?: string; icon?: string };
type Review = { id: string; weekStart: string; weekEnd: string; summaryMarkdown: string; metrics: Record<string, number> };
const prompts = ["Tóm tắt hôm nay", "Gợi ý giờ học tốt", "Bật nhạc tập trung"];
const cardClass = "rounded-[20px] bg-surface-lowest p-5 shadow-card sm:p-6";

function youtubeId(value: string) {
  const match = value.match(/(?:youtu\.be\/|youtube\.com\/(?:watch\?v=|embed\/|live\/))([\w-]{6,})/);
  return match?.[1] ?? (/^[\w-]{6,32}$/.test(value) ? value : "");
}

export default function AssistantPage() {
  const router = useRouter();
  const [messages, setMessages] = useState<Message[]>([]);
  const [text, setText] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const [reviews, setReviews] = useState<Review[]>([]);
  const [reviewBusy, setReviewBusy] = useState(false);
  const [playlists, setPlaylists] = useState<(Playlist & { id?: string })[]>([]);
  const [playlistTitle, setPlaylistTitle] = useState("");
  const [playlistUrl, setPlaylistUrl] = useState("");
  const [searchQuery, setSearchQuery] = useState("");
  const current = useMusicStore((state) => state.playlist);
  const playing = useMusicStore((state) => state.playing);
  const play = useMusicStore((state) => state.play);
  const setPlaying = useMusicStore((state) => state.setPlaying);
  const volume = useMusicStore((state) => state.volume);
  const setVolume = useMusicStore((state) => state.setVolume);
  const rain = useMusicStore((state) => state.ambientRain);
  const noise = useMusicStore((state) => state.ambientNoise);
  const hum = useMusicStore((state) => state.ambientHum);
  const setAmbient = useMusicStore((state) => state.setAmbient);
  const currentIndex = playlists.findIndex((item) => item.youtubeId === current?.youtubeId);

  async function load() {
    const [history, saved, weekly] = await Promise.all([
      api<{ messages: Message[] }>("/assistant/history"),
      api<{ playlists: (Playlist & { id: string })[] }>("/music/playlists"),
      api<{ reviews: Review[] }>("/assistant/weekly-review"),
    ]);
    setMessages(history.messages);
    setPlaylists([...localTracks, ...saved.playlists]);
    setReviews(weekly.reviews);
  }
  useEffect(() => { void load().catch(() => setError("Chưa tải được dữ liệu. Vui lòng thử lại.")); }, []);

  async function sendMessage(value = text) {
    const message = value.trim();
    if (!message || loading) return;
    setText(""); setError(""); setLoading(true);
    try {
      await api("/assistant/chat", { method: "POST", body: JSON.stringify({ message }) });
      await load();
    } catch { setError("Tin nhắn chưa gửi được. Vui lòng thử lại."); }
    finally { setLoading(false); }
  }
  async function clearHistory() {
    await api<void>("/assistant/history", { method: "DELETE" });
    setMessages([]);
  }
  async function generateReview() {
    setReviewBusy(true);
    try { const result = await api<{ review: Review }>("/assistant/weekly-review", { method: "POST" }); setReviews((old) => [result.review, ...old]); }
    catch { setError("Chưa tạo được tổng kết tuần."); }
    finally { setReviewBusy(false); }
  }
  function runAction(action: Action) {
    if (action.type === "play_music" && action.youtubeId) play({ title: action.title ?? "Nhạc tập trung", channel: action.channel ?? "YouTube", youtubeId: action.youtubeId, durationLabel: action.durationLabel ?? "", icon: action.icon ?? "headphones" });
    if (action.type === "navigate" && action.path) router.push(action.path);
  }
  async function addPlaylist(event: FormEvent) {
    event.preventDefault();
    const id = youtubeId(playlistUrl);
    if (!id || !playlistTitle.trim()) { setError("Hãy nhập tên và đường dẫn video YouTube hợp lệ."); return; }
    const result = await api<{ playlist: Playlist & { id: string } }>("/music/playlists", { method: "POST", body: JSON.stringify({ title: playlistTitle.trim(), youtubeId: id, channel: "YouTube", icon: "music_note" }) });
    setPlaylists((old) => [result.playlist, ...old]); setPlaylistTitle(""); setPlaylistUrl(""); setError("");
  }
  async function deletePlaylist(id?: string) {
    if (!id) return;
    await api<void>(`/music/playlists/${id}`, { method: "DELETE" });
    setPlaylists((old) => old.filter((item) => item.id !== id));
  }
  function submit(event: FormEvent) { event.preventDefault(); void sendMessage(); }

  return <div className="space-y-6">
    <header className="flex flex-wrap items-end justify-between gap-4">
      <div><p className="mb-2 text-sm font-medium text-primary">Không gian cá nhân</p><h1 className="font-display text-3xl font-semibold sm:text-4xl">Trợ lý &amp; Âm nhạc</h1><p className="mt-2 max-w-2xl text-sm text-on-surface-variant sm:text-base">Một người bạn hiểu lịch trình, chi tiêu, thói quen và nhịp học của bạn.</p></div>
      <span className="inline-flex items-center gap-2 rounded-full bg-surface-low px-4 py-2 text-xs font-medium text-primary"><Icon name="auto_awesome" /> Dữ liệu hôm nay đã kết nối</span>
    </header>

    <div className="grid items-start gap-6 lg:grid-cols-12">
      <section aria-labelledby="assistant-title" className={`${cardClass} flex min-h-[590px] flex-col gap-5 lg:col-span-7`}>
        <div className="flex items-center justify-between gap-3 border-b border-outline-variant/30 pb-4">
          <div className="flex items-center gap-3"><span className="grid h-10 w-10 place-items-center rounded-full bg-primary text-on-primary"><Icon name="smart_toy" /></span><div><h2 id="assistant-title" className="font-semibold">Trợ lý Daily Basis</h2><p className="text-xs text-on-surface-variant">Trả lời dựa trên dữ liệu của riêng bạn</p></div></div>
          <Button variant="secondary" className="min-h-9 px-3 text-xs" onClick={() => void clearHistory()}>Xóa hội thoại</Button>
        </div>
        <div className="flex flex-wrap gap-2">{prompts.map((prompt) => <button key={prompt} onClick={() => void sendMessage(prompt)} className="rounded-full bg-surface-low px-3.5 py-2 text-xs font-medium text-on-surface transition hover:bg-surface-variant">{prompt}</button>)}</div>
        <div className="flex flex-1 flex-col gap-4 overflow-y-auto rounded-2xl bg-surface px-3 py-4 sm:px-4" aria-live="polite">
          {messages.length === 0 && <div className="m-auto max-w-sm py-10 text-center"><span className="text-3xl text-primary"><Icon name="forum" /></span><p className="mt-3 font-medium">Mình có thể giúp gì hôm nay?</p><p className="mt-1 text-sm text-on-surface-variant">Hỏi về lịch, chi tiêu, thói quen hoặc yêu cầu ghi nhanh một việc.</p></div>}
          {messages.map((message) => <article key={message.id} className={`max-w-[90%] rounded-2xl px-4 py-3 text-sm leading-6 ${message.role === "user" ? "self-end rounded-br-md bg-primary text-on-primary" : "self-start rounded-bl-md bg-surface-lowest shadow-sm"}`}><p className="whitespace-pre-wrap">{message.content}</p>{message.actions?.length > 0 && <div className="mt-3 flex flex-wrap gap-2">{message.actions.map((action, index) => <button key={`${message.id}-${index}`} onClick={() => runAction(action)} className="rounded-full border border-primary/20 bg-primary/5 px-3 py-1.5 text-xs font-medium text-primary hover:bg-primary/10">{action.label}</button>)}</div>}</article>)}
          {loading && <p className="self-start rounded-2xl bg-surface-lowest px-4 py-3 text-sm text-on-surface-variant">Mình đang xem dữ liệu của bạn…</p>}
        </div>
        {error && <p role="alert" className="text-sm text-error">{error}</p>}
        <form onSubmit={submit} className="flex items-center gap-2 rounded-full border border-outline-variant/50 bg-surface px-2 py-2 focus-within:border-primary"><label htmlFor="assistant-message" className="sr-only">Tin nhắn cho trợ lý</label><input id="assistant-message" value={text} onChange={(event) => setText(event.target.value)} placeholder="Nhắn điều bạn đang nghĩ…" className="min-w-0 flex-1 bg-transparent px-3 text-sm outline-none" /><Button type="submit" disabled={loading || !text.trim()} className="h-10 w-10 rounded-full p-0" aria-label="Gửi tin nhắn"><Icon name="arrow_upward" /></Button></form>
      </section>

      <section aria-labelledby="player-title" className={`${cardClass} space-y-5 lg:col-span-5`}>
        <header><div className="flex items-center gap-2 text-primary"><Icon name="headphones" /><span className="text-xs font-semibold uppercase tracking-widest">Focus player</span></div><h2 id="player-title" className="mt-2 text-xl font-semibold">Nhạc tập trung</h2><p className="mt-1 text-sm text-on-surface-variant">Chọn video YouTube và điều chỉnh âm thanh theo nhịp riêng.</p></header>
        <div className="overflow-hidden rounded-2xl bg-gradient-to-br from-primary to-[#0f6e6e] p-5 text-white"><p className="text-xs text-white/70">ĐANG PHÁT</p><div className="mt-6 flex items-end justify-between gap-4"><div className="min-w-0"><p className="truncate font-display text-xl font-semibold">{current?.title ?? "Chọn một danh sách phát"}</p><p className="mt-1 text-sm text-white/70">{current?.channel ?? "Nhạc nền dịu nhẹ"}</p></div><button aria-label={playing ? "Tạm dừng nhạc" : "Phát nhạc"} onClick={() => setPlaying(!playing)} className="grid h-12 w-12 shrink-0 place-items-center rounded-full bg-white text-primary"><Icon name={playing ? "pause" : "play_arrow"} /></button></div><div className="mt-5 flex items-center gap-4"><button aria-label="Bài trước" onClick={() => { if (playlists.length) play(playlists[(currentIndex - 1 + playlists.length) % playlists.length]); }}><Icon name="skip_previous" /></button><button aria-label="Bài tiếp theo" onClick={() => { if (playlists.length) play(playlists[(currentIndex + 1 + playlists.length) % playlists.length]); }}><Icon name="skip_next" /></button><label className="ml-auto flex items-center gap-2 text-xs"><Icon name="volume_up" /><input aria-label="Âm lượng nhạc" type="range" min="0" max="100" value={volume} onChange={(event) => setVolume(Number(event.target.value))} /></label></div></div>
        <div className="space-y-3"><h3 className="text-sm font-semibold">Danh sách đã lưu</h3>{playlists.length ? playlists.map((item) => <div key={item.id ?? item.youtubeId} className="flex items-center gap-3 rounded-xl bg-surface-low p-3"><button onClick={() => play(item)} className="grid h-9 w-9 shrink-0 place-items-center rounded-full bg-surface-lowest text-primary"><Icon name={current?.youtubeId === item.youtubeId && playing ? "pause" : "play_arrow"} /></button><button onClick={() => play(item)} className="min-w-0 flex-1 text-left"><p className="truncate text-sm font-medium">{item.title}</p><p className="text-xs text-on-surface-variant">{item.channel}</p></button>{item.id && <button aria-label={`Xóa ${item.title}`} onClick={() => void deletePlaylist(item.id)} className="p-2 text-on-surface-variant hover:text-error"><Icon name="delete" /></button>}</div>) : <p className="rounded-xl bg-surface-low p-4 text-sm text-on-surface-variant">Chưa có danh sách phát đã lưu.</p>}
          <form onSubmit={(event) => void addPlaylist(event)} className="grid gap-2 sm:grid-cols-[1fr_1.3fr_auto]"><input aria-label="Tên danh sách phát" value={playlistTitle} onChange={(event) => setPlaylistTitle(event.target.value)} placeholder="Tên danh sách" className="min-w-0 rounded-xl border border-outline-variant/50 bg-surface px-3 py-2 text-sm" /><input aria-label="Đường dẫn YouTube" value={playlistUrl} onChange={(event) => setPlaylistUrl(event.target.value)} placeholder="Đường dẫn hoặc mã video" className="min-w-0 rounded-xl border border-outline-variant/50 bg-surface px-3 py-2 text-sm" /><Button type="submit" variant="secondary" className="min-h-10">Lưu</Button></form>
          <form onSubmit={(event) => { event.preventDefault(); if (searchQuery.trim()) window.open(`https://www.youtube.com/results?search_query=${encodeURIComponent(searchQuery.trim())}`, "_blank", "noopener,noreferrer"); }} className="flex gap-2"><input aria-label="Tìm nhạc trên YouTube" value={searchQuery} onChange={(event) => setSearchQuery(event.target.value)} placeholder="Tìm nhạc trên YouTube" className="min-w-0 flex-1 rounded-xl border border-outline-variant/50 bg-surface px-3 py-2 text-sm" /><Button type="submit" variant="secondary" className="min-h-10" aria-label="Tìm kiếm"><Icon name="search" /></Button></form>
        </div>
        <div className="border-t border-outline-variant/30 pt-4"><h3 className="text-sm font-semibold">Âm thanh nền</h3><p className="mb-3 mt-1 text-xs text-on-surface-variant">Trộn âm thanh nhẹ nhàng khi bạn tập trung.</p><div className="space-y-3">{[["Mưa nhẹ", "ambientRain", rain], ["Tiếng quán cà phê", "ambientNoise", noise], ["Brown noise", "ambientHum", hum]].map(([label, key, value]) => <label key={String(key)} className="grid grid-cols-[120px_1fr_34px] items-center gap-3 text-xs"><span>{label}</span><input aria-label={String(label)} type="range" min="0" max="100" value={Number(value)} onChange={(event) => setAmbient(key as "ambientRain" | "ambientNoise" | "ambientHum", Number(event.target.value))} /><span className="font-mono tabular-nums text-on-surface-variant">{value}%</span></label>)}</div></div>
      </section>
    </div>

    <Card className="overflow-hidden" aria-labelledby="weekly-review">
      <div className="flex flex-wrap items-center justify-between gap-4"><div className="flex items-center gap-3"><span className="grid h-11 w-11 place-items-center rounded-2xl bg-secondary/10 text-secondary"><Icon name="auto_awesome" /></span><div><h2 id="weekly-review" className="text-lg font-semibold">Tổng kết tuần này</h2><p className="text-sm text-on-surface-variant">Một góc nhìn nhẹ nhàng từ những gì bạn đã ghi lại.</p></div></div><Button onClick={() => void generateReview()} disabled={reviewBusy}>{reviewBusy ? "Đang tổng kết…" : "Tạo tổng kết tuần"}</Button></div>
      {reviews.length > 0 && <div className="mt-5 grid gap-4 md:grid-cols-2">{reviews.slice(0, 4).map((review) => <article key={review.id} className="rounded-2xl bg-surface-low p-5"><p className="text-xs font-medium text-primary">{review.weekStart} — {review.weekEnd}</p><div className="mt-3 whitespace-pre-wrap text-sm leading-6">{review.summaryMarkdown}</div><div className="mt-4 flex flex-wrap gap-2 text-xs text-on-surface-variant"><span className="rounded-full bg-surface-lowest px-3 py-1">{review.metrics.focusMinutes ?? 0} phút tập trung</span><span className="rounded-full bg-surface-lowest px-3 py-1">{review.metrics.taskCompletionRate ?? 0}% việc hoàn thành</span><span className="rounded-full bg-surface-lowest px-3 py-1">{review.metrics.habitCompletionRate ?? 0}% thói quen</span></div></article>)}</div>}
    </Card>
  </div>;
}
