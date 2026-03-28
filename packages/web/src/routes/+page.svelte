<script lang="ts">
  import { getQuotes, getMovers, getOHLC } from '$lib/api/market';
  import { getSectorPerformance, getHeatmapData } from '$lib/api/sector';
  import { getWatchlists } from '$lib/api/watchlist';
  import { priceStream } from '$lib/stores/websocket.svelte';
  import Panel from '$lib/components/layout/Panel.svelte';
  import PanelGrid from '$lib/components/layout/PanelGrid.svelte';
  import TabGroup from '$lib/components/layout/TabGroup.svelte';
  import WatchlistTable from '$lib/components/watchlist/WatchlistTable.svelte';
  import NewsFeed from '$lib/components/news/NewsFeed.svelte';
  import HeatmapChart from '$lib/components/charts/HeatmapChart.svelte';
  import AreaChart from '$lib/components/charts/AreaChart.svelte';
  import MacroStrip from '$lib/components/economic/MacroStrip.svelte';
  import PerformanceTable from '$lib/components/market/PerformanceTable.svelte';
  import MarketBreadth from '$lib/components/market/MarketBreadth.svelte';
  import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';
  import type { Quote, Mover, SectorPerformance, Watchlist, HeatmapNode, OHLCBar } from '@middling/shared';
  import { formatPrice, formatPercent } from '@middling/shared';

  let indexQuotes: Quote[] = $state([]);
  let gainers: Mover[] = $state([]);
  let losers: Mover[] = $state([]);
  let sectors: SectorPerformance[] = $state([]);
  let watchlists: Watchlist[] = $state([]);
  let heatmapData: HeatmapNode[] = $state([]);
  let spxHistory: OHLCBar[] = $state([]);
  let btcHistory: OHLCBar[] = $state([]);
  let loading = $state(true);

  $effect(() => {
    loadData();
  });

  async function loadData() {
    try {
      const [q, g, l, s, w, hm, spx, btc] = await Promise.all([
        getQuotes(['^SPX', '^NDX', '^DJI', '^VIX', 'BTC-USD', 'GC=F']),
        getMovers('gainers', 5),
        getMovers('losers', 5),
        getSectorPerformance(),
        getWatchlists(),
        getHeatmapData(),
        getOHLC('^SPX', '1D', 90),
        getOHLC('BTC-USD', '1D', 90),
      ]);
      indexQuotes = q;
      gainers = g;
      losers = l;
      sectors = s;
      watchlists = w;
      heatmapData = hm;
      spxHistory = spx;
      btcHistory = btc;
    } catch (err) {
      console.error('Failed to load dashboard data:', err);
    } finally {
      loading = false;
    }
  }

  // Subscribe index symbols to live feed
  const INDEX_SYMBOLS = ['^SPX', '^NDX', '^DJI', '^VIX', 'BTC-USD', 'GC=F'];
  $effect(() => {
    priceStream.subscribe(INDEX_SYMBOLS);
    return () => priceStream.unsubscribe(INDEX_SYMBOLS);
  });

  // Merge REST quotes with live ticks
  let liveIndexQuotes = $derived(
    indexQuotes.map((q) => {
      const tick = priceStream.ticks.get(q.symbol);
      if (!tick) return q;
      return {
        ...q,
        price: tick.price,
        change: tick.change,
        changePct: tick.changePct,
        volume: tick.volume,
      };
    }),
  );

  let defaultWatchlist = $derived(watchlists[0] ?? null);
</script>

