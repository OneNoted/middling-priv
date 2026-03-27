import { Hono } from 'hono';
import { generateSectorPerformance, generateHeatmapData } from '../generators/sector';

export const sectorRoutes = new Hono();

// GET /api/sectors/performance?period=1D
sectorRoutes.get('/performance', (c) => {
  const data = generateSectorPerformance();
  return c.json({ data, meta: { timestamp: Date.now() } });
});

// GET /api/sectors/heatmap
sectorRoutes.get('/heatmap', (c) => {
  const data = generateHeatmapData();
  return c.json({ data, meta: { timestamp: Date.now() } });
});
