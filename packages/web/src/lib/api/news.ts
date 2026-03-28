import type { NewsItem } from '@middling/shared';
import { apiFetch } from './client';

export function getNews(
  page: number = 1,
  pageSize: number = 20,
  category?: string,
): Promise<NewsItem[]> {
  const params = new URLSearchParams({ page: String(page), pageSize: String(pageSize) });
  if (category) params.set('category', category);
  return apiFetch<NewsItem[]>(`/api/v1/news?${params}`);
}

export function getNewsForSymbol(symbol: string): Promise<NewsItem[]> {
  return apiFetch<NewsItem[]>(`/api/v1/news/${encodeURIComponent(symbol)}`);
}
