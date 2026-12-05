"use client";
import { FormEvent, useEffect, useState } from "react";
import { Modal } from "@/components/ui/Modal";
import { Input } from "@/components/ui/Input";
import { Select } from "@/components/ui/Select";
import { Button } from "@/components/ui/Button";
import { api } from "@/lib/api";
import type { HubData, HubWallet } from "@/types/hub";
export function QuickExpenseModal({
  open,
  onClose,
  onSaved,
}: {
  open: boolean;
  onClose: () => void;
  onSaved: () => void;
}) {
  const [wallets, setWallets] = useState<HubWallet[]>([]);
  const [description, setDescription] = useState("");
  const [amount, setAmount] = useState("");
  const [walletId, setWalletId] = useState("");
  const [category, setCategory] = useState("Ăn uống");
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (open)
      void api<HubData>(`/today`).then((d) => {
        setWallets(d.wallets);
        setWalletId(
          d.wallets.find((w) => w.isDefault)?.id || d.wallets[0]?.id || "",
        );
      });
  }, [open]);
  async function submit(e: FormEvent) {
    e.preventDefault();
    if (!description.trim() || Number(amount) <= 0 || !walletId) return;
    setBusy(true);
    try {
      await api("/expenses", {
        method: "POST",
        body: JSON.stringify({
          walletId,
          description,
          amount: Number(amount),
          category,
        }),
      });
      setDescription("");
      setAmount("");
      onSaved();
      window.dispatchEvent(new Event("daily-basis-refresh"));
      onClose();
    } finally {
      setBusy(false);
    }
  }
  return (
    <Modal open={open} onClose={onClose} title="Ghi chi tiêu">
      <form onSubmit={submit} className="space-y-4">
        <label className="block text-sm">
          Khoản chi
          <Input
            required
            maxLength={240}
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            placeholder="Ví dụ: Cà phê sáng"
            className="mt-1"
          />
        </label>
        <label className="block text-sm">
          Số tiền
          <Input
            required
            min="1"
            type="number"
            inputMode="numeric"
            value={amount}
            onChange={(e) => setAmount(e.target.value)}
            placeholder="45.000"
            className="mt-1 font-mono tabular-nums"
          />
        </label>
        <label className="block text-sm">
          Ví
          <Select
            value={walletId}
            onChange={(e) => setWalletId(e.target.value)}
            className="mt-1"
          >
            {wallets.map((w) => (
              <option key={w.id} value={w.id}>
                {w.name}
              </option>
            ))}
          </Select>
        </label>
        <label className="block text-sm">
          Danh mục
          <Select
            value={category}
            onChange={(e) => setCategory(e.target.value)}
            className="mt-1"
          >
            {[
              "Ăn uống",
              "Di chuyển",
              "Học tập",
              "Nhà cửa",
              "Sức khỏe",
              "Khác",
            ].map((x) => (
              <option key={x}>{x}</option>
            ))}
          </Select>
        </label>
        <div className="flex justify-end gap-2 pt-2">
          <Button variant="secondary" onClick={onClose}>
            Hủy
          </Button>
          <Button type="submit" disabled={busy || wallets.length === 0}>
            {busy ? "Đang lưu…" : "Lưu khoản chi"}
          </Button>
        </div>
      </form>
    </Modal>
  );
}
