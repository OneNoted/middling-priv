const BASE_URL = import.meta.env.VITE_API_URL ?? 'http://localhost:4100';

export class ApiError extends Error {
  constructor(
    public code: string,
    message: string,
    public status: number,
  ) {
    super(message);
    this.name = 'ApiError';
  }
}

export async function apiFetch<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(`${BASE_URL}${path}`, {
    ...init,
    headers: {
      'Content-Type': 'application/json',
      ...init?.headers,
    },
  });

  if (!res.ok) {
    const body = await res.json().catch(() => ({ error: { code: 'UNKNOWN', message: res.statusText } }));
    throw new ApiError(body.error?.code ?? 'UNKNOWN', body.error?.message ?? res.statusText, res.status);
  }

  if (res.status === 204) return undefined as T;

  const envelope = await res.json();
  return envelope.data;
}
