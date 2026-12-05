"use client";
import { useEffect } from "react";
import { useMusicStore } from "@/stores/useMusicStore";
export function AmbientAudioEngine() {
  const rain = useMusicStore((s) => s.ambientRain);
  const noise = useMusicStore((s) => s.ambientNoise);
  const hum = useMusicStore((s) => s.ambientHum);
  useEffect(() => {
    if (!(rain || noise || hum)) return;
    const context = new AudioContext();
    const master = context.createGain();
    master.gain.value = 0.12;
    master.connect(context.destination);
    const nodes: AudioNode[] = [];
    if (hum) {
      const oscillator = context.createOscillator();
      const gain = context.createGain();
      oscillator.frequency.value = 110;
      gain.gain.value = (hum / 100) * 0.06;
      oscillator.connect(gain);
      gain.connect(master);
      oscillator.start();
      nodes.push(oscillator, gain);
    }
    if (noise || rain) {
      const buffer = context.createBuffer(
        1,
        context.sampleRate * 2,
        context.sampleRate,
      );
      const data = buffer.getChannelData(0);
      const level = Math.max(noise, rain) / 100;
      for (let i = 0; i < data.length; i++)
        data[i] = (Math.random() * 2 - 1) * level;
      const source = context.createBufferSource();
      source.buffer = buffer;
      source.loop = true;
      const filter = context.createBiquadFilter();
      filter.type = "lowpass";
      filter.frequency.value = rain ? 900 : 1800;
      const gain = context.createGain();
      gain.gain.value = 0.15 + (rain / 100) * 0.1;
      source.connect(filter);
      filter.connect(gain);
      gain.connect(master);
      source.start();
      nodes.push(source, filter, gain);
    }
    return () => {
      nodes.forEach((node) => {
        try {
          if (
            node instanceof OscillatorNode ||
            node instanceof AudioBufferSourceNode
          )
            node.stop();
        } catch {}
      });
      void context.close();
    };
  }, [rain, noise, hum]);
  return null;
}
