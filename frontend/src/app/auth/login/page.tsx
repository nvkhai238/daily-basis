'use client';

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useState } from 'react';
import { useAuth } from '@/components/auth/AuthProvider';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Icon } from '@/components/ui/Icon';
import { Input } from '@/components/ui/Input';
import { ApiError, api } from '@/lib/api';
import type { AuthResponse } from '@/types/domain';

export default function LoginPage() {
  const router = useRouter(); const { setUser } = useAuth();
  const [email, setEmail] = useState(''); const [password, setPassword] = useState(''); const [error, setError] = useState(''); const [busy, setBusy] = useState(false);
  async function submit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault(); setBusy(true); setError('');
    try { const result = await api<AuthResponse>('/auth/login', { method: 'POST', body: JSON.stringify({ email, password }) }); setUser(result.user); router.push('/'); }
    catch (failure) { setError(failure instanceof ApiError ? failure.message : 'Không thể kết nối. Vui lòng thử lại.'); }
    finally { setBusy(false); }
  }
  return <div className="mx-auto flex min-h-[80vh] max-w-md items-center"><Card className="w-full p-7 sm:p-9"><Link href="/" className="mb-8 flex items-center gap-2 font-display text-xl"><span className="grid h-10 w-10 place-items-center rounded-2xl bg-primary text-on-primary"><Icon name="spa" /></span>Daily Basis</Link><h1 className="font-display text-3xl font-semibold">Chào mừng bạn trở lại</h1><p className="mt-2 text-on-surface-variant">Đăng nhập để tiếp tục chăm sóc nhịp sống của mình.</p>
    <form className="mt-7 space-y-4" onSubmit={submit}><label className="block space-y-2 text-sm font-medium">Email<Input type="email" autoComplete="email" required value={email} onChange={(event) => setEmail(event.target.value)} placeholder="ban@email.com" /></label><label className="block space-y-2 text-sm font-medium">Mật khẩu<Input type="password" autoComplete="current-password" required minLength={8} value={password} onChange={(event) => setPassword(event.target.value)} placeholder="Nhập mật khẩu" /></label>
      {error && <p role="alert" className="rounded-xl bg-error/10 px-4 py-3 text-sm text-error">{error}</p>}<Button type="submit" disabled={busy} className="w-full">{busy ? 'Đang đăng nhập…' : 'Đăng nhập'}</Button></form>
    <div className="my-5 flex items-center gap-3 text-xs text-outline"><span className="h-px flex-1 bg-outline-variant" />HOẶC<span className="h-px flex-1 bg-outline-variant" /></div>
    <Button variant="secondary" className="w-full" onClick={() => { setEmail('minh@dailybasis.vn'); setPassword('dailybasis123'); }}><Icon name="person" />Điền tài khoản demo</Button>
    <p className="mt-6 text-center text-sm text-on-surface-variant">Chưa có tài khoản? <Link className="font-medium text-primary underline-offset-4 hover:underline" href="/auth/register">Đăng ký</Link></p>
  </Card></div>;
}
