"use client";
import { useEffect } from "react";
import { usePomodoroStore } from "@/stores/usePomodoroStore";
export function GlobalRuntimeController() {
  const tick = usePomodoroStore((s) => s.tick);
  useEffect(() => {
    const timer = window.setInterval(tick, 1000);
    return () => window.clearInterval(timer);
  }, [tick]);
  return null;
}
