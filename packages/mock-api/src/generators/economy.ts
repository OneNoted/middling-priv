import type { CountryCode, CountryIndicator, IndicatorHistory } from '@middling/shared';
import { INDICATOR_TEMPLATES } from '@middling/shared';
import type { IndicatorTemplate } from '@middling/shared/constants';

function randomAround(base: number, variance: number): number {
  return Math.round((base + (Math.random() - 0.5) * 2 * variance) * 100) / 100;
}

const indicatorCache = new Map<CountryCode, CountryIndicator[]>();

export function generateCountryIndicators(country: CountryCode): CountryIndicator[] {
  const cached = indicatorCache.get(country);
  if (cached) return cached;

  const templates = INDICATOR_TEMPLATES[country];
  if (!templates) return [];

  const now = Date.now();
  const DAY = 86400000;

  const indicators: CountryIndicator[] = templates.map((t: IndicatorTemplate) => {
    const value = randomAround(t.baseValue, t.variance);
    const previousValue = randomAround(t.baseValue, t.variance);
    const change = Math.round((value - previousValue) * 100) / 100;

    // Stagger update times realistically based on frequency
    let updatedAgo: number;
    switch (t.frequency) {
      case 'daily':
        updatedAgo = Math.floor(Math.random() * 2) * DAY;
        break;
      case 'weekly':
        updatedAgo = Math.floor(Math.random() * 7) * DAY;
        break;
      case 'quarterly':
        updatedAgo = Math.floor(Math.random() * 30 + 10) * DAY;
        break;
      default: // monthly
        updatedAgo = Math.floor(Math.random() * 14 + 3) * DAY;
    }

    return {
      id: t.id,
      country: t.country,
      category: t.category,
      name: t.name,
      value,
      previousValue,
      change,
      unit: t.unit,
      frequency: t.frequency,
      updatedAt: now - updatedAgo,
    };
  });

  indicatorCache.set(country, indicators);
  return indicators;
}

const historyCache = new Map<string, IndicatorHistory>();

export function generateIndicatorHistory(country: CountryCode, indicatorId: string): IndicatorHistory | null {
  const key = `${country}:${indicatorId}`;
  const cached = historyCache.get(key);
  if (cached) return cached;

  // Find the indicator to get current value and variance
  const indicators = generateCountryIndicators(country);
  const indicator = indicators.find(i => i.id === indicatorId);
  if (!indicator) return null;

  const template = INDICATOR_TEMPLATES[country]?.find((t: IndicatorTemplate) => t.id === indicatorId);
  if (!template) return null;

  const now = Date.now();
  const MONTH = 30 * 86400000;
  const points: { time: number; value: number }[] = [];

  // Walk backward from current value with small perturbations
  let val = indicator.value;
  for (let i = 0; i < 60; i++) {
    points.unshift({
      time: Math.floor((now - i * MONTH) / 1000), // Unix seconds
      value: Math.round(val * 100) / 100,
    });
    // Step backward with drift
    val -= (Math.random() - 0.48) * template.variance * 0.3;
    // Clamp to reasonable range
    val = Math.max(template.baseValue - template.variance * 3, val);
    val = Math.min(template.baseValue + template.variance * 3, val);
  }

  const history: IndicatorHistory = {
    indicatorId,
    country,
    points,
  };

  historyCache.set(key, history);
  return history;
}
