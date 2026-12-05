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
    const makeNoise = (level: number, filterType: BiquadFilterType, frequency: number, output: number) => {
      if (level <= 0) return;
      const buffer = context.createBuffer(
        1,
        context.sampleRate * 2,
        context.sampleRate,
      );
      const data = buffer.getChannelData(0);
      for (let i = 0; i < data.length; i++)
        data[i] = (Math.random() * 2 - 1) * (level / 100);
      const source = context.createBufferSource();
      source.buffer = buffer;
      source.loop = true;
      const filter = context.createBiquadFilter();
      filter.type = filterType;
      filter.frequency.value = frequency;
      const gain = context.createGain();
      gain.gain.value = output;
      source.connect(filter);
      filter.connect(gain);
      gain.connect(master);
      source.start();
      nodes.push(source, filter, gain);
    };
    makeNoise(rain, "lowpass", 900, 0.22);
    makeNoise(noise, "bandpass", 1200, 0.16);
    makeNoise(hum, "lowpass", 180, 0.24);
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
