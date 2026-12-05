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
  const playlist = useMusicStore((s) => s.playlist);
  const playing = useMusicStore((s) => s.playing);
  const volume = useMusicStore((s) => s.volume);
  const player = useRef<YtPlayer | null>(null);
  const playlistRef = useRef(playlist);
  const playingRef = useRef(playing);
  const volumeRef = useRef(volume);
  playlistRef.current = playlist;
  playingRef.current = playing;
  volumeRef.current = volume;
  useEffect(() => {
    const start = () => {
      if (!window.YT?.Player || player.current) return;
      player.current = new window.YT.Player("daily-basis-youtube", {
        width: "1",
        height: "1",
        videoId: playlistRef.current?.youtubeId,
        playerVars: { autoplay: 0, playsinline: 1 },
        events: {
          onReady: (event: { target: YtPlayer }) => {
            event.target.setVolume(volumeRef.current);
            if (playingRef.current) event.target.playVideo();
            if (playlistRef.current)
              event.target.loadVideoById(playlistRef.current.youtubeId);
          },
          onStateChange: (event: { data: number }) => {
            if (event.data === window.YT?.PlayerState.PLAYING) {
              useMusicStore.getState().setPlaying(true);
            } else if (event.data === 0 || event.data === 2) {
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
    return () => {
      window.onYouTubeIframeAPIReady = undefined;
    };
  }, []);
  useEffect(() => {
    if (playlist) player.current?.loadVideoById(playlist.youtubeId);
  }, [playlist]);
  useEffect(() => {
    if (!player.current) return;
    if (playing) player.current.playVideo();
    else player.current.pauseVideo();
  }, [playing]);
  useEffect(() => {
    player.current?.setVolume(volume);
  }, [volume]);
  return (
    <div
      id="daily-basis-youtube"
      className="fixed -left-[2px] -top-[2px] h-px w-px overflow-hidden"
      aria-hidden="true"
    />
  );
}
