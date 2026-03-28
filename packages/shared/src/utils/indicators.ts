import type { OHLCBar } from '../types/market';

export interface IndicatorPoint {
  time: number;
  value: number;
}

/**
 * Simple Moving Average over close prices.
 * Returns array starting at index (period - 1), shorter than input.
 */
export function computeSMA(data: OHLCBar[], period: number): IndicatorPoint[] {
  if (data.length < period) return [];
  const result: IndicatorPoint[] = [];
  let sum = 0;

  for (let i = 0; i < data.length; i++) {
    sum += data[i].close;
    if (i >= period) {
      sum -= data[i - period].close;
    }
    if (i >= period - 1) {
      result.push({ time: data[i].time, value: sum / period });
    }
  }

  return result;
}

/**
 * Exponential Moving Average over close prices.
 * Seeded with SMA of first `period` bars, then EMA formula.
 */
export function computeEMA(data: OHLCBar[], period: number): IndicatorPoint[] {
  if (data.length < period) return [];
  const k = 2 / (period + 1);
  const result: IndicatorPoint[] = [];

  // Seed: SMA of first `period` bars
  let sum = 0;
  for (let i = 0; i < period; i++) {
    sum += data[i].close;
  }
  let ema = sum / period;
  result.push({ time: data[period - 1].time, value: ema });

  // EMA for remaining bars
  for (let i = period; i < data.length; i++) {
    ema = data[i].close * k + ema * (1 - k);
    result.push({ time: data[i].time, value: ema });
  }

  return result;
}
