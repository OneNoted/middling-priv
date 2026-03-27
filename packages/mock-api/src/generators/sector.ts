import type { SectorPerformance, HeatmapNode } from '@middling/shared';
import { GICS_SECTORS, EQUITIES } from '@middling/shared';

let cachedSectorPerf: SectorPerformance[] | null = null;
let cachedHeatmap: HeatmapNode[] | null = null;

export function generateSectorPerformance(): SectorPerformance[] {
  if (!cachedSectorPerf) {
    cachedSectorPerf = GICS_SECTORS.map((sector) => {
      const changePct = (Math.random() - 0.45) * 4; // Slight upward bias
      const sectorEquities = EQUITIES.filter((e) => e.sector === sector);
      const topGainer = sectorEquities.length > 0
        ? { symbol: sectorEquities[0].symbol, changePct: Math.random() * 5 + 0.5 }
        : { symbol: 'N/A', changePct: 0 };
      const topLoser = sectorEquities.length > 1
        ? { symbol: sectorEquities[sectorEquities.length - 1].symbol, changePct: -(Math.random() * 3 + 0.2) }
        : { symbol: 'N/A', changePct: 0 };

      return {
        sector,
        changePct: Math.round(changePct * 100) / 100,
        marketCap: Math.floor(Math.random() * 5000 + 500) * 1_000_000_000,
        volume: Math.floor(Math.random() * 50 + 5) * 1_000_000_000,
        topGainer,
        topLoser,
      };
    });
  }
  return cachedSectorPerf;
}

// Market cap weights (in billions) for heatmap sizing
const MARKET_CAPS: Record<string, number> = {
  AAPL: 3000, MSFT: 2900, GOOGL: 2100, AMZN: 1900, NVDA: 2200,
  META: 1300, TSLA: 550, 'BRK.B': 800, JPM: 560, V: 520,
  JNJ: 380, UNH: 480, XOM: 450, PG: 390, MA: 400,
  HD: 370, DIS: 200, NFLX: 270, AMD: 260, CRM: 280,
};

export function generateHeatmapData(): HeatmapNode[] {
  if (!cachedHeatmap) {
    cachedHeatmap = EQUITIES.map((eq) => ({
      symbol: eq.symbol,
      name: eq.name,
      sector: eq.sector ?? 'Other',
      industry: eq.industry ?? 'Other',
      marketCap: (MARKET_CAPS[eq.symbol] ?? 100) * 1_000_000_000,
      changePct: Math.round((Math.random() - 0.45) * 6 * 100) / 100,
    }));
  }
  return cachedHeatmap;
}
