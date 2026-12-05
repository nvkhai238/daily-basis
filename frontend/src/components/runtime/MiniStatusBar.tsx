"use client";
import { usePomodoroStore } from "@/stores/usePomodoroStore";
import { useMusicStore } from "@/stores/useMusicStore";
import { formatTimer } from "@/lib/format";
import { Icon } from "@/components/ui/Icon";
export function MiniStatusBar() {
  const seconds = usePomodoroStore((s) => s.remainingSeconds);
  const running = usePomodoroStore((s) => s.targetEndTime !== null);
  const toggle = usePomodoroStore((s) => s.toggle);
  const music = useMusicStore((s) => s.playing);
  const track = useMusicStore((s) => s.playlist);
  const play = useMusicStore((s) => s.setPlaying);
  if (!running && !music) return null;
  return (
    <aside className="fixed bottom-20 right-4 z-40 flex items-center gap-3 rounded-full bg-primary px-4 py-3 text-on-primary shadow-card md:bottom-5">
      <span className="font-mono tabular-nums">
        {running ? formatTimer(seconds) : ""}
      </span>
      {running && (
        <button onClick={toggle} aria-label="Tạm dừng hoặc tiếp tục đồng hồ">
          <Icon
            name={
              usePomodoroStore.getState().targetEndTime ? "pause" : "play_arrow"
            }
          />
        </button>
      )}
      {music && (
        <button onClick={() => play(!music)} aria-label="Tạm dừng nhạc">
          <Icon name="music_note" />
          {track && (
            <span className="ml-1 max-w-24 truncate text-xs">
              {track.title}
            </span>
          )}
        </button>
      )}
    </aside>
  );
}
