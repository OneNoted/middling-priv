<script lang="ts">
  import { priceStream } from '$lib/stores/websocket.svelte';
  import { getQuotes } from '$lib/api/market';
  import { formatPrice, formatPercent } from '@middling/shared';
  import type { Quote } from '@middling/shared';

  const STRIP_SYMBOLS = ['^SPX', '^NDX', '^DJI', '^RUT', '^VIX', 'BTC-USD', 'ETH-USD', 'GC=F', 'CL=F', 'EUR-USD'];

  let quotes: Map<string, Quote> = $state(new Map());

  $effect(() => {
    getQuotes(STRIP_SYMBOLS)
      .then((q) => {
        const map = new Map<string, Quote>();
        for (const quote of q) map.set(quote.symbol, quote);
        quotes = map;
      })
      .catch((err) => console.error('QuoteStrip fetch failed:', err));
    priceStream.subscribe(STRIP_SYMBOLS);
    return () => priceStream.unsubscribe(STRIP_SYMBOLS);
  });

  // Merge with live ticks
  let items = $derived(
    STRIP_SYMBOLS.map((sym) => {
      const base = quotes.get(sym);
      const tick = priceStream.ticks.get(sym);
      if (!base) return null;
      return {
        symbol: sym,
        name: base.name,
        price: tick?.price ?? base.price,
        changePct: tick?.changePct ?? base.changePct,
      };
    }).filter(Boolean) as { symbol: string; name: string; price: number; changePct: number }[],
  );
</script>

<div class="flex items-center gap-3 overflow-hidden">
  <div class="flex items-center gap-3 animate-[scroll_60s_linear_infinite] whitespace-nowrap">
    {#each items as item}
      <a
        href="/markets/{encodeURIComponent(item.symbol)}"
        class="inline-flex items-center gap-1.5 text-[11px] hover:text-amber transition-colors shrink-0"
      >
        <span class="text-text-secondary font-medium">{item.symbol}</span>
        <span class="font-mono tabular-nums text-text-primary">{formatPrice(item.price)}</span>
        <span
          class="font-mono tabular-nums"
          class:text-gain={item.changePct >= 0}
          class:text-loss={item.changePct < 0}
        >
          {formatPercent(item.changePct)}
        </span>
      </a>
      <span class="text-border text-[10px]">|</span>
    {/each}
    <!-- Duplicate for seamless loop -->
    {#each items as item}
      <a
        href="/markets/{encodeURIComponent(item.symbol)}"
        class="inline-flex items-center gap-1.5 text-[11px] hover:text-amber transition-colors shrink-0"
      >
        <span class="text-text-secondary font-medium">{item.symbol}</span>
        <span class="font-mono tabular-nums text-text-primary">{formatPrice(item.price)}</span>
        <span
          class="font-mono tabular-nums"
          class:text-gain={item.changePct >= 0}
          class:text-loss={item.changePct < 0}
        >
          {formatPercent(item.changePct)}
        </span>
      </a>
      <span class="text-border text-[10px]">|</span>
    {/each}
  </div>
</div>

<style>
  @keyframes scroll {
    from { transform: translateX(0); }
    to { transform: translateX(-50%); }
  }
</style>
