<script lang="ts">
  import { getQuotes, getOHLC } from '$lib/api/market';
  import { priceStream } from '$lib/stores/websocket.svelte';
  import Panel from '$lib/components/layout/Panel.svelte';
  import AreaChart from '$lib/components/charts/AreaChart.svelte';
  import MiniChart from '$lib/components/charts/MiniChart.svelte';
  import PriceDisplay from '$lib/components/ui/PriceDisplay.svelte';
  import PercentBadge from '$lib/components/ui/PercentBadge.svelte';
  import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';
  import { CRYPTO, formatPrice, formatPercent, formatVolume } from '@middling/shared';
  import type { Quote, OHLCBar } from '@middling/shared';

  const CRYPTO_SYMBOLS = CRYPTO.map((c) => c.symbol);

  let quotes: Map<string, Quote> = $state(new Map());
  let btcHistory: OHLCBar[] = $state([]);
  let ethHistory: OHLCBar[] = $state([]);
  let loading = $state(true);

  $effect(() => {
    loadData();
    priceStream.subscribe(CRYPTO_SYMBOLS);
    return () => priceStream.unsubscribe(CRYPTO_SYMBOLS);
  });

  async function loadData() {
    try {
      const [q, btc, eth] = await Promise.all([
        getQuotes(CRYPTO_SYMBOLS),
        getOHLC('BTC-USD', '1D', 90),
        getOHLC('ETH-USD', '1D', 90),
      ]);
      const map = new Map<string, Quote>();
      for (const quote of q) map.set(quote.symbol, quote);
      quotes = map;
      btcHistory = btc;
      ethHistory = eth;
    } catch (err) {
      console.error('Failed to load crypto data:', err);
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

  let btcQuote = $derived(getLive('BTC-USD'));
  let ethQuote = $derived(getLive('ETH-USD'));
</script>

{#if loading}
  <div class="space-y-0.5">
    <div class="grid grid-cols-1 gap-0.5 lg:grid-cols-2">
      {#each Array(2) as _, i}
        <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4 panel-enter" style:animation-delay="{i * 40}ms">
          <LoadingSkeleton variant="text" lines={2} />
          <div class="mt-3"><LoadingSkeleton variant="card" height="160px" /></div>
        </div>
      {/each}
    </div>
    <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4">
      <div class="grid grid-cols-2 gap-0.5 lg:grid-cols-5">
        {#each Array(10) as _}
          <LoadingSkeleton variant="card" height="100px" />
        {/each}
      </div>
    </div>
  </div>
{:else}
  <div class="space-y-0.5">
    <!-- Hero: BTC + ETH -->
    <div class="grid grid-cols-1 gap-0.5 lg:grid-cols-2">
      {#each [{ q: btcQuote, history: btcHistory, sym: 'BTC-USD' }, { q: ethQuote, history: ethHistory, sym: 'ETH-USD' }] as hero, i}
        {#if hero.q}
          <a
            href="/markets/{encodeURIComponent(hero.sym)}"
            class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4 hover:amber-glow-subtle transition-shadow panel-enter"
            style:animation-delay="{i * 40}ms"
          >
            <div class="flex items-start justify-between mb-3">
              <div>
                <div class="text-xs font-semibold uppercase tracking-wider text-amber">{hero.q.name}</div>
                <div class="mt-1">
                  <PriceDisplay price={hero.q.price} change={hero.q.change} changePct={hero.q.changePct} size="lg" />
                </div>
              </div>
              <div class="text-right">
                <div class="text-[10px] uppercase tracking-wider text-text-muted">Volume</div>
                <div class="font-mono text-sm tabular-nums text-text-secondary">{formatVolume(hero.q.volume)}</div>
              </div>
            </div>
            {#if hero.history.length > 0}
              <AreaChart data={hero.history} label={hero.q.name} height="160px" />
            {/if}
          </a>
        {/if}
      {/each}
    </div>

    <!-- All Crypto Grid -->
    <Panel title="All Cryptocurrencies" delay={80}>
      {#snippet children()}
        <div class="grid grid-cols-1 gap-0.5 p-2 sm:grid-cols-2 lg:grid-cols-5">
          {#each CRYPTO as info, i}
            {@const q = getLive(info.symbol)}
            {#if q}
              {@const isGain = q.changePct >= 0}
              {@const spark = priceStream.getHistory(info.symbol)}
              <a
                href="/markets/{encodeURIComponent(info.symbol)}"
                class="border border-[rgba(255,255,255,0.06)] bg-surface-0 p-3 hover:bg-surface-2 transition-colors panel-enter"
                style:animation-delay="{80 + i * 30}ms"
              >
                <div class="flex items-center justify-between mb-2">
                  <div>
                    <div class="font-mono text-sm font-medium text-text-primary">{info.symbol.replace('-USD', '')}</div>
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
                <div class="mt-1 text-[10px] text-text-muted font-mono">Vol: {formatVolume(q.volume)}</div>
              </a>
            {/if}
          {/each}
        </div>
      {/snippet}
    </Panel>
  </div>
{/if}
