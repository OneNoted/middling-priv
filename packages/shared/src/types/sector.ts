export interface SectorPerformance {
  sector: string;
  changePct: number;
  marketCap: number;
  volume: number;
  topGainer: { symbol: string; changePct: number };
  topLoser: { symbol: string; changePct: number };
}

export interface HeatmapNode {
  symbol: string;
  name: string;
  sector: string;
  industry: string;
  marketCap: number;
  changePct: number;
}
