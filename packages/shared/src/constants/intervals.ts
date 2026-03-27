import type { Interval } from '../types/market';

export const INTERVALS: { value: Interval; label: string; seconds: number }[] = [
  { value: '1m', label: '1 Min', seconds: 60 },
  { value: '5m', label: '5 Min', seconds: 300 },
  { value: '15m', label: '15 Min', seconds: 900 },
  { value: '1h', label: '1 Hour', seconds: 3600 },
  { value: '4h', label: '4 Hour', seconds: 14400 },
  { value: '1D', label: '1 Day', seconds: 86400 },
  { value: '1W', label: '1 Week', seconds: 604800 },
  { value: '1M', label: '1 Month', seconds: 2592000 },
];

export function intervalToSeconds(interval: Interval): number {
  return INTERVALS.find((i) => i.value === interval)?.seconds ?? 86400;
}
