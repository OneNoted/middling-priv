import { Hono } from 'hono';
import { generateEconomicCalendar, generateMacroIndicators } from '../generators/economic';

export const economicRoutes = new Hono();

// GET /api/economic/calendar?from=&to=&importance=high
economicRoutes.get('/calendar', (c) => {
  const importance = c.req.query('importance');
  const events = generateEconomicCalendar(importance);
  return c.json({ data: events, meta: { timestamp: Date.now() } });
});

// GET /api/economic/indicators
economicRoutes.get('/indicators', (c) => {
  const indicators = generateMacroIndicators();
  return c.json({ data: indicators, meta: { timestamp: Date.now() } });
});
