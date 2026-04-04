import type { CountryCode, CountryProfile, CountryIndicator, IndicatorHistory } from '@middling/shared';
import { apiFetch } from './client';

export function getCountries(): Promise<CountryProfile[]> {
  return apiFetch<CountryProfile[]>('/api/v1/economy/countries');
}

export function getCountryIndicators(country: CountryCode): Promise<CountryIndicator[]> {
  return apiFetch<CountryIndicator[]>(`/api/v1/economy/indicators/${country}`);
}

export function getIndicatorHistory(country: CountryCode, indicatorId: string): Promise<IndicatorHistory> {
  return apiFetch<IndicatorHistory>(`/api/v1/economy/indicators/${country}/${encodeURIComponent(indicatorId)}/history`);
}
