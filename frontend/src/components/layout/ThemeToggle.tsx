'use client';

import { useEffect, useState } from 'react';
import { Button } from '@/components/ui/Button';
import { Icon } from '@/components/ui/Icon';
export function ThemeToggle() {
  const [dark, setDark] = useState(false);
  useEffect(() => { const value = localStorage.getItem('daily-basis-theme') === 'dark'; setDark(value); document.documentElement.classList.toggle('dark', value); }, []);
  function toggle() { const next = !dark; setDark(next); document.documentElement.classList.toggle('dark', next); localStorage.setItem('daily-basis-theme', next ? 'dark' : 'light'); }
  return <Button variant="icon" aria-label={dark ? 'Bật giao diện sáng' : 'Bật giao diện tối'} onClick={toggle}><Icon name={dark ? 'light_mode' : 'dark_mode'} /></Button>;
}
