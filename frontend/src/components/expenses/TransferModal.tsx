"use client";

import { useCallback, useEffect, useState, type FormEvent } from "react";
import { Button } from "@/components/ui/Button";
import { Input } from "@/components/ui/Input";
import { Modal } from "@/components/ui/Modal";
import { Select } from "@/components/ui/Select";
import { api } from "@/lib/api";
import { formatVND } from "@/lib/format";

type Wallet = { id: string; name: string; balance: number };
type Transfer = { id: string; amount: number; date: string; note: string | null; fromName: string | null; toName: string | null };

export function TransferModal({ open, wallets, onClose, onChanged }: { open: boolean; wallets: Wallet[]; onClose: () => void; onChanged: () => Promise<void> }) {
  const [transfers, setTransfers] = useState<Transfer[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const load = useCallback(async () => setTransfers((await api<{ transfers: Transfer[] }>("/transfers")).transfers), []);
  const run = useCallback(async (action?: () => Promise<unknown>) => {
    setBusy(true); setError("");
    try { await action?.(); await load(); }
    catch (caught) { setError(caught instanceof Error ? caught.message : "Chưa thực hiện được. Vui lòng thử lại."); }
    finally { setBusy(false); }
  }, [load]);
  useEffect(() => { if (open) void run(); }, [open, run]);
  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const element = event.currentTarget;
    const form = new FormData(element);
    void run(async () => {
      await api("/transfers", { method: "POST", body: JSON.stringify({ fromWalletId: form.get("from"), toWalletId: form.get("to"), amount: Number(form.get("amount")), note: form.get("note") }) });
      element.reset(); await onChanged();
    });
  }
  const options = wallets.map((wallet) => <option key={wallet.id} value={wallet.id}>{wallet.name} ({formatVND(wallet.balance)})</option>);
  return <Modal open={open} onClose={onClose} title="Chuyển tiền giữa các ví">
    <form onSubmit={submit} className="space-y-4"><p className="text-sm text-on-surface-variant">Ví dụ rút tiền mặt hoặc nạp ví điện tử. Khoản này không tính vào thu nhập hay chi tiêu.</p>
      <label className="block text-sm">Từ ví<Select className="mt-1" name="from" required defaultValue=""><option value="" disabled>Chọn ví</option>{options}</Select></label>
      <label className="block text-sm">Đến ví<Select className="mt-1" name="to" required defaultValue=""><option value="" disabled>Chọn ví</option>{options}</Select></label>
      <label className="block text-sm">Số tiền (₫)<Input className="mt-1 font-mono tabular-nums" name="amount" type="number" inputMode="numeric" min="1" required placeholder="500000" /></label>
      <label className="block text-sm">Ghi chú<Input className="mt-1" name="note" maxLength={240} placeholder="Không bắt buộc" /></label>
      {error && <p role="alert" className="text-sm text-error">{error}</p>}
      <Button type="submit" disabled={busy} className="w-full">{busy ? "Đang xử lý…" : "Chuyển tiền"}</Button></form>
    {transfers.length > 0 && <div className="mt-6"><h3 className="mb-2 text-sm font-semibold">Gần đây</h3><ul className="max-h-60 space-y-2 overflow-y-auto">{transfers.map((item) => <li key={item.id} className="flex items-center gap-3 rounded-2xl bg-surface-low p-3 text-sm"><span className="min-w-0 flex-1"><span className="block break-words">{item.fromName ?? "Ví đã xóa"} → {item.toName ?? "Ví đã xóa"}</span><span className="block truncate text-xs text-on-surface-variant">{item.date.split("-").reverse().join("/")}{item.note ? ` · ${item.note}` : ""}</span></span><span className="font-mono text-xs tabular-nums">{formatVND(item.amount)}</span><button disabled={busy} className="rounded-full px-2 py-1 text-xs text-primary hover:bg-primary/5" onClick={() => { if (window.confirm("Hoàn tác lần chuyển tiền này?")) void run(async () => { await api(`/transfers/${item.id}`, { method: "DELETE" }); await onChanged(); }); }}>Hoàn tác</button></li>)}</ul></div>}
  </Modal>;
}
