'use client';

import { useState } from 'react';
import { Chip } from './Chip';

export interface TabItem { id: string; label: string; content?: React.ReactNode }
export function Tabs({ items, defaultValue, onChange }: { items: TabItem[]; defaultValue?: string; onChange?: (id: string) => void }) {
  const [selected, setSelected] = useState(defaultValue ?? items[0]?.id ?? '');
  const active = items.find((item) => item.id === selected);
  return <div>
    <div role="tablist" aria-label="Các mục" className="flex w-fit max-w-full gap-1 overflow-x-auto rounded-full bg-surface-low p-1">
      {items.map((item) => <Chip key={item.id} role="tab" aria-selected={selected === item.id} active={selected === item.id} onClick={() => { setSelected(item.id); onChange?.(item.id); }}>{item.label}</Chip>)}
    </div>
    {active?.content && <div role="tabpanel" className="pt-4">{active.content}</div>}
  </div>;
}
