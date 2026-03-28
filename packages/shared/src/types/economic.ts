export type EventImportance = 'low' | 'medium' | 'high';

export interface EconomicEvent {
  id: string;
  name: string;
  country: string; // ISO 3166 alpha-2
  importance: EventImportance;
  scheduledAt: number;
  actual?: number;
  forecast?: number;
  previous?: number;
  unit: string;
}

export interface MacroIndicator {
  id: string;
  name: string;
  value: number;
  previousValue: number;
  change: number;
  unit: string;
  updatedAt: number;
}

// Country economy statistics

export type CountryCode = 'US' | 'GB' | 'JP' | 'DE' | 'CA' | 'FR' | 'IT' | 'CN' | 'IN' | 'BR' | 'AU';
export type CountryTier = 'primary' | 'secondary' | 'tertiary';
export type IndicatorCategory = 'rates' | 'jobs' | 'inflation' | 'growth' | 'housing' | 'manufacturing' | 'consumer' | 'trade';

export interface CountryProfile {
  code: CountryCode;
  name: string;
  flag: string;
  tier: CountryTier;
  currency: string;
}

export interface CountryIndicator {
  id: string;
  country: CountryCode;
  category: IndicatorCategory;
  name: string;
  value: number;
  previousValue: number;
  change: number;
  unit: string;
  frequency: string;
  updatedAt: number;
}

export interface IndicatorHistory {
  indicatorId: string;
  country: CountryCode;
  points: { time: number; value: number }[];
}
