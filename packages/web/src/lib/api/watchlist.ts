import type { Watchlist } from '@middling/shared';
import { apiFetch } from './client';

export function getWatchlists(): Promise<Watchlist[]> {
  return apiFetch<Watchlist[]>('/api/v1/watchlists');
}

export function createWatchlist(name: string, symbols: string[] = []): Promise<Watchlist> {
  return apiFetch<Watchlist>('/api/v1/watchlists', {
    method: 'POST',
    body: JSON.stringify({ name, symbols }),
  });
}

export function updateWatchlist(id: string, data: Partial<Watchlist>): Promise<Watchlist> {
  return apiFetch<Watchlist>(`/api/v1/watchlists/${id}`, {
    method: 'PUT',
    body: JSON.stringify(data),
  });
}

export function deleteWatchlist(id: string): Promise<void> {
  return apiFetch<void>(`/api/v1/watchlists/${id}`, { method: 'DELETE' });
}

export function addSymbolToWatchlist(id: string, symbol: string): Promise<Watchlist> {
  return apiFetch<Watchlist>(`/api/v1/watchlists/${id}/symbols`, {
    method: 'POST',
    body: JSON.stringify({ symbol }),
  });
}

export function removeSymbolFromWatchlist(id: string, symbol: string): Promise<Watchlist> {
  return apiFetch<Watchlist>(`/api/v1/watchlists/${id}/symbols/${encodeURIComponent(symbol)}`, {
    method: 'DELETE',
  });
}
