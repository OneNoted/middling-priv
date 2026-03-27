<script lang="ts">
  import { getQuotes, getMovers } from '$lib/api/market';
  import { getNews } from '$lib/api/news';
  import { getSectorPerformance } from '$lib/api/sector';
  import { priceStream } from '$lib/stores/websocket.svelte';
  import type { Quote, Mover, NewsItem, SectorPerformance } from '@middling/shared';
  import { formatPrice, formatPercent } from '@middling/shared';

  let indexQuotes: Quote[] = $state([]);
  let gainers: Mover[] = $state([]);
  let losers: Mover[] = $state([]);
  let news: NewsItem[] = $state([]);
  let sectors: SectorPerformance[] = $state([]);
  let loading = $state(true);

  $effect(() => {
    loadData();
  });

  async function loadData() {
    try {
      const [q, g, l, n, s] = await Promise.all([
        getQuotes(['^SPX', '^NDX', '^DJI', '^VIX', 'BTC-USD', 'GC=F']),
        getMovers('gainers', 5),
        getMovers('losers', 5),
        getNews(1, 10),
        getSectorPerformance(),
      ]);
      indexQuotes = q;
      gainers = g;
      losers = l;
      news = n;
      sectors = s;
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
</script>

{#if loading}
  <div class="flex items-center justify-center py-24">
    <span class="text-text-muted text-sm">Loading dashboard...</span>
  </div>
{:else}
  <div class="space-y-0.5">
    <!-- Index cards row -->
    <div class="grid grid-cols-2 gap-0.5 md:grid-cols-3 lg:grid-cols-6">
      {#each liveIndexQuotes as quote, i}
        <a
          href="/markets/{encodeURIComponent(quote.symbol)}"
          class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-3 hover:amber-glow-subtle transition-shadow panel-enter"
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

    <!-- Main grid: movers + news + sectors -->
    <div class="grid grid-cols-1 gap-0.5 lg:grid-cols-3">
      <!-- Top Movers -->
      <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4 panel-enter" style:animation-delay="60ms">
        <h2 class="mb-3 text-xs font-semibold uppercase tracking-wider text-amber">Top Movers</h2>

        <div class="mb-3">
          <h3 class="mb-2 text-xs font-medium text-gain">Gainers</h3>
          <div class="space-y-1">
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
          <div class="space-y-1">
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

      <!-- News Feed -->
      <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4 panel-enter" style:animation-delay="120ms">
        <h2 class="mb-3 text-xs font-semibold uppercase tracking-wider text-amber">Latest News</h2>
        <div class="space-y-3">
          {#each news as item}
            <div class="border-b border-[rgba(255,255,255,0.04)] pb-2 last:border-b-0">
              <div class="text-sm leading-tight text-text-primary">{item.headline}</div>
              <div class="mt-1 flex items-center gap-2 text-xs text-text-muted">
                <span
                  class="h-1.5 w-1.5 rounded-full"
                  class:bg-gain={item.sentiment === 'positive'}
                  class:bg-loss={item.sentiment === 'negative'}
                  class:bg-unchanged={item.sentiment === 'neutral'}
                ></span>
                <span>{item.source}</span>
                <span class="text-text-muted">·</span>
                <span>{new Date(item.publishedAt).toLocaleDateString()}</span>
              </div>
            </div>
          {/each}
        </div>
      </div>

      <!-- Sector Performance -->
      <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4 panel-enter" style:animation-delay="180ms">
        <h2 class="mb-3 text-xs font-semibold uppercase tracking-wider text-amber">Sector Performance</h2>
        <div class="space-y-1">
          {#each sectors.sort((a, b) => b.changePct - a.changePct) as sector}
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
      </div>
    </div>
  </div>
{/if}
