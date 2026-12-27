"use client";

import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import { useState } from "react";
import { useAuth } from "@/components/auth/AuthProvider";
import { api } from "@/lib/api";
import { Button } from "@/components/ui/Button";
import { Icon } from "@/components/ui/Icon";
import { ThemeToggle } from "./ThemeToggle";
import { GlobalRuntimeController } from "@/components/runtime/GlobalRuntimeController";
import { GlobalYouTubeMount } from "@/components/runtime/GlobalYouTubeMount";
import { LocalAudioPlayer } from "@/components/runtime/LocalAudioPlayer";
import { MiniStatusBar } from "@/components/runtime/MiniStatusBar";
import { QuickExpenseModal } from "@/components/runtime/QuickExpenseModal";
import { AmbientAudioEngine } from "@/components/runtime/AmbientAudioEngine";
import { ReminderCenter } from "@/components/runtime/ReminderCenter";

const nav = [
  { href: "/", label: "Hôm nay", icon: "today" },
  { href: "/expenses", label: "Tài chính", icon: "account_balance_wallet" },
  { href: "/calendar", label: "Lịch", icon: "calendar_month" },
  { href: "/study", label: "Học tập", icon: "auto_stories" },
  { href: "/assistant", label: "Trợ lý", icon: "chat" },
];
export function AppShell({ children }: { children: React.ReactNode }) {
  const pathname = usePathname();
  const router = useRouter();
  const { user, setUser } = useAuth();
  const [profileOpen, setProfileOpen] = useState(false);
  const [expenseOpen, setExpenseOpen] = useState(false);
  const authPage = pathname.startsWith("/auth/");
  async function logout() {
    try {
      await api<void>("/auth/logout", { method: "POST" });
    } finally {
      setUser(null);
      setProfileOpen(false);
      router.push("/auth/login");
    }
  }
  if (authPage)
    return <main className="min-h-screen px-4 py-10">{children}</main>;
  return (
    <div className="min-h-screen pb-24 md:pb-8">
      <GlobalRuntimeController />
      <GlobalYouTubeMount />
      <LocalAudioPlayer />
      <AmbientAudioEngine />
      <ReminderCenter />
      <header className="sticky top-0 z-30 border-b border-outline-variant/20 bg-surface/90 backdrop-blur-xl">
        <div className="mx-auto flex max-w-[1280px] items-center justify-between gap-4 px-4 py-3 sm:px-6 lg:px-8">
          <Link href="/" className="flex shrink-0 items-center gap-2">
            <span className="grid h-10 w-10 place-items-center rounded-2xl bg-primary text-on-primary">
              <Icon name="spa" />
            </span>
            <span className="font-display text-xl font-semibold">
              Daily Basis
            </span>
          </Link>
          <nav
            aria-label="Điều hướng chính"
            className="hidden items-center gap-1 rounded-full bg-surface-low p-1 lg:flex"
          >
            {nav.map((item) => (
              <Link
                key={item.href}
                href={item.href}
                aria-current={pathname === item.href ? "page" : undefined}
                className={`flex items-center gap-2 rounded-full px-4 py-2 text-sm transition-colors ${pathname === item.href ? "bg-primary text-on-primary" : "text-on-surface-variant hover:bg-surface-variant"}`}
              >
                <Icon name={item.icon} />
                {item.label}
              </Link>
            ))}
          </nav>
          <div className="flex items-center gap-2">
            <Button
              className="hidden sm:inline-flex"
              onClick={() => setExpenseOpen(true)}
            >
              <Icon name="add" />
              Ghi chi tiêu
            </Button>
            <ThemeToggle />
            <div className="relative">
              <Button
                variant="icon"
                aria-label="Mở hồ sơ"
                aria-expanded={profileOpen}
                onClick={() => setProfileOpen(!profileOpen)}
              >
                <span className="grid h-8 w-8 place-items-center rounded-full bg-surface-variant text-sm font-semibold">
                  {user?.avatarInitial ?? "M"}
                </span>
              </Button>
              {profileOpen && (
                <div className="absolute right-0 top-14 w-64 rounded-[20px] bg-surface-lowest p-3 shadow-card">
                  <div className="px-3 py-2">
                    <p className="font-medium">{user?.displayName ?? "Minh"}</p>
                    <p className="truncate text-sm text-on-surface-variant">
                      {user?.email ?? "minh@dailybasis.vn"}
                    </p>
                  </div>
                  <Link
                    className="block rounded-xl px-3 py-2 hover:bg-surface-low"
                    href="/settings"
                  >
                    Cài đặt
                  </Link>
                  <button
                    className="w-full rounded-xl px-3 py-2 text-left hover:bg-surface-low"
                    onClick={() => void logout()}
                  >
                    Đăng xuất
                  </button>
                </div>
              )}
            </div>
          </div>
        </div>
      </header>
      <main className="mx-auto max-w-[1280px] px-4 py-8 sm:px-6 lg:px-8">
        {children}
      </main>
      <nav
        aria-label="Điều hướng di động"
        className="fixed inset-x-0 bottom-0 z-30 grid grid-cols-5 border-t border-outline-variant/30 bg-surface-lowest/95 px-2 pb-[max(env(safe-area-inset-bottom),0.5rem)] pt-2 backdrop-blur lg:hidden"
      >
        {nav.map((item) => (
          <Link
            key={item.href}
            href={item.href}
            aria-current={pathname === item.href ? "page" : undefined}
            className={`flex flex-col items-center gap-1 rounded-xl py-1 text-[11px] ${pathname === item.href ? "text-primary" : "text-on-surface-variant"}`}
          >
            <Icon name={item.icon} />
            {item.label}
          </Link>
        ))}
      </nav>
      <QuickExpenseModal
        open={expenseOpen}
        onClose={() => setExpenseOpen(false)}
        onSaved={() => window.dispatchEvent(new Event("daily-basis-refresh"))}
      />
      <MiniStatusBar />
    </div>
  );
}
