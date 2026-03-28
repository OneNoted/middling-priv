import type { EChartsOption } from 'echarts';

/**
 * Dark theme matching the Middling warm design tokens.
 * Register via echarts.registerTheme('middling', MIDDLING_THEME)
 */
export const MIDDLING_THEME = {
  backgroundColor: 'transparent',
  textStyle: {
    color: '#8a8886',
    fontFamily: "'IBM Plex Mono', 'SF Mono', ui-monospace, monospace",
    fontSize: 11,
  },
  title: {
    textStyle: { color: '#e8e6e3', fontFamily: "'Outfit', sans-serif", fontSize: 13, fontWeight: 600 },
    subtextStyle: { color: '#5a5856' },
  },
  legend: {
    textStyle: { color: '#8a8886' },
  },
  tooltip: {
    backgroundColor: '#1a1a1e',
    borderColor: 'rgba(255, 255, 255, 0.08)',
    borderWidth: 1,
    textStyle: { color: '#e8e6e3', fontSize: 11 },
    extraCssText: 'box-shadow: 0 4px 20px rgba(0,0,0,0.5);',
  },
  grid: {
    borderColor: 'rgba(255, 255, 255, 0.04)',
  },
  categoryAxis: {
    axisLine: { lineStyle: { color: 'rgba(255, 255, 255, 0.06)' } },
    axisTick: { lineStyle: { color: 'rgba(255, 255, 255, 0.06)' } },
    axisLabel: { color: '#5a5856' },
    splitLine: { lineStyle: { color: 'rgba(255, 255, 255, 0.03)' } },
  },
  valueAxis: {
    axisLine: { lineStyle: { color: 'rgba(255, 255, 255, 0.06)' } },
    axisTick: { lineStyle: { color: 'rgba(255, 255, 255, 0.06)' } },
    axisLabel: { color: '#5a5856' },
    splitLine: { lineStyle: { color: 'rgba(255, 255, 255, 0.03)' } },
  },
  color: ['#d4a853', '#3ecf8e', '#4a9e8e', '#e05252', '#8a8886', '#60a5fa'],
};

/** Gain/loss color interpolation for heatmap/treemap */
export function changePctColor(pct: number): string {
  if (pct >= 3) return '#22a861';
  if (pct >= 1.5) return '#3ecf8e';
  if (pct >= 0.5) return '#6bdaab';
  if (pct >= 0) return '#2a3a30';
  if (pct >= -0.5) return '#3a2a2a';
  if (pct >= -1.5) return '#c94a4a';
  if (pct >= -3) return '#e05252';
  return '#b03030';
}
