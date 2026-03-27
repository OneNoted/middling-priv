import { app } from './app';
import { initMarketState } from './state/market-state';
import type { WsSubscribe } from '@middling/shared';
import { getMarketState } from './state/market-state';

const PORT = 4100;

// Initialize market state with historical data
initMarketState();

// Track WebSocket subscriptions per client
const wsClients = new Map<unknown, Set<string>>();

const server = Bun.serve({
  port: PORT,
  fetch: (req, server) => {
    const url = new URL(req.url);

    // WebSocket upgrade for /ws/prices
    if (url.pathname === '/ws/prices') {
      const upgraded = server.upgrade(req);
      if (!upgraded) {
        return new Response('WebSocket upgrade failed', { status: 400 });
      }
      return undefined;
    }

    return app.fetch(req, { ip: server.requestIP(req) });
  },
  websocket: {
    open(ws) {
      wsClients.set(ws, new Set());
    },
    message(ws, message) {
      try {
        const msg: WsSubscribe = JSON.parse(String(message));
        const subs = wsClients.get(ws);
        if (!subs) return;

        if (msg.action === 'subscribe') {
          msg.symbols.forEach((s) => subs.add(s));
        } else if (msg.action === 'unsubscribe') {
          msg.symbols.forEach((s) => subs.delete(s));
        }
      } catch {
        // Ignore malformed messages
      }
    },
    close(ws) {
      wsClients.delete(ws);
    },
  },
});

// Tick prices every second and push to subscribers
setInterval(() => {
  const state = getMarketState();
  state.tick();

  for (const [ws, symbols] of wsClients) {
    for (const symbol of symbols) {
      const tick = state.getTick(symbol);
      if (tick) {
        (ws as any).send(JSON.stringify(tick));
      }
    }
  }
}, 1000);

console.log(`Mock API running at http://localhost:${PORT}`);
console.log(`WebSocket at ws://localhost:${PORT}/ws/prices`);
