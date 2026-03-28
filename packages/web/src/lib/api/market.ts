import type { Quote, OHLCBar, Interval, SymbolInfo, Mover, SymbolPerformance, MarketBreadth } from '@middling/shared';
import { apiFetch } from './client';

export function getQuote(symbol: string): Promise<Quote> {
  return apiFetch<Quote>(`/api/market/quote/${encodeURIComponent(symbol)}`);
}

export function getQuotes(symbols: string[]): Promise<Quote[]> {
  return apiFetch<Quote[]>(`/api/market/quotes?symbols=${symbols.map(encodeURIComponent).join(',')}`);
}

export function getOHLC(symbol: string, interval: Interval = '1D', limit: number = 200): Promise<OHLCBar[]> {
  return apiFetch<OHLCBar[]>(
    `/api/market/ohlc/${encodeURIComponent(symbol)}?interval=${interval}&limit=${limit}`,
  );
}

export function searchSymbols(query: string, type?: string): Promise<SymbolInfo[]> {
  const params = new URLSearchParams({ q: query });
  if (type) params.set('type', type);
  return apiFetch<SymbolInfo[]>(`/api/market/search?${params}`);
}

export function getMovers(type: 'gainers' | 'losers' = 'gainers', count: number = 10): Promise<Mover[]> {
  return apiFetch<Mover[]>(`/api/market/movers?type=${type}&count=${count}`);
}

export function getPerformance(symbols?: string[]): Promise<SymbolPerformance[]> {
  const params = symbols?.length ? `?symbols=${symbols.map(encodeURIComponent).join(',')}` : '';
  return apiFetch<SymbolPerformance[]>(`/api/market/performance${params}`);
}

export function getMarketBreadth(): Promise<MarketBreadth> {
  return apiFetch<MarketBreadth>('/api/market/breadth');
}
