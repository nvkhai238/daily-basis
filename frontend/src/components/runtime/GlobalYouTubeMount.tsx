"use client";
import { useEffect, useRef } from "react";
import { useMusicStore } from "@/stores/useMusicStore";
type YtPlayer = {
  loadVideoById: (id: string) => void;
  playVideo: () => void;
  pauseVideo: () => void;
  setVolume: (volume: number) => void;
};
declare global {
  interface Window {
    YT?: {
      Player: new (id: string, options: Record<string, unknown>) => YtPlayer;
      PlayerState: { PLAYING: number };
    };
    onYouTubeIframeAPIReady?: () => void;
  }
}
export function GlobalYouTubeMount() {
  const playlist = useMusicStore((s) => (s.playlist?.src ? null : s.playlist));
  const playing = useMusicStore((s) => s.playing && !s.playlist?.src);
  const volume = useMusicStore((s) => s.volume);
  const player = useRef<YtPlayer | null>(null);
  const created = useRef(false);
  const switching = useRef(false);
  const playlistRef = useRef(playlist);
  const playingRef = useRef(playing);
  const volumeRef = useRef(volume);
  playlistRef.current = playlist;
  playingRef.current = playing;
  volumeRef.current = volume;
  useEffect(() => {
    if (!playlist) return;
    if (player.current) {
      switching.current = true;
      player.current.loadVideoById(playlist.youtubeId);
      return;
    }
    // YouTube rejects a player without a video id, so create it on the first track.
    const start = () => {
      if (!window.YT?.Player || created.current || !playlistRef.current) return;
      created.current = true;
      new window.YT.Player("daily-basis-youtube", {
        width: "100%",
        height: "100%",
        videoId: playlistRef.current.youtubeId,
        playerVars: { autoplay: 0, playsinline: 1 },
        events: {
          onReady: (event: { target: YtPlayer }) => {
            player.current = event.target;
            event.target.setVolume(volumeRef.current);
            if (playlistRef.current && playingRef.current)
              event.target.loadVideoById(playlistRef.current.youtubeId);
          },
          onStateChange: (event: { data: number }) => {
            // A local track owns the playing state while it is selected.
            if (useMusicStore.getState().playlist?.src) return;
            if (event.data === window.YT?.PlayerState.PLAYING) {
              switching.current = false;
              useMusicStore.getState().setPlaying(true);
            } else if (
              // Replacing a video first reports the old one as paused; that is not the user.
              !switching.current &&
              (event.data === 0 || event.data === 2)
            ) {
              useMusicStore.getState().setPlaying(false);
            }
          },
        },
      });
    };
    if (window.YT?.Player) start();
    else {
      window.onYouTubeIframeAPIReady = start;
      if (!document.getElementById("youtube-iframe-api")) {
        const script = document.createElement("script");
        script.id = "youtube-iframe-api";
        script.src = "https://www.youtube.com/iframe_api";
        document.body.appendChild(script);
      }
    }
  }, [playlist]);
  useEffect(() => {
    if (!player.current) return;
    if (playing) player.current.playVideo();
    else player.current.pauseVideo();
  }, [playing]);
  useEffect(() => {
    player.current?.setVolume(volume);
  }, [volume]);
  // Visible while playing so YouTube's own errors and ads can be seen and handled.
  return (
    <div
      className={`fixed bottom-20 left-4 z-40 h-[200px] w-[300px] overflow-hidden rounded-[20px] bg-black shadow-card lg:bottom-5 ${playing ? "" : "hidden"}`}
    >
      <div id="daily-basis-youtube" />
    </div>
  );
}
