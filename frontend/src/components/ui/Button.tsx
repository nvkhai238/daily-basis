import type { ButtonHTMLAttributes } from 'react';

type Variant = 'primary' | 'secondary' | 'ghost' | 'danger' | 'icon';
type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant };
const variants: Record<Variant, string> = {
  primary: 'bg-primary text-on-primary hover:opacity-90',
  secondary: 'bg-surface-low text-on-surface hover:bg-surface-variant',
  ghost: 'bg-transparent text-on-surface-variant hover:bg-surface-low',
  danger: 'bg-error text-white hover:opacity-90',
  icon: 'h-11 w-11 bg-surface-low text-on-surface hover:bg-surface-variant',
};
export function Button({ variant = 'primary', className = '', type = 'button', ...props }: ButtonProps) {
  return <button type={type} className={`inline-flex min-h-11 items-center justify-center gap-2 rounded-full px-5 font-medium transition-all duration-150 active:scale-[0.98] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary focus-visible:ring-offset-2 ${variants[variant]} ${className}`} {...props} />;
}
