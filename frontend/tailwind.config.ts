import type { Config } from 'tailwindcss';

const config: Config = {
  content: ['./src/**/*.{js,ts,jsx,tsx,mdx}'],
  darkMode: 'class',
  theme: { extend: {
    colors: {
      primary: 'var(--color-primary)', 'on-primary': 'var(--color-on-primary)', secondary: 'var(--color-secondary)',
      surface: 'var(--color-surface)', 'surface-lowest': 'var(--color-surface-lowest)', 'surface-low': 'var(--color-surface-low)',
      'surface-container': 'var(--color-surface-container)', 'surface-variant': 'var(--color-surface-variant)',
      'on-surface': 'var(--color-on-surface)', 'on-surface-variant': 'var(--color-on-surface-variant)',
      outline: 'var(--color-outline)', success: 'var(--color-success)', warning: 'var(--color-warning)', error: 'var(--color-error)',
    },
    boxShadow: { card: 'var(--shadow-card)' },
    fontFamily: {
      display: ['var(--font-display)', 'Lora', 'Georgia', 'serif'],
      sans: ['var(--font-sans)', 'Be Vietnam Pro', 'system-ui', 'sans-serif'],
      mono: ['var(--font-mono)', 'JetBrains Mono', 'ui-monospace', 'monospace'],
    },
  } },
  plugins: [],
};
export default config;
