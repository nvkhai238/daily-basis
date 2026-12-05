import type { ApiErrorBody } from '@/types/domain';

export class ApiError extends Error {
  constructor(message: string, public readonly status: number, public readonly code?: string) {
    super(message);
    this.name = 'ApiError';
  }
}

export async function api<T>(path: string, init: RequestInit = {}): Promise<T> {
  const response = await fetch(`/api${path.startsWith('/') ? path : `/${path}`}`, {
    ...init,
    credentials: 'same-origin',
    headers: { 'Content-Type': 'application/json', ...init.headers },
  });
  if (!response.ok) {
    const body = await response.json().catch(() => null) as ApiErrorBody | null;
    if (response.status === 401 && typeof window !== 'undefined' && !window.location.pathname.startsWith('/auth/')) {
      window.location.assign('/auth/login');
    }
    throw new ApiError(body?.error.message ?? 'Đã có lỗi xảy ra. Vui lòng thử lại.', response.status, body?.error.code);
  }
  if (response.status === 204) return undefined as T;
  return response.json() as Promise<T>;
}
