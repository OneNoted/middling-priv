import { Hono } from 'hono';
import type { CountryCode } from '@middling/shared';
import { COUNTRY_PROFILES } from '@middling/shared';
import { generateCountryIndicators, generateIndicatorHistory } from '../generators/economy';

export const economyRoutes = new Hono();

// GET /api/economy/countries
economyRoutes.get('/countries', (c) => {
  return c.json({ data: COUNTRY_PROFILES, meta: { timestamp: Date.now() } });
});

// GET /api/economy/indicators/:country
economyRoutes.get('/indicators/:country', (c) => {
  const country = c.req.param('country').toUpperCase() as CountryCode;
  const profile = COUNTRY_PROFILES.find(p => p.code === country);
  if (!profile) {
    return c.json({ error: { code: 'NOT_FOUND', message: `Country ${country} not found` } }, 404);
  }

  const indicators = generateCountryIndicators(country);
  return c.json({ data: indicators, meta: { timestamp: Date.now() } });
});

// GET /api/economy/indicators/:country/:indicatorId/history
economyRoutes.get('/indicators/:country/:indicatorId/history', (c) => {
  const country = c.req.param('country').toUpperCase() as CountryCode;
  const indicatorId = c.req.param('indicatorId');

  const history = generateIndicatorHistory(country, indicatorId);
  if (!history) {
    return c.json({ error: { code: 'NOT_FOUND', message: `Indicator ${indicatorId} not found for ${country}` } }, 404);
  }

  return c.json({ data: history, meta: { timestamp: Date.now() } });
});
