import type { Interval, SymbolAnalysis } from '@middling/shared';
import { apiFetch } from './client';

export function getSymbolAnalysis(
  symbol: string,
  interval: Interval = '1D',
  limit: number = 200,
): Promise<SymbolAnalysis> {
  return apiFetch<SymbolAnalysis>(
    `/api/v1/analysis/symbol/${encodeURIComponent(symbol)}?interval=${interval}&limit=${limit}`,
  );
}
