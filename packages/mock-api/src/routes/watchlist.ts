import { Hono } from 'hono';
import type { Watchlist } from '@middling/shared';

// In-memory watchlist store
const watchlists: Map<string, Watchlist> = new Map();

// Seed with a default watchlist
const defaultWatchlist: Watchlist = {
  id: 'default',
  name: 'My Watchlist',
  symbols: ['AAPL', 'MSFT', 'GOOGL', 'NVDA', 'BTC-USD', '^SPX'],
  createdAt: Date.now(),
  updatedAt: Date.now(),
};
watchlists.set('default', defaultWatchlist);

export const watchlistRoutes = new Hono();

// GET /api/watchlists
watchlistRoutes.get('/', (c) => {
  return c.json({
    data: Array.from(watchlists.values()),
    meta: { timestamp: Date.now() },
  });
});

// POST /api/watchlists
watchlistRoutes.post('/', async (c) => {
  const body = await c.req.json<{ name: string; symbols?: string[] }>();
  const id = crypto.randomUUID();
  const wl: Watchlist = {
    id,
    name: body.name,
    symbols: body.symbols ?? [],
    createdAt: Date.now(),
    updatedAt: Date.now(),
  };
  watchlists.set(id, wl);
  return c.json({ data: wl, meta: { timestamp: Date.now() } }, 201);
});

// PUT /api/watchlists/:id
watchlistRoutes.put('/:id', async (c) => {
  const id = c.req.param('id');
  const existing = watchlists.get(id);
  if (!existing) {
    return c.json({ error: { code: 'NOT_FOUND', message: 'Watchlist not found' } }, 404);
  }
  const body = await c.req.json<Partial<Watchlist>>();
  const updated: Watchlist = {
    ...existing,
    ...body,
    id,
    updatedAt: Date.now(),
  };
  watchlists.set(id, updated);
  return c.json({ data: updated, meta: { timestamp: Date.now() } });
});

// DELETE /api/watchlists/:id
watchlistRoutes.delete('/:id', (c) => {
  const id = c.req.param('id');
  if (!watchlists.has(id)) {
    return c.json({ error: { code: 'NOT_FOUND', message: 'Watchlist not found' } }, 404);
  }
  watchlists.delete(id);
  return c.body(null, 204);
});

// POST /api/watchlists/:id/symbols
watchlistRoutes.post('/:id/symbols', async (c) => {
  const id = c.req.param('id');
  const wl = watchlists.get(id);
  if (!wl) {
    return c.json({ error: { code: 'NOT_FOUND', message: 'Watchlist not found' } }, 404);
  }
  const body = await c.req.json<{ symbol: string }>();
  if (!wl.symbols.includes(body.symbol)) {
    wl.symbols.push(body.symbol);
    wl.updatedAt = Date.now();
  }
  return c.json({ data: wl, meta: { timestamp: Date.now() } });
});

// DELETE /api/watchlists/:id/symbols/:symbol
watchlistRoutes.delete('/:id/symbols/:symbol', (c) => {
  const id = c.req.param('id');
  const symbol = c.req.param('symbol');
  const wl = watchlists.get(id);
  if (!wl) {
    return c.json({ error: { code: 'NOT_FOUND', message: 'Watchlist not found' } }, 404);
  }
  wl.symbols = wl.symbols.filter((s) => s !== symbol);
  wl.updatedAt = Date.now();
  return c.json({ data: wl, meta: { timestamp: Date.now() } });
});
