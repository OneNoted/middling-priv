import { Hono } from 'hono';
import type { Interval } from '@middling/shared';
import { getMarketState } from '../state/market-state';

export const marketRoutes = new Hono();

// GET /api/market/quote/:symbol
marketRoutes.get('/quote/:symbol', (c) => {
  const symbol = c.req.param('symbol');
  const quote = getMarketState().getQuote(symbol);
  if (!quote) {
    return c.json({ error: { code: 'NOT_FOUND', message: `Symbol ${symbol} not found` } }, 404);
  }
  return c.json({ data: quote, meta: { timestamp: Date.now() } });
});

// GET /api/market/quotes?symbols=AAPL,MSFT
marketRoutes.get('/quotes', (c) => {
  const symbolsParam = c.req.query('symbols') ?? '';
  const symbols = symbolsParam.split(',').filter(Boolean);
  const state = getMarketState();
  const quotes = symbols.map((s) => state.getQuote(s)).filter(Boolean);
  return c.json({ data: quotes, meta: { timestamp: Date.now() } });
});

// GET /api/market/ohlc/:symbol?interval=1D&limit=500
marketRoutes.get('/ohlc/:symbol', (c) => {
  const symbol = c.req.param('symbol');
  const interval = (c.req.query('interval') ?? '1D') as Interval;
  const limit = parseInt(c.req.query('limit') ?? '500', 10);
  const bars = getMarketState().getOHLC(symbol, interval, limit);
  return c.json({ data: bars, meta: { timestamp: Date.now() } });
});

// GET /api/market/search?q=appl&type=equity
marketRoutes.get('/search', (c) => {
  const q = c.req.query('q') ?? '';
  const type = c.req.query('type');
  const results = getMarketState().search(q, type);
  return c.json({ data: results, meta: { timestamp: Date.now() } });
});

// GET /api/market/movers?type=gainers&count=10
marketRoutes.get('/movers', (c) => {
  const type = (c.req.query('type') ?? 'gainers') as 'gainers' | 'losers';
  const count = parseInt(c.req.query('count') ?? '10', 10);
  const movers = getMarketState().getMovers(type, count);
  return c.json({ data: movers, meta: { timestamp: Date.now() } });
});
