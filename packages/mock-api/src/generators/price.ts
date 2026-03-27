import type { OHLCBar, AssetClass } from '@middling/shared';

// Annualized volatility ranges by asset class
const VOLATILITY: Record<AssetClass, [number, number]> = {
  equity: [0.15, 0.40],
  crypto: [0.60, 1.20],
  forex: [0.05, 0.12],
  commodity: [0.20, 0.40],
  index: [0.12, 0.25],
};

// Annualized drift (slight upward bias for equities/crypto)
const DRIFT: Record<AssetClass, number> = {
  equity: 0.08,
  crypto: 0.05,
  forex: 0.0,
  commodity: 0.02,
  index: 0.07,
};

function normalRandom(): number {
  // Box-Muller transform
  const u1 = Math.random();
  const u2 = Math.random();
  return Math.sqrt(-2 * Math.log(u1)) * Math.cos(2 * Math.PI * u2);
}

function randomInRange(min: number, max: number): number {
  return min + Math.random() * (max - min);
}

export interface SymbolState {
  symbol: string;
  assetClass: AssetClass;
  price: number;
  previousClose: number;
  open: number;
  high: number;
  low: number;
  volume: number;
  baseVolume: number;
  volatility: number;
  drift: number;
}

export function createSymbolState(
  symbol: string,
  assetClass: AssetClass,
  basePrice: number,
  baseVolume: number,
): SymbolState {
  const [volMin, volMax] = VOLATILITY[assetClass];
  const volatility = randomInRange(volMin, volMax);
  const drift = DRIFT[assetClass];

  return {
    symbol,
    assetClass,
    price: basePrice,
    previousClose: basePrice * (1 + normalRandom() * 0.01),
    open: basePrice,
    high: basePrice,
    low: basePrice,
    volume: 0,
    baseVolume,
    volatility,
    drift,
  };
}

/**
 * Advance the price by one micro-step (1 second of a trading day).
 * Uses Geometric Brownian Motion: dS = S * (mu*dt + sigma*dW)
 */
export function tickPrice(state: SymbolState): void {
  // 1 second as fraction of a trading year (252 days * 6.5h * 3600s)
  const dt = 1 / (252 * 6.5 * 3600);
  const dW = normalRandom() * Math.sqrt(dt);
  const change = state.price * (state.drift * dt + state.volatility * dW);
  state.price = Math.max(state.price + change, 0.0001);

  // Update intraday high/low
  if (state.price > state.high) state.high = state.price;
  if (state.price < state.low) state.low = state.price;

  // Volume: random walk around base with spikes on large moves
  const priceMovePct = Math.abs(change / state.price);
  const volumeMultiplier = 1 + priceMovePct * 50 + Math.abs(normalRandom()) * 0.3;
  state.volume += Math.floor(state.baseVolume * volumeMultiplier / 23400); // spread over trading day seconds
}

/**
 * Generate historical OHLCV bars from a starting price.
 */
export function generateHistoricalBars(
  assetClass: AssetClass,
  basePrice: number,
  baseVolume: number,
  intervalSeconds: number,
  count: number,
  endTime: number,
): OHLCBar[] {
  const bars: OHLCBar[] = [];
  const [volMin, volMax] = VOLATILITY[assetClass];
  const volatility = randomInRange(volMin, volMax);
  const drift = DRIFT[assetClass];

  let price = basePrice * (0.7 + Math.random() * 0.6); // Start at a different level to get movement
  const dtYear = intervalSeconds / (252 * 6.5 * 3600);

  for (let i = 0; i < count; i++) {
    const time = endTime - (count - i) * intervalSeconds;
    const open = price;

    // Simulate several micro steps within the bar
    const steps = Math.max(10, Math.floor(intervalSeconds / 60));
    let high = open;
    let low = open;
    let currentPrice = open;

    for (let s = 0; s < steps; s++) {
      const dW = normalRandom() * Math.sqrt(dtYear / steps);
      currentPrice = Math.max(
        currentPrice * (1 + drift * (dtYear / steps) + volatility * dW),
        0.0001,
      );
      if (currentPrice > high) high = currentPrice;
      if (currentPrice < low) low = currentPrice;
    }

    const close = currentPrice;
    price = close;

    // Volume with U-shape pattern (higher at open/close of day)
    const volume = Math.floor(
      baseVolume * (0.5 + Math.abs(normalRandom()) * 0.5) * (intervalSeconds / 86400),
    );

    bars.push({
      time: Math.floor(time),
      open: roundPrice(open, assetClass),
      high: roundPrice(high, assetClass),
      low: roundPrice(low, assetClass),
      close: roundPrice(close, assetClass),
      volume,
    });
  }

  return bars;
}

function roundPrice(price: number, assetClass: AssetClass): number {
  if (assetClass === 'forex') return Math.round(price * 100000) / 100000;
  if (price < 1) return Math.round(price * 1000000) / 1000000;
  if (price < 100) return Math.round(price * 10000) / 10000;
  return Math.round(price * 100) / 100;
}