{#if loading}
  <div class="space-y-0.5">
    <div class="grid grid-cols-2 gap-0.5 md:grid-cols-3 lg:grid-cols-6">
      {#each Array(6) as _, i}
        <div class="border border-border bg-surface-1 p-3 panel-enter" style:animation-delay="{i * 40}ms">
          <LoadingSkeleton variant="text" lines={3} />
        </div>
      {/each}
    </div>
    <div class="grid grid-cols-1 gap-0.5 lg:grid-cols-3">
      {#each Array(3) as _}
        <div class="border border-border bg-surface-1 p-4">
          <LoadingSkeleton variant="text" lines={8} />
        </div>
      {/each}
    </div>
  </div>
{:else}
  <div class="space-y-0.5">
    <!-- Macro indicators -->
    <MacroStrip />

    <!-- Index cards row -->
    <div class="grid grid-cols-2 gap-0.5 md:grid-cols-3 lg:grid-cols-6">
      {#each liveIndexQuotes as quote, i}
        <a
          href="/markets/{encodeURIComponent(quote.symbol)}"
          class="border border-border bg-surface-1 p-3 hover:amber-glow-subtle transition-shadow panel-enter"
          style:animation-delay="{i * 40}ms"
        >
          <div class="text-xs text-text-muted">{quote.name}</div>
          <div class="mt-1 font-mono text-lg tabular-nums text-text-primary">
            {formatPrice(quote.price)}
          </div>
          <div
            class="mt-0.5 font-mono text-sm tabular-nums"
            class:text-gain={quote.changePct >= 0}
            class:text-loss={quote.changePct < 0}
          >
            {formatPercent(quote.changePct)}
          </div>
        </a>
      {/each}
    </div>

    <!-- Main panels: 3 columns on wide, stacked on narrow -->
    <PanelGrid cols={3}>
      <!-- Left: Movers + Watchlist stacked -->
      <div class="space-y-0.5">
        <Panel title="Top Movers" delay={60}>
          {#snippet children()}
            <div class="p-3">
              <div class="mb-3">
                <h3 class="mb-2 text-xs font-medium text-gain">Gainers</h3>
                <div class="space-y-0.5">
                  {#each gainers as mover}
                    <a
                      href="/markets/{encodeURIComponent(mover.symbol)}"
                      class="flex items-center justify-between px-2 py-1.5 hover:bg-surface-2 transition-colors"
                    >
                      <div>
                        <span class="text-sm font-medium text-text-primary">{mover.symbol}</span>
                        <span class="ml-2 text-xs text-text-muted">{mover.name}</span>
                      </div>
                      <span class="font-mono text-sm tabular-nums text-gain">
                        {formatPercent(mover.changePct)}
                      </span>
                    </a>
                  {/each}
                </div>
              </div>
              <div>
                <h3 class="mb-2 text-xs font-medium text-loss">Losers</h3>
                <div class="space-y-0.5">
                  {#each losers as mover}
                    <a
                      href="/markets/{encodeURIComponent(mover.symbol)}"
                      class="flex items-center justify-between px-2 py-1.5 hover:bg-surface-2 transition-colors"
                    >
                      <div>
                        <span class="text-sm font-medium text-text-primary">{mover.symbol}</span>
                        <span class="ml-2 text-xs text-text-muted">{mover.name}</span>
                      </div>
                      <span class="font-mono text-sm tabular-nums text-loss">
                        {formatPercent(mover.changePct)}
                      </span>
                    </a>
                  {/each}
                </div>
              </div>
            </div>
          {/snippet}
        </Panel>

        {#if defaultWatchlist}
          <Panel title="Watchlist" delay={100}>
            {#snippet children()}
              <WatchlistTable watchlist={defaultWatchlist} />
            {/snippet}
          </Panel>
        {/if}
      </div>

      <!-- Center: News -->
      <Panel title="Latest News" delay={120}>
        {#snippet children()}
          <NewsFeed compact maxHeight="500px" />
        {/snippet}
      </Panel>

      <!-- Right: Sectors + Breadth -->
      <div class="space-y-0.5">
        <Panel title="Sector Performance" delay={180}>
          {#snippet children()}
            <div class="p-3 space-y-0.5">
              {#each sectors.toSorted((a, b) => b.changePct - a.changePct) as sector}
                <div class="flex items-center justify-between px-2 py-1.5">
                  <span class="text-sm text-text-secondary">{sector.sector}</span>
                  <div class="flex items-center gap-2">
                    <div class="h-1.5 w-16 overflow-hidden rounded-sm bg-surface-3">
                      <div
                        class="h-full rounded-sm transition-all"
                        class:bg-gain={sector.changePct >= 0}
                        class:bg-loss={sector.changePct < 0}
                        style:width="{Math.min(Math.abs(sector.changePct) * 20, 100)}%"
                      ></div>
                    </div>
                    <span
                      class="w-16 text-right font-mono text-sm tabular-nums"
                      class:text-gain={sector.changePct >= 0}
                      class:text-loss={sector.changePct < 0}
                    >
                      {formatPercent(sector.changePct)}
                    </span>
                  </div>
                </div>
              {/each}
            </div>
          {/snippet}
        </Panel>

        <Panel title="Market Breadth" delay={200}>
          {#snippet children()}
            <MarketBreadth />
          {/snippet}
        </Panel>
      </div>
    </PanelGrid>

    <!-- Bottom row: visualizations -->
    <PanelGrid cols={2}>
      <!-- Market Heatmap -->
      <Panel title="Market Heatmap" delay={220}>
        {#snippet children()}
          {#if heatmapData.length > 0}
            <HeatmapChart data={heatmapData} height="360px" />
          {/if}
        {/snippet}
      </Panel>

      <!-- Trend Charts -->
      <div class="border border-border bg-surface-1 panel-enter" style:animation-delay="260ms">
        <TabGroup
          tabs={[
            { id: 'spx', label: 'S&P 500' },
            { id: 'btc', label: 'Bitcoin' },
          ]}
        >
          {#snippet children(tab)}
            <div class="p-2">
              {#if tab === 'spx' && spxHistory.length > 0}
                <AreaChart data={spxHistory} label="S&P 500" height="320px" />
              {:else if tab === 'btc' && btcHistory.length > 0}
                <AreaChart data={btcHistory} label="BTC-USD" height="320px" />
              {:else}
                <div class="flex items-center justify-center h-[320px] text-text-muted text-sm">Loading...</div>
              {/if}
            </div>
          {/snippet}
        </TabGroup>
      </div>
    </PanelGrid>

    <!-- Performance comparison table -->
    <Panel title="Performance Comparison" delay={300}>
      {#snippet children()}
        <PerformanceTable maxHeight="500px" />
      {/snippet}
    </Panel>
  </div>
{/if}
