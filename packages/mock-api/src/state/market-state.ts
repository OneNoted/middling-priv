import { ALL_SYMBOLS } from '@middling/shared';
import type { Quote, OHLCBar, Tick, Interval, AssetClass, SymbolPerformance, MarketBreadth, ReturnPeriod } from '@middling/shared';
import { createSymbolState, tickPrice, generateHistoricalBars, type SymbolState } from '../generators/price';

// Realistic base prices for our symbol universe
const BASE_PRICES: Record<string, number> = {
  // Equities
  AAPL: 192, MSFT: 420, GOOGL: 175, AMZN: 185, NVDA: 880,
  META: 510, TSLA: 175, 'BRK.B': 415, JPM: 198, V: 280,
  JNJ: 158, UNH: 525, XOM: 108, PG: 165, MA: 460,
  HD: 370, DIS: 112, NFLX: 630, AMD: 165, CRM: 280,
  // Crypto
  'BTC-USD': 67500, 'ETH-USD': 3450, 'BNB-USD': 610, 'SOL-USD': 145, 'XRP-USD': 0.62,
  'ADA-USD': 0.48, 'DOGE-USD': 0.165, 'AVAX-USD': 38, 'DOT-USD': 7.5, 'LINK-USD': 18.5,
  // Forex
  'EUR-USD': 1.0850, 'GBP-USD': 1.2650, 'USD-JPY': 151.50, 'USD-CHF': 0.8850,
  'AUD-USD': 0.6550, 'USD-CAD': 1.3650, 'NZD-USD': 0.6100,
  // Commodities
  'GC=F': 2340, 'SI=F': 28.50, 'CL=F': 78.50, 'NG=F': 2.15, 'HG=F': 4.25,
  // Indices
  '^SPX': 5250, '^NDX': 18500, '^DJI': 39200, '^RUT': 2050, '^VIX': 14.5,
};

const BASE_VOLUMES: Record<string, number> = {
  AAPL: 55_000_000, MSFT: 22_000_000, GOOGL: 25_000_000, AMZN: 45_000_000, NVDA: 40_000_000,
  META: 18_000_000, TSLA: 95_000_000, 'BRK.B': 3_500_000, JPM: 10_000_000, V: 6_000_000,
  JNJ: 7_000_000, UNH: 3_000_000, XOM: 15_000_000, PG: 6_500_000, MA: 3_500_000,
  HD: 4_000_000, DIS: 9_000_000, NFLX: 7_500_000, AMD: 50_000_000, CRM: 5_500_000,
  'BTC-USD': 28_000_000_000, 'ETH-USD': 14_000_000_000, 'BNB-USD': 1_500_000_000,
  'SOL-USD': 2_500_000_000, 'XRP-USD': 1_200_000_000, 'ADA-USD': 400_000_000,
  'DOGE-USD': 800_000_000, 'AVAX-USD': 350_000_000, 'DOT-USD': 200_000_000,
  'LINK-USD': 400_000_000,
  'EUR-USD': 100_000_000, 'GBP-USD': 80_000_000, 'USD-JPY': 90_000_000,
  'USD-CHF': 40_000_000, 'AUD-USD': 50_000_000, 'USD-CAD': 45_000_000, 'NZD-USD': 30_000_000,
  'GC=F': 200_000, 'SI=F': 60_000, 'CL=F': 300_000, 'NG=F': 150_000, 'HG=F': 50_000,
  '^SPX': 3_000_000_000, '^NDX': 1_500_000_000, '^DJI': 400_000_000,
  '^RUT': 500_000_000, '^VIX': 200_000_000,
};

class MarketState {
  private symbols: Map<string, SymbolState> = new Map();
  private historicalCache: Map<string, Map<string, OHLCBar[]>> = new Map();

