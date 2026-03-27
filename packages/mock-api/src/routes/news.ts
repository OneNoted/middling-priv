import { Hono } from 'hono';
import { generateNews, generateNewsForSymbol } from '../generators/news';

export const newsRoutes = new Hono();

// GET /api/news?page=1&pageSize=20&category=all
newsRoutes.get('/', (c) => {
  const page = parseInt(c.req.query('page') ?? '1', 10);
  const pageSize = parseInt(c.req.query('pageSize') ?? '20', 10);
  const category = c.req.query('category') ?? 'all';
  const news = generateNews(page, pageSize, category === 'all' ? undefined : category);
  return c.json({
    data: news,
    meta: { timestamp: Date.now(), page, pageSize, totalCount: 200 },
  });
});

// GET /api/news/:symbol
newsRoutes.get('/:symbol', (c) => {
  const symbol = c.req.param('symbol');
  const news = generateNewsForSymbol(symbol);
  return c.json({ data: news, meta: { timestamp: Date.now() } });
});
