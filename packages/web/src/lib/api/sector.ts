import type { SectorPerformance, HeatmapNode } from '@middling/shared';
import { apiFetch } from './client';

export function getSectorPerformance(): Promise<SectorPerformance[]> {
  return apiFetch<SectorPerformance[]>('/api/v1/sectors/performance');
}

export function getHeatmapData(): Promise<HeatmapNode[]> {
  return apiFetch<HeatmapNode[]>('/api/v1/sectors/heatmap');
}
