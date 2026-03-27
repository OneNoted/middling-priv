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
