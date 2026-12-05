type Tone = 'primary' | 'secondary' | 'warning' | 'error';
const tones: Record<Tone, string> = { primary: 'bg-primary', secondary: 'bg-secondary', warning: 'bg-warning', error: 'bg-error' };
export function ProgressBar({ value, max = 100, tone = 'primary', label }: { value: number; max?: number; tone?: Tone; label?: string }) {
  const percent = max > 0 ? Math.max(0, Math.min(100, (value / max) * 100)) : 0;
  return <div role="progressbar" aria-label={label} aria-valuemin={0} aria-valuemax={max} aria-valuenow={Math.min(max, Math.max(0, value))} className="h-2 overflow-hidden rounded-full bg-surface-low">
    <div className={`h-full rounded-full transition-[width] duration-500 ${tones[tone]}`} style={{ width: `${percent}%` }} />
  </div>;
}