  init(): void {
    for (const info of ALL_SYMBOLS) {
      const basePrice = BASE_PRICES[info.symbol] ?? 100;
      const baseVolume = BASE_VOLUMES[info.symbol] ?? 1_000_000;
      const state = createSymbolState(info.symbol, info.assetClass, basePrice, baseVolume);
      this.symbols.set(info.symbol, state);

      // Pre-generate daily historical bars (2 years)
      const now = Math.floor(Date.now() / 1000);
      const dailyBars = generateHistoricalBars(info.assetClass, basePrice, baseVolume, 86400, 504, now);
      this.historicalCache.set(info.symbol, new Map([['1D', dailyBars]]));

      // Set current price to last close
      if (dailyBars.length > 0) {
        const lastBar = dailyBars[dailyBars.length - 1];
        state.price = lastBar.close;
        state.previousClose = dailyBars.length > 1 ? dailyBars[dailyBars.length - 2].close : lastBar.open;
        state.open = lastBar.close * (1 + (Math.random() - 0.5) * 0.005);
        state.high = Math.max(state.open, state.price);
        state.low = Math.min(state.open, state.price);
      }
    }
  }

  tick(): void {
    for (const state of this.symbols.values()) {
      tickPrice(state);
    }
  }

  getTick(symbol: string): Tick | null {
    const state = this.symbols.get(symbol);
    if (!state) return null;

    return {
      type: 'tick',
      symbol: state.symbol,
      price: state.price,
      change: state.price - state.previousClose,
      changePct: ((state.price - state.previousClose) / state.previousClose) * 100,
      volume: state.volume,
      timestamp: Date.now(),
    };
  }

  getQuote(symbol: string): Quote | null {
    const state = this.symbols.get(symbol);
    if (!state) return null;

    const info = ALL_SYMBOLS.find((s) => s.symbol === symbol);
    if (!info) return null;

    return {
      symbol: state.symbol,
      name: info.name,
      assetClass: info.assetClass,
      price: state.price,
      previousClose: state.previousClose,
      open: state.open,
      high: state.high,
      low: state.low,
      change: state.price - state.previousClose,
      changePct: ((state.price - state.previousClose) / state.previousClose) * 100,
      volume: state.volume,
      marketCap: info.assetClass === 'equity' ? state.price * (BASE_VOLUMES[symbol] ?? 1_000_000) * 50 : undefined,
      timestamp: Date.now(),
    };
  }

  getOHLC(symbol: string, interval: Interval, limit: number = 500): OHLCBar[] {
    const cached = this.historicalCache.get(symbol)?.get(interval);
    if (cached) {
      return cached.slice(-limit);
    }

    // Generate on-demand for intervals we haven't cached
    const info = ALL_SYMBOLS.find((s) => s.symbol === symbol);
    if (!info) return [];

    const basePrice = BASE_PRICES[symbol] ?? 100;
    const baseVolume = BASE_VOLUMES[symbol] ?? 1_000_000;
    const intervalSeconds = intervalToSeconds(interval);
    const now = Math.floor(Date.now() / 1000);
    const bars = generateHistoricalBars(info.assetClass, basePrice, baseVolume, intervalSeconds, limit, now);

    // Cache for subsequent requests
    if (!this.historicalCache.has(symbol)) {
      this.historicalCache.set(symbol, new Map());
    }
    this.historicalCache.get(symbol)!.set(interval, bars);

    return bars;
  }

  getAllQuotes(): Quote[] {
    const quotes: Quote[] = [];
    for (const info of ALL_SYMBOLS) {
      const q = this.getQuote(info.symbol);
      if (q) quotes.push(q);
    }
    return quotes;
  }

  search(query: string, type?: string): typeof ALL_SYMBOLS {
    const q = query.toLowerCase();
    return ALL_SYMBOLS.filter((s) => {
      const matchesQuery = s.symbol.toLowerCase().includes(q) || s.name.toLowerCase().includes(q);
      const matchesType = !type || s.assetClass === type;
      return matchesQuery && matchesType;
    }).slice(0, 20);
  }

