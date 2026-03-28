import type { Tick } from '@middling/shared';

function getWsUrl(): string {
  if (import.meta.env.VITE_WS_URL) return import.meta.env.VITE_WS_URL;
  const proto = typeof location !== 'undefined' && location.protocol === 'https:' ? 'wss:' : 'ws:';
  const host = typeof location !== 'undefined' ? location.host : 'localhost:5173';
  return `${proto}//${host}/ws/v1/prices`;
}

class PriceStream {
  #socket: WebSocket | null = null;
  #reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  #reconnectDelay = 1000;
  #subscriptions = new Set<string>();
  #history = new Map<string, number[]>();
  #pendingTicks = new Map<string, Tick>();
  #flushTimer: ReturnType<typeof setTimeout> | null = null;
  static readonly HISTORY_LEN = 30;
  static readonly FLUSH_INTERVAL = 250; // ms — batch tick updates

  // Only ticks needs to be reactive — it drives UI updates
  ticks = $state(new Map<string, Tick>());
  connected = $state(false);

  connect() {
    if (this.#socket?.readyState === WebSocket.OPEN) return;

    try {
      this.#socket = new WebSocket(getWsUrl());
    } catch {
      this.#scheduleReconnect();
      return;
    }

    this.#socket.onopen = () => {
      this.connected = true;
      this.#reconnectDelay = 1000;

      // Resubscribe on reconnect
      if (this.#subscriptions.size > 0) {
        this.#socket?.send(
          JSON.stringify({ action: 'subscribe', symbols: [...this.#subscriptions] }),
        );
      }
    };

    this.#socket.onmessage = (event) => {
      try {
        const msg: Tick = JSON.parse(event.data);
        if (msg.type === 'tick') {
          // Buffer the tick
          this.#pendingTicks.set(msg.symbol, msg);

          // Append to sparkline history immediately (non-reactive)
          let hist = this.#history.get(msg.symbol);
          if (!hist) {
            hist = [];
            this.#history.set(msg.symbol, hist);
          }
          hist.push(msg.price);
          if (hist.length > PriceStream.HISTORY_LEN) {
            hist.shift();
          }

          // Schedule flush if not already pending
          if (!this.#flushTimer) {
            this.#flushTimer = setTimeout(() => this.#flushTicks(), PriceStream.FLUSH_INTERVAL);
          }
        }
      } catch {
        // Ignore malformed messages
      }
    };

    this.#socket.onclose = () => {
      this.connected = false;
      this.#scheduleReconnect();
    };

    this.#socket.onerror = () => {
      // onclose will fire after this
    };
  }

  subscribe(symbols: string[]) {
    const newSymbols: string[] = [];
    for (const s of symbols) {
      if (!this.#subscriptions.has(s)) {
        this.#subscriptions.add(s);
        newSymbols.push(s);
      }
    }

    if (newSymbols.length > 0 && this.#socket?.readyState === WebSocket.OPEN) {
      this.#socket.send(JSON.stringify({ action: 'subscribe', symbols: newSymbols }));
    }

    // Auto-connect on first subscription
    if (!this.#socket || this.#socket.readyState === WebSocket.CLOSED) {
      this.connect();
    }
  }

  unsubscribe(symbols: string[]) {
    const removed: string[] = [];
    for (const s of symbols) {
      if (this.#subscriptions.delete(s)) {
        removed.push(s);
        this.#history.delete(s);
      }
    }

    if (removed.length > 0 && this.#socket?.readyState === WebSocket.OPEN) {
      this.#socket.send(JSON.stringify({ action: 'unsubscribe', symbols: removed }));
    }
  }

  #flushTicks() {
    this.#flushTimer = null;
    if (this.#pendingTicks.size === 0) return;
    const next = new Map(this.ticks);
    for (const [sym, tick] of this.#pendingTicks) {
      next.set(sym, tick);
    }
    this.#pendingTicks.clear();
    this.ticks = next;
  }

  getHistory(symbol: string): number[] {
    return this.#history.get(symbol) ?? [];
  }

  disconnect() {
    if (this.#reconnectTimer) {
      clearTimeout(this.#reconnectTimer);
      this.#reconnectTimer = null;
    }
    if (this.#flushTimer) {
      clearTimeout(this.#flushTimer);
      this.#flushTimer = null;
    }
    this.#socket?.close();
    this.#socket = null;
    this.connected = false;
  }

  #scheduleReconnect() {
    if (this.#reconnectTimer) return;
    this.#reconnectTimer = setTimeout(() => {
      this.#reconnectTimer = null;
      this.#reconnectDelay = Math.min(this.#reconnectDelay * 2, 30000);
      this.connect();
    }, this.#reconnectDelay);
  }
}

export const priceStream = new PriceStream();
