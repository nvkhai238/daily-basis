import type { HTMLAttributes } from 'react';

type CardProps = HTMLAttributes<HTMLDivElement> & { padded?: boolean };
export function Card({ className = '', padded = true, ...props }: CardProps) {
  return <div className={`rounded-[20px] bg-surface-lowest shadow-card ${padded ? 'p-6' : ''} ${className}`} {...props} />;
}
