const currencyFmt = new Intl.NumberFormat('en-US', {
  style: 'currency',
  currency: 'USD',
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
});

const currencyFmtCompact = new Intl.NumberFormat('en-US', {
  style: 'currency',
  currency: 'USD',
  notation: 'compact',
  maximumFractionDigits: 1,
});

const percentFmt = new Intl.NumberFormat('en-US', {
  style: 'percent',
  minimumFractionDigits: 2,
  maximumFractionDigits: 2,
  signDisplay: 'always',
});

const compactFmt = new Intl.NumberFormat('en-US', {
  notation: 'compact',
  maximumFractionDigits: 1,
});

export function formatCurrency(value: number): string {
  return currencyFmt.format(value);
}

export function formatCurrencyCompact(value: number): string {
  return currencyFmtCompact.format(value);
}

export function formatPercent(value: number): string {
  return percentFmt.format(value / 100);
}

export function formatCompact(value: number): string {
  return compactFmt.format(value);
}

export function formatPrice(value: number): string {
  if (value >= 1000) return currencyFmt.format(value);
  if (value >= 1) {
    return new Intl.NumberFormat('en-US', {
      style: 'currency',
      currency: 'USD',
      minimumFractionDigits: 2,
      maximumFractionDigits: 4,
    }).format(value);
  }
  return new Intl.NumberFormat('en-US', {
    style: 'currency',
    currency: 'USD',
    minimumFractionDigits: 4,
    maximumFractionDigits: 6,
  }).format(value);
}

export function formatVolume(value: number): string {
  return compactFmt.format(value);
}

export function formatIndicatorValue(value: number, unit: string): string {
  switch (unit) {
    case '%':
      return value.toFixed(2) + '%';
    case 'K':
      return value.toFixed(0) + 'K';
    case 'M':
      return value.toFixed(1) + 'M';
    case 'B':
      return '$' + value.toFixed(1) + 'B';
    case 'idx':
      return value.toFixed(1);
    default:
      return value.toFixed(2);
  }
}
