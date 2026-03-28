export interface ThemeColors {
  surface0: string;
  surface1: string;
  surface2: string;
  surface3: string;

  border: string;
  borderSubtle: string;
  borderStrong: string;
  borderFaint: string;
  grid: string;

  textPrimary: string;
  textPrimary70: string;
  textSecondary: string;
  textMuted: string;

  amber: string;
  amberCrosshair: string;
  amberAxis: string;
  teal: string;

  gain: string;
  gainBg: string;
  gainStrong: string;
  gainMedium: string;
  gainBgDeep: string;
  gainVolume: string;
  loss: string;
  lossBg: string;
  lossStrong: string;
  lossMedium: string;
  lossBgDeep: string;
  lossVolume: string;
  unchanged: string;

  indicatorBlue: string;

  fontSans: string;
  fontMono: string;
}

export function getThemeColors(): ThemeColors {
  const s = getComputedStyle(document.documentElement);
  const v = (name: string) => s.getPropertyValue(name).trim();
  return {
    surface0: v('--color-surface-0'),
    surface1: v('--color-surface-1'),
    surface2: v('--color-surface-2'),
    surface3: v('--color-surface-3'),
    border: v('--color-border'),
    borderSubtle: v('--color-border-subtle'),
    borderStrong: v('--color-border-strong'),
    borderFaint: v('--color-border-faint'),
    grid: v('--color-grid'),
    textPrimary: v('--color-text-primary'),
    textPrimary70: v('--color-text-primary-70'),
    textSecondary: v('--color-text-secondary'),
    textMuted: v('--color-text-muted'),
    amber: v('--color-amber'),
    amberCrosshair: v('--color-amber-crosshair'),
    amberAxis: v('--color-amber-axis'),
    teal: v('--color-teal'),
    gain: v('--color-gain'),
    gainBg: v('--color-gain-bg'),
    gainStrong: v('--color-gain-strong'),
    gainMedium: v('--color-gain-medium'),
    gainBgDeep: v('--color-gain-bg-deep'),
    gainVolume: v('--color-gain-volume'),
    loss: v('--color-loss'),
    lossBg: v('--color-loss-bg'),
    lossStrong: v('--color-loss-strong'),
    lossMedium: v('--color-loss-medium'),
    lossBgDeep: v('--color-loss-bg-deep'),
    lossVolume: v('--color-loss-volume'),
    unchanged: v('--color-unchanged'),
    indicatorBlue: v('--color-indicator-blue'),
    fontSans: v('--font-sans'),
    fontMono: v('--font-mono'),
  };
}
