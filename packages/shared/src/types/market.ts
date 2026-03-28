export type AssetClass = 'equity' | 'crypto' | 'forex' | 'commodity' | 'index';

export type Interval = '1m' | '5m' | '15m' | '1h' | '4h' | '1D' | '1W' | '1M';

export interface Quote {
  symbol: string;
  name: string;
  assetClass: AssetClass;
  price: number;
  previousClose: number;
  open: number;
  high: number;
  low: number;
  change: number;
  changePct: number;
  volume: number;
  marketCap?: number;
  timestamp: number;
}

export interface OHLCBar {
  time: number; // Unix seconds (TradingView LC requirement)
  open: number;
  high: number;
  low: number;
  close: number;
  volume: number;
}

export interface SymbolInfo {
  symbol: string;
  name: string;
  assetClass: AssetClass;
  exchange: string;
  sector?: string;
  industry?: string;
}

export interface Mover {
  symbol: string;
  name: string;
  price: number;
  changePct: number;
  volume: number;
}

export interface Tick {
  type: 'tick';
  symbol: string;
  price: number;
  change: number;
  changePct: number;
  volume: number;
  timestamp: number;
}

export interface WsSubscribe {
  action: 'subscribe' | 'unsubscribe';
  symbols: string[];
}

// Performance comparison
export type ReturnPeriod = '1D' | '1W' | '1M' | '3M' | 'YTD';

export interface SymbolPerformance {
  symbol: string;
  name: string;
  assetClass: AssetClass;
  price: number;
  returns: Record<ReturnPeriod, number>;
}

// Market breadth
export interface MarketBreadth {
  advancers: number;
  decliners: number;
  unchanged: number;
  newHighs: number;
  newLows: number;
  putCallRatio: number;
  advanceDeclineRatio: number;
  breadthPct: number;
}
