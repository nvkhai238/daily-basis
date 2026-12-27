"use client";
import { useEffect, useRef } from "react";
import { useMusicStore } from "@/stores/useMusicStore";
export function LocalAudioPlayer() {
  const src = useMusicStore((s) => s.playlist?.src);
  const playing = useMusicStore((s) => s.playing);
  const volume = useMusicStore((s) => s.volume);
  const audio = useRef<HTMLAudioElement>(null);
  useEffect(() => {
    if (audio.current) audio.current.volume = volume / 100;
  }, [volume, src]);
  useEffect(() => {
    const element = audio.current;
    if (!element) return;
    if (!playing) {
      element.pause();
      return;
    }
    element.play().catch((error: DOMException) => {
      // AbortError only means another track replaced this one while it was loading.
      if (error.name !== "AbortError") useMusicStore.getState().setPlaying(false);
    });
  }, [playing, src]);
  if (!src) return null;
  return <audio key={src} ref={audio} src={src} loop />;
}
