import type { EconomicEvent, MacroIndicator } from '@middling/shared';
import { apiFetch } from './client';

export function getEconomicCalendar(importance?: string): Promise<EconomicEvent[]> {
  const params = importance ? `?importance=${importance}` : '';
  return apiFetch<EconomicEvent[]>(`/api/economic/calendar${params}`);
}

export function getMacroIndicators(): Promise<MacroIndicator[]> {
  return apiFetch<MacroIndicator[]>('/api/economic/indicators');
}
