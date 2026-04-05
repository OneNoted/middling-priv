import type { Interval } from './market';

export type AnalysisBias = 'bullish' | 'bearish' | 'neutral';

export type AnalysisSetup =
  | 'breakout'
  | 'breakdown'
  | 'pullback'
  | 'mean_reversion'
  | 'trend_continuation'
  | 'range'
  | 'no_setup';

export interface AnalysisSignal {
  key: string;
  label: string;
  state: AnalysisBias;
  valueLabel: string;
  detail: string;
}

export interface AnalysisLevels {
  support?: number;
  resistance?: number;
  invalidation?: number;
}

export interface SymbolAnalysis {
  symbol: string;
  interval: Interval;
  generatedAt: number;
  bias: AnalysisBias;
  newsBias: AnalysisBias;
  setup: AnalysisSetup;
  confidence: number;
  summary: string;
  riskSummary: string;
  headlineCount: number;
  signals: AnalysisSignal[];
  levels: AnalysisLevels;
}
