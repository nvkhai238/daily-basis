import type { ButtonHTMLAttributes } from 'react';

type ChipProps = ButtonHTMLAttributes<HTMLButtonElement> & { active?: boolean };
export function Chip({ active = false, className = '', type = 'button', ...props }: ChipProps) {
  return <button type={type} aria-pressed={active} className={`rounded-full px-4 py-2 text-sm transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary ${active ? 'bg-primary text-on-primary' : 'bg-surface-low text-on-surface-variant hover:bg-surface-variant'} ${className}`} {...props} />;
}
