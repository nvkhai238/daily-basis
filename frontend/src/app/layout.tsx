import type { Metadata } from 'next';
import { AuthProvider } from '@/components/auth/AuthProvider';
import { AppShell } from '@/components/layout/AppShell';
import './globals.css';

export const metadata: Metadata = {
  title: 'Daily Basis — Sống trọn từng ngày',
  description: 'Không gian nhẹ nhàng để bạn chăm sóc tài chính, thời gian và những điều quan trọng mỗi ngày.',
};

export default function RootLayout({ children }: Readonly<{ children: React.ReactNode }>) {
  return <html lang="vi"><head><link rel="preconnect" href="https://fonts.googleapis.com" /><link rel="preconnect" href="https://fonts.gstatic.com" crossOrigin="anonymous" /></head>
    <body><AuthProvider><AppShell>{children}</AppShell></AuthProvider></body>
  </html>;
}
