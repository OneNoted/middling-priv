import type { Tick } from '@middling/shared';

const WS_URL = import.meta.env.VITE_WS_URL ?? 'ws://localhost:4100/ws/prices';

class PriceStream {
  #socket: WebSocket | null = null;
  #reconnectTimer: ReturnType<typeof setTimeout> | null = null;
  #reconnectDelay = 1000;

  connected = $state(false);
  subscriptions = $state(new Set<string>());
  ticks = $state(new Map<string, Tick>());

  // Price history for sparklines: last N ticks per symbol
  #history = new Map<string, number[]>();
  static readonly HISTORY_LEN = 30;

  connect() {
    if (this.#socket?.readyState === WebSocket.OPEN) return;

    try {
      this.#socket = new WebSocket(WS_URL);
    } catch {
      this.#scheduleReconnect();
      return;
    }

    this.#socket.onopen = () => {
      this.connected = true;
      this.#reconnectDelay = 1000;

      // Resubscribe on reconnect
      if (this.subscriptions.size > 0) {
        this.#socket?.send(
          JSON.stringify({ action: 'subscribe', symbols: [...this.subscriptions] }),
        );
      }
    };

    this.#socket.onmessage = (event) => {
      try {
        const msg: Tick = JSON.parse(event.data);
        if (msg.type === 'tick') {
          // Update reactive ticks map
          const next = new Map(this.ticks);
          next.set(msg.symbol, msg);
          this.ticks = next;

          // Append to sparkline history
          let hist = this.#history.get(msg.symbol);
          if (!hist) {
            hist = [];
            this.#history.set(msg.symbol, hist);
          }
          hist.push(msg.price);
          if (hist.length > PriceStream.HISTORY_LEN) {
            hist.shift();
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
      if (!this.subscriptions.has(s)) {
        this.subscriptions.add(s);
        newSymbols.push(s);
      }
    }
    // Trigger reactivity
    this.subscriptions = new Set(this.subscriptions);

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
      if (this.subscriptions.delete(s)) {
        removed.push(s);
        this.#history.delete(s);
      }
    }
    this.subscriptions = new Set(this.subscriptions);

    if (removed.length > 0 && this.#socket?.readyState === WebSocket.OPEN) {
      this.#socket.send(JSON.stringify({ action: 'unsubscribe', symbols: removed }));
    }
  }

  getHistory(symbol: string): number[] {
    return this.#history.get(symbol) ?? [];
  }

  disconnect() {
    if (this.#reconnectTimer) {
      clearTimeout(this.#reconnectTimer);
      this.#reconnectTimer = null;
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
