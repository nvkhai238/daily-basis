import type { InputHTMLAttributes } from 'react';
export function Input({ className = '', ...props }: InputHTMLAttributes<HTMLInputElement>) {
  return <input className={`min-h-12 w-full rounded-[14px] border-0 bg-surface-low px-4 text-on-surface placeholder:text-on-surface-variant/70 focus:bg-surface-lowest focus:outline-none focus:ring-2 focus:ring-primary ${className}`} {...props} />;
}
