"use client";
import { create } from "zustand";
import focusTracks from "@/data/focusTracks.json";
export type Playlist = {
  id?: string;
  title: string;
  channel: string;
  youtubeId: string;
  durationLabel: string;
  icon: string;
  /** Audio file served by the app; tracks without it play through YouTube. */
  src?: string;
};
type State = {
  playing: boolean;
  playlist: Playlist | null;
  volume: number;
  ambientRain: number;
  ambientNoise: number;
  ambientHum: number;
  setPlaying: (playing: boolean) => void;
  play: (playlist: Playlist) => void;
  setVolume: (volume: number) => void;
  setAmbient: (
    key: "ambientRain" | "ambientNoise" | "ambientHum",
    value: number,
  ) => void;
};
export const localTracks: Playlist[] = focusTracks;
export const curatedPlaylists: Playlist[] = [
  ...localTracks,
  {
    title: "Tiếng mưa dịu nhẹ",
    channel: "Daily Basis",
    youtubeId: "mPZkdNFkNps",
    durationLabel: "10 giờ",
    icon: "rainy",
  },
  {
    title: "Lo-fi tập trung",
    channel: "Daily Basis",
    youtubeId: "lTRiuFIWV54",
    durationLabel: "1 giờ",
    icon: "headphones",
  },
];
export const useMusicStore = create<State>((set) => ({
  playing: false,
  playlist: null,
  volume: 50,
  ambientRain: 0,
  ambientNoise: 0,
  ambientHum: 0,
  setPlaying: (playing) => set({ playing }),
  play: (playlist) => set({ playlist, playing: true }),
  setVolume: (volume) => set({ volume }),
  setAmbient: (key, value) => set({ [key]: value }),
}));