  getMovers(type: 'gainers' | 'losers', count: number = 10) {
    const quotes = this.getAllQuotes();
    const sorted = quotes.sort((a, b) =>
      type === 'gainers' ? b.changePct - a.changePct : a.changePct - b.changePct,
    );
    return sorted.slice(0, count).map((q) => ({
      symbol: q.symbol,
      name: q.name,
      price: q.price,
      changePct: q.changePct,
      volume: q.volume,
    }));
  }

  getPerformance(symbols: string[]): SymbolPerformance[] {
    const results: SymbolPerformance[] = [];
    const periods: { key: ReturnPeriod; bars: number }[] = [
      { key: '1D', bars: 1 },
      { key: '1W', bars: 5 },
      { key: '1M', bars: 21 },
      { key: '3M', bars: 63 },
      { key: 'YTD', bars: -1 }, // special: find Jan 1
    ];

    for (const sym of symbols) {
      const state = this.symbols.get(sym);
      const info = ALL_SYMBOLS.find((s) => s.symbol === sym);
      if (!state || !info) continue;

      const dailyBars = this.getOHLC(sym, '1D', 504);
      if (dailyBars.length === 0) continue;

      const currentPrice = state.price;
      const returns: Record<string, number> = {};

      for (const { key, bars } of periods) {
        let refIdx: number;
        if (key === 'YTD') {
          const jan1 = new Date(new Date().getFullYear(), 0, 1).getTime() / 1000;
          refIdx = dailyBars.findIndex((b) => b.time >= jan1);
          if (refIdx < 0) refIdx = 0;
        } else {
          refIdx = Math.max(0, dailyBars.length - 1 - bars);
        }
        const refClose = dailyBars[refIdx].close;
        returns[key] = ((currentPrice - refClose) / refClose) * 100;
      }

      results.push({
        symbol: sym,
        name: info.name,
        assetClass: info.assetClass,
        price: currentPrice,
        returns: returns as Record<ReturnPeriod, number>,
      });
    }
    return results;
  }

  getBreadth(): MarketBreadth {
    const quotes = this.getAllQuotes();
    let advancers = 0;
    let decliners = 0;
    let unchanged = 0;

    for (const q of quotes) {
      if (q.changePct > 0.05) advancers++;
      else if (q.changePct < -0.05) decliners++;
      else unchanged++;
    }

    // 52-week highs/lows from daily bars
    let newHighs = 0;
    let newLows = 0;
    for (const info of ALL_SYMBOLS) {
      const bars = this.getOHLC(info.symbol, '1D', 252);
      if (bars.length < 10) continue;
      const state = this.symbols.get(info.symbol);
      if (!state) continue;

      const yearHigh = Math.max(...bars.map((b) => b.high));
      const yearLow = Math.min(...bars.map((b) => b.low));
      if (state.price >= yearHigh * 0.99) newHighs++;
      if (state.price <= yearLow * 1.01) newLows++;
    }

    // Put/call derived from VIX
    const vixState = this.symbols.get('^VIX');
    const vixPrice = vixState?.price ?? 15;
    const putCallRatio = Math.max(0.4, Math.min(1.8,
      0.7 + (vixPrice - 12) * 0.03 + (Math.random() - 0.5) * 0.1,
    ));

    const total = advancers + decliners;
    return {
      advancers,
      decliners,
      unchanged,
      newHighs,
      newLows,
      putCallRatio: Math.round(putCallRatio * 100) / 100,
      advanceDeclineRatio: Math.round((advancers / Math.max(decliners, 1)) * 100) / 100,
      breadthPct: total > 0 ? Math.round((advancers / total) * 1000) / 10 : 50,
    };
  }
}

function intervalToSeconds(interval: Interval): number {
  const map: Record<Interval, number> = {
    '1m': 60, '5m': 300, '15m': 900, '1h': 3600,
    '4h': 14400, '1D': 86400, '1W': 604800, '1M': 2592000,
  };
  return map[interval] ?? 86400;
}

let marketState: MarketState;

export function initMarketState(): void {
  marketState = new MarketState();
  marketState.init();
  console.log(`Market state initialized with ${ALL_SYMBOLS.length} symbols`);
}

export function getMarketState(): MarketState {
  return marketState;
}
