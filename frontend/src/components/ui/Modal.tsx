'use client';

import { useEffect, useRef, type ReactNode } from 'react';

export function Modal({ open, onClose, title, children }: { open: boolean; onClose: () => void; title: string; children: ReactNode }) {
  const dialogRef = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    if (open && !dialog.open) dialog.showModal();
    if (!open && dialog.open) dialog.close();
  }, [open]);
  return <dialog ref={dialogRef} aria-labelledby="modal-title" onCancel={(event) => { event.preventDefault(); onClose(); }} onClose={onClose} className="m-auto w-[min(92vw,560px)] rounded-[24px] border-0 bg-surface-lowest p-0 text-on-surface shadow-card backdrop:bg-on-surface/30 backdrop:backdrop-blur-sm">
    <div className="p-6"><div className="mb-5 flex items-center justify-between"><h2 id="modal-title" className="font-display text-2xl">{title}</h2><button type="button" onClick={onClose} aria-label="Đóng hộp thoại" className="rounded-full p-2 hover:bg-surface-low">✕</button></div>{children}</div>
  </dialog>;
}
