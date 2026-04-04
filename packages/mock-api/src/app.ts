import { Hono } from 'hono';
import { cors } from 'hono/cors';
import { marketRoutes } from './routes/market';
import { newsRoutes } from './routes/news';
import { watchlistRoutes } from './routes/watchlist';
import { economicRoutes } from './routes/economic';
import { sectorRoutes } from './routes/sector';
import { economyRoutes } from './routes/economy';

export const app = new Hono();

app.use('/*', cors({
  origin: ['http://localhost:5173', 'http://localhost:4173'],
  allowMethods: ['GET', 'POST', 'PUT', 'DELETE'],
  allowHeaders: ['Content-Type'],
}));

app.route('/api/market', marketRoutes);
app.route('/api/news', newsRoutes);
app.route('/api/watchlists', watchlistRoutes);
app.route('/api/economic', economicRoutes);
app.route('/api/sectors', sectorRoutes);
app.route('/api/economy', economyRoutes);

app.get('/health', (c) => c.json({ status: 'ok' }));
