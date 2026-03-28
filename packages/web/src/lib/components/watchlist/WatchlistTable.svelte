<script lang="ts">
  import WatchlistRow from './WatchlistRow.svelte';
  import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';
  import { priceStream } from '$lib/stores/websocket.svelte';
  import { getQuotes } from '$lib/api/market';
  import type { Quote, Watchlist } from '@middling/shared';

  interface Props {
    watchlist: Watchlist;
    onRemoveSymbol?: (symbol: string) => void;
    editable?: boolean;
  }

  let { watchlist, onRemoveSymbol, editable = false }: Props = $props();

  let quotes: Map<string, Quote> = $state(new Map());
  let loading = $state(true);

  // Fetch initial quotes and subscribe to WS
  $effect(() => {
    if (watchlist.symbols.length === 0) {
      loading = false;
      return;
    }

    loading = true;
    getQuotes(watchlist.symbols).then((q) => {
      const map = new Map<string, Quote>();
      for (const quote of q) {
        map.set(quote.symbol, quote);
      }
      quotes = map;
      loading = false;
    });

    // Subscribe to live updates
    priceStream.subscribe(watchlist.symbols);
    return () => priceStream.unsubscribe(watchlist.symbols);
  });
</script>

<div>
  <!-- Header -->
  <div class="flex items-center gap-2 px-3 py-1.5 border-b border-[rgba(255,255,255,0.04)] text-[10px] uppercase tracking-wider text-text-muted">
    <div class="w-24 shrink-0">Symbol</div>
    <div class="w-20 shrink-0 text-center">Trend</div>
    <div class="flex-1 text-right">Price</div>
    <div class="w-20 text-right">Chg%</div>
    <div class="w-16 text-right hidden lg:block">Vol</div>
    {#if editable}
      <div class="w-6 shrink-0"></div>
    {/if}
  </div>

  <!-- Rows -->
  {#if loading}
    {#each Array(Math.min(watchlist.symbols.length, 5)) as _}
      <LoadingSkeleton variant="row" />
    {/each}
  {:else if watchlist.symbols.length === 0}
    <div class="flex items-center justify-center py-8">
      <span class="text-text-muted text-sm">No symbols in watchlist</span>
    </div>
  {:else}
    {#each watchlist.symbols as symbol}
      {@const quote = quotes.get(symbol)}
      {#if quote}
        <WatchlistRow
          {quote}
          showRemove={editable}
          onRemove={() => onRemoveSymbol?.(symbol)}
        />
      {/if}
    {/each}
  {/if}
</div>
