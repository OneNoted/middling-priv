import { getThemeColors, type ThemeColors } from './theme';

/**
 * Build dark theme matching the current CSS custom property values.
 * Register via echarts.registerTheme('middling', getEchartsTheme())
 */
export function getEchartsTheme() {
  const t = getThemeColors();
  return {
    backgroundColor: 'transparent',
    textStyle: {
      color: t.textSecondary,
      fontFamily: t.fontMono,
      fontSize: 11,
    },
    title: {
      textStyle: { color: t.textPrimary, fontFamily: t.fontSans, fontSize: 13, fontWeight: 600 },
      subtextStyle: { color: t.textMuted },
    },
    legend: {
      textStyle: { color: t.textSecondary },
    },
    tooltip: {
      backgroundColor: t.surface2,
      borderColor: t.borderStrong,
      borderWidth: 1,
      textStyle: { color: t.textPrimary, fontSize: 11 },
      extraCssText: 'box-shadow: 0 4px 20px rgba(0,0,0,0.5);',
    },
    grid: {
      borderColor: t.borderSubtle,
    },
    categoryAxis: {
      axisLine: { lineStyle: { color: t.border } },
      axisTick: { lineStyle: { color: t.border } },
      axisLabel: { color: t.textMuted },
      splitLine: { lineStyle: { color: t.grid } },
    },
    valueAxis: {
      axisLine: { lineStyle: { color: t.border } },
      axisTick: { lineStyle: { color: t.border } },
      axisLabel: { color: t.textMuted },
      splitLine: { lineStyle: { color: t.grid } },
    },
    color: [t.amber, t.gain, t.teal, t.loss, t.unchanged, t.indicatorBlue],
  };
}

/** Gain/loss color interpolation for heatmap/treemap */
export function changePctColor(pct: number, t: ThemeColors): string {
  if (pct >= 3) return t.gainStrong;
  if (pct >= 1.5) return t.gain;
  if (pct >= 0.5) return t.gainMedium;
  if (pct >= 0) return t.gainBgDeep;
  if (pct >= -0.5) return t.lossBgDeep;
  if (pct >= -1.5) return t.lossMedium;
  if (pct >= -3) return t.loss;
  return t.lossStrong;
}
