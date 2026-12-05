"use client";
import { create } from "zustand";
import { persist } from "zustand/middleware";
import { api } from "@/lib/api";
import { getTodayISODate } from "@/lib/format";
type Mode = "focus" | "shortBreak" | "longBreak";
type State = {
  mode: Mode;
  durationMinutes: number;
  targetEndTime: number | null;
  pausedSeconds: number;
  linkedTaskId: string | null;
  linkedSubjectId: string | null;
  focusTag: string;
  focusMode: boolean;
  remainingSeconds: number;
  setMode: (mode: Mode, minutes: number) => void;
  toggle: () => void;
  reset: () => void;
  tick: () => void;
  linkTask: (id: string | null) => void;
  linkSubject: (id: string | null) => void;
  setFocusTag: (tag: string) => void;
  toggleFocus: () => void;
};
export const usePomodoroStore = create<State>()(
  persist(
    (set, get) => ({
      mode: "focus",
      durationMinutes: 25,
      targetEndTime: null,
      pausedSeconds: 1500,
      linkedTaskId: null,
      linkedSubjectId: null,
      focusTag: "",
      focusMode: false,
      remainingSeconds: 1500,
      setMode: (mode, minutes) =>
        set({
          mode,
          durationMinutes: minutes,
          targetEndTime: null,
          pausedSeconds: minutes * 60,
          remainingSeconds: minutes * 60,
        }),
      toggle: () => {
        const s = get();
        if (s.targetEndTime) {
          const remain = Math.max(
            0,
            Math.ceil((s.targetEndTime - Date.now()) / 1000),
          );
          set({
            targetEndTime: null,
            pausedSeconds: remain,
            remainingSeconds: remain,
          });
          return;
        }
        const secs = s.pausedSeconds || s.durationMinutes * 60;
        set({
          targetEndTime: Date.now() + secs * 1000,
          remainingSeconds: secs,
        });
      },
      reset: () => {
        const seconds = get().durationMinutes * 60;
        set({
          targetEndTime: null,
          pausedSeconds: seconds,
          remainingSeconds: seconds,
        });
      },
      tick: () => {
        const s = get();
        if (!s.targetEndTime) return;
        const remain = Math.max(
          0,
          Math.ceil((s.targetEndTime - Date.now()) / 1000),
        );
        set({ remainingSeconds: remain });
        if (remain === 0) {
          set({ targetEndTime: null, pausedSeconds: 0 });
          if (s.mode === "focus") {
            void api("/pomodoro", {
              method: "POST",
              body: JSON.stringify({
                date: getTodayISODate(),
                mode: "focus",
                durationMinutes: s.durationMinutes,
                taskId: s.linkedTaskId,
                subjectId: s.linkedSubjectId,
                tag: s.focusTag || null,
              }),
            }).then(() => {
              if (typeof window !== "undefined") {
                window.dispatchEvent(new Event("daily-basis-focus-complete"));
              }
            }).catch(() => undefined);
            if (typeof window !== "undefined") {
              try {
                const ctx = new AudioContext();
                const osc = ctx.createOscillator();
                const gain = ctx.createGain();
                osc.frequency.value = 660;
                gain.gain.value = 0.08;
                osc.connect(gain);
                gain.connect(ctx.destination);
                osc.start();
                osc.stop(ctx.currentTime + 0.45);
              } catch {}
            }
          }
        }
      },
      linkTask: (id) => set({ linkedTaskId: id }),
      linkSubject: (id) => set({ linkedSubjectId: id }),
      setFocusTag: (focusTag) => set({ focusTag }),
      toggleFocus: () => set((s) => ({ focusMode: !s.focusMode })),
    }),
    {
      name: "daily-basis-pomodoro",
      partialize: (s) => ({
        mode: s.mode,
        durationMinutes: s.durationMinutes,
        targetEndTime: s.targetEndTime,
        pausedSeconds: s.pausedSeconds,
        linkedTaskId: s.linkedTaskId,
        linkedSubjectId: s.linkedSubjectId,
        focusTag: s.focusTag,
        focusMode: s.focusMode,
        remainingSeconds: s.remainingSeconds,
      }),
    },
  ),
);
