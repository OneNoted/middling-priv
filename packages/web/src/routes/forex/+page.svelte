<script lang="ts">
  import { getQuotes } from '$lib/api/market';
  import { priceStream } from '$lib/stores/websocket.svelte';
  import Panel from '$lib/components/layout/Panel.svelte';
  import MiniChart from '$lib/components/charts/MiniChart.svelte';
  import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';
  import { FOREX, COMMODITIES, formatPrice, formatPercent, formatVolume } from '@middling/shared';
  import type { Quote } from '@middling/shared';

  const ALL_SYMBOLS = [...FOREX, ...COMMODITIES].map((s) => s.symbol);

  let quotes: Map<string, Quote> = $state(new Map());
  let loading = $state(true);

  $effect(() => {
    loadData();
    priceStream.subscribe(ALL_SYMBOLS);
    return () => priceStream.unsubscribe(ALL_SYMBOLS);
  });

  async function loadData() {
    try {
      const q = await getQuotes(ALL_SYMBOLS);
      const map = new Map<string, Quote>();
      for (const quote of q) map.set(quote.symbol, quote);
      quotes = map;
    } catch (err) {
      console.error('Failed to load forex data:', err);
    } finally {
      loading = false;
    }
  }

  function getLive(symbol: string) {
    const base = quotes.get(symbol);
    const tick = priceStream.ticks.get(symbol);
    if (!base) return null;
    if (!tick) return base;
    return { ...base, price: tick.price, change: tick.change, changePct: tick.changePct, volume: tick.volume };
  }

  function displayPair(symbol: string): string {
    return symbol.replace('-', '/').replace('=F', '');
  }
</script>

{#if loading}
  <div class="space-y-0.5">
    <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4">
      <div class="grid grid-cols-1 gap-0.5 sm:grid-cols-2 lg:grid-cols-4">
        {#each Array(7) as _}
          <LoadingSkeleton variant="card" height="100px" />
        {/each}
      </div>
    </div>
    <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4">
      <div class="grid grid-cols-1 gap-0.5 sm:grid-cols-2 lg:grid-cols-3">
        {#each Array(5) as _}
          <LoadingSkeleton variant="card" height="100px" />
        {/each}
      </div>
    </div>
  </div>
{:else}
  <div class="space-y-0.5">
    <!-- Currency Pairs -->
    <Panel title="Currency Pairs" delay={0}>
      {#snippet children()}
        <div class="grid grid-cols-1 gap-0.5 p-2 sm:grid-cols-2 lg:grid-cols-4">
          {#each FOREX as info, i}
            {@const q = getLive(info.symbol)}
            {#if q}
              {@const isGain = q.changePct >= 0}
              {@const spark = priceStream.getHistory(info.symbol)}
              <a
                href="/markets/{encodeURIComponent(info.symbol)}"
                class="border border-[rgba(255,255,255,0.06)] bg-surface-0 p-3 hover:bg-surface-2 transition-colors panel-enter"
                style:animation-delay="{i * 30}ms"
              >
                <div class="flex items-center justify-between mb-2">
                  <div>
                    <div class="font-mono text-sm font-medium text-text-primary">{displayPair(info.symbol)}</div>
                    <div class="text-[10px] text-text-muted">{info.name}</div>
                  </div>
                  <MiniChart data={spark.length >= 2 ? spark : [q.price, q.price]} positive={isGain} width={48} height={20} />
                </div>
                <div class="flex items-baseline justify-between">
                  <span class="font-mono text-sm tabular-nums text-text-primary">{formatPrice(q.price)}</span>
                  <span
                    class="font-mono text-xs tabular-nums"
                    class:text-gain={isGain}
                    class:text-loss={!isGain}
                  >
                    {formatPercent(q.changePct)}
                  </span>
                </div>
              </a>
            {/if}
          {/each}
        </div>
      {/snippet}
    </Panel>

    <!-- Commodities -->
    <Panel title="Commodities" delay={60}>
      {#snippet children()}
        <div class="grid grid-cols-1 gap-0.5 p-2 sm:grid-cols-2 lg:grid-cols-3">
          {#each COMMODITIES as info, i}
            {@const q = getLive(info.symbol)}
            {#if q}
              {@const isGain = q.changePct >= 0}
              {@const spark = priceStream.getHistory(info.symbol)}
              <a
                href="/markets/{encodeURIComponent(info.symbol)}"
                class="border border-[rgba(255,255,255,0.06)] bg-surface-0 p-3 hover:bg-surface-2 transition-colors panel-enter"
                style:animation-delay="{60 + i * 30}ms"
              >
                <div class="flex items-center justify-between mb-2">
                  <div>
                    <div class="font-mono text-sm font-medium text-text-primary">{displayPair(info.symbol)}</div>
                    <div class="text-[10px] text-text-muted">{info.name}</div>
                  </div>
                  <MiniChart data={spark.length >= 2 ? spark : [q.price, q.price]} positive={isGain} width={48} height={20} />
                </div>
                <div class="flex items-baseline justify-between">
                  <span class="font-mono text-sm tabular-nums text-text-primary">{formatPrice(q.price)}</span>
                  <span
                    class="font-mono text-xs tabular-nums"
                    class:text-gain={isGain}
                    class:text-loss={!isGain}
                  >
                    {formatPercent(q.changePct)}
                  </span>
                </div>
                <div class="mt-1 flex items-center justify-between text-[10px] text-text-muted">
                  <span>{info.exchange}</span>
                  <span class="font-mono">Vol: {formatVolume(q.volume)}</span>
                </div>
              </a>
            {/if}
          {/each}
        </div>
      {/snippet}
    </Panel>
  </div>
{/if}
