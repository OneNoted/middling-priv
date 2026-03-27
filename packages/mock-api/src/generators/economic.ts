import type { EconomicEvent, MacroIndicator, EventImportance } from '@middling/shared';

interface EventTemplate {
  name: string;
  country: string;
  importance: EventImportance;
  unit: string;
  baseValue: number;
  variance: number;
}

const EVENT_TEMPLATES: EventTemplate[] = [
  { name: 'Non-Farm Payrolls', country: 'US', importance: 'high', unit: 'K', baseValue: 200, variance: 80 },
  { name: 'CPI YoY', country: 'US', importance: 'high', unit: '%', baseValue: 3.2, variance: 0.5 },
  { name: 'Core CPI MoM', country: 'US', importance: 'high', unit: '%', baseValue: 0.3, variance: 0.1 },
  { name: 'GDP Growth Rate QoQ', country: 'US', importance: 'high', unit: '%', baseValue: 2.5, variance: 1.0 },
  { name: 'Unemployment Rate', country: 'US', importance: 'high', unit: '%', baseValue: 3.8, variance: 0.3 },
  { name: 'Fed Interest Rate Decision', country: 'US', importance: 'high', unit: '%', baseValue: 5.25, variance: 0.25 },
  { name: 'Retail Sales MoM', country: 'US', importance: 'medium', unit: '%', baseValue: 0.4, variance: 0.5 },
  { name: 'ISM Manufacturing PMI', country: 'US', importance: 'medium', unit: '', baseValue: 49.5, variance: 3.0 },
  { name: 'Consumer Confidence', country: 'US', importance: 'medium', unit: '', baseValue: 102, variance: 8 },
  { name: 'Initial Jobless Claims', country: 'US', importance: 'medium', unit: 'K', baseValue: 220, variance: 20 },
  { name: 'ECB Interest Rate Decision', country: 'EU', importance: 'high', unit: '%', baseValue: 4.0, variance: 0.25 },
  { name: 'EU CPI YoY', country: 'EU', importance: 'high', unit: '%', baseValue: 2.8, variance: 0.4 },
  { name: 'BOE Interest Rate Decision', country: 'GB', importance: 'high', unit: '%', baseValue: 5.0, variance: 0.25 },
  { name: 'UK CPI YoY', country: 'GB', importance: 'medium', unit: '%', baseValue: 3.5, variance: 0.6 },
  { name: 'BOJ Interest Rate Decision', country: 'JP', importance: 'high', unit: '%', baseValue: 0.1, variance: 0.1 },
  { name: 'China GDP QoQ', country: 'CN', importance: 'high', unit: '%', baseValue: 5.2, variance: 0.8 },
  { name: 'China CPI YoY', country: 'CN', importance: 'medium', unit: '%', baseValue: 0.5, variance: 0.5 },
  { name: 'Crude Oil Inventories', country: 'US', importance: 'low', unit: 'M', baseValue: -1.5, variance: 4.0 },
  { name: 'Housing Starts', country: 'US', importance: 'low', unit: 'M', baseValue: 1.4, variance: 0.15 },
  { name: 'Durable Goods Orders MoM', country: 'US', importance: 'low', unit: '%', baseValue: 0.5, variance: 2.0 },
];

function randomAround(base: number, variance: number): number {
  return Math.round((base + (Math.random() - 0.5) * 2 * variance) * 100) / 100;
}

let cachedCalendar: EconomicEvent[] | null = null;

export function generateEconomicCalendar(importance?: string): EconomicEvent[] {
  if (!cachedCalendar) {
    cachedCalendar = [];
    const now = Date.now();

    // Generate events spread over the next 14 days and past 7 days
    for (const template of EVENT_TEMPLATES) {
      const daysOffset = Math.floor(Math.random() * 21) - 7; // -7 to +14 days
      const scheduledAt = now + daysOffset * 86400000 + Math.floor(Math.random() * 43200000);
      const isPast = scheduledAt < now;

      const previous = randomAround(template.baseValue, template.variance);
      const forecast = randomAround(template.baseValue, template.variance * 0.5);

      cachedCalendar.push({
        id: crypto.randomUUID(),
        name: template.name,
        country: template.country,
        importance: template.importance,
        scheduledAt,
        actual: isPast ? randomAround(template.baseValue, template.variance) : undefined,
        forecast,
        previous,
        unit: template.unit,
      });
    }

    cachedCalendar.sort((a, b) => a.scheduledAt - b.scheduledAt);
  }

  if (importance) {
    return cachedCalendar.filter((e) => e.importance === importance);
  }
  return cachedCalendar;
}

let cachedIndicators: MacroIndicator[] | null = null;

export function generateMacroIndicators(): MacroIndicator[] {
  if (!cachedIndicators) {
    cachedIndicators = [
      { id: '1', name: 'Fed Funds Rate', value: 5.25, previousValue: 5.00, change: 0.25, unit: '%', updatedAt: Date.now() - 86400000 * 14 },
      { id: '2', name: 'US 10Y Treasury', value: 4.35, previousValue: 4.28, change: 0.07, unit: '%', updatedAt: Date.now() - 86400000 },
      { id: '3', name: 'CPI YoY', value: 3.2, previousValue: 3.4, change: -0.2, unit: '%', updatedAt: Date.now() - 86400000 * 7 },
      { id: '4', name: 'Unemployment', value: 3.8, previousValue: 3.7, change: 0.1, unit: '%', updatedAt: Date.now() - 86400000 * 5 },
      { id: '5', name: 'GDP Growth', value: 2.5, previousValue: 2.1, change: 0.4, unit: '%', updatedAt: Date.now() - 86400000 * 30 },
      { id: '6', name: 'DXY Index', value: 104.2, previousValue: 103.8, change: 0.4, unit: '', updatedAt: Date.now() - 86400000 },
    ];
  }
  return cachedIndicators;
}
