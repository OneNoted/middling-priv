<script lang="ts">
  import { page } from '$app/stores';
  import { getQuote, getOHLC } from '$lib/api/market';
  import { getNewsForSymbol } from '$lib/api/news';
  import TradingChart from '$lib/components/charts/TradingChart.svelte';
  import PriceDisplay from '$lib/components/ui/PriceDisplay.svelte';
  import PercentBadge from '$lib/components/ui/PercentBadge.svelte';
  import { priceStream } from '$lib/stores/websocket.svelte';
  import { ArrowLeft, Clock, Radio } from 'lucide-svelte';
  import type { Quote, OHLCBar, Interval, NewsItem } from '@middling/shared';
  import { formatPrice, formatVolume, formatCurrencyCompact, relativeTime } from '@middling/shared';

  let symbol = $derived($page.params.symbol ?? '');
  let quote: Quote | null = $state(null);
  let ohlcData: OHLCBar[] = $state([]);
  let news: NewsItem[] = $state([]);
  let selectedInterval: Interval = $state('1D');
  let loading = $state(true);
  let chartComponent = $state<TradingChart | undefined>(undefined);

  const QUICK_INTERVALS: { value: Interval; label: string }[] = [
    { value: '1m', label: '1m' },
    { value: '5m', label: '5m' },
    { value: '15m', label: '15m' },
    { value: '1h', label: '1H' },
    { value: '4h', label: '4H' },
    { value: '1D', label: '1D' },
    { value: '1W', label: '1W' },
    { value: '1M', label: '1M' },
  ];

  // Load data whenever symbol or interval changes
  $effect(() => {
    if (symbol) loadData(symbol, selectedInterval);
  });

  async function loadData(sym: string, interval: Interval) {
    loading = true;
    try {
      const [q, bars, n] = await Promise.all([
        getQuote(sym),
        getOHLC(sym, interval),
        getNewsForSymbol(sym),
      ]);
      quote = q;
      ohlcData = bars;
      news = n;
    } catch (err) {
      console.error('Failed to load symbol data:', err);
    } finally {
      loading = false;
    }
  }

  // WebSocket live price subscription
  $effect(() => {
    if (!symbol) return;
    priceStream.subscribe([symbol]);
    return () => priceStream.unsubscribe([symbol]);
  });

  // Merge REST quote with live ticks
  let liveTick = $derived(priceStream.ticks.get(symbol));
  let liveQuote = $derived.by((): Quote | null => {
    if (!quote) return null;
    if (!liveTick) return quote;
    return {
      ...quote,
      price: liveTick.price,
      change: liveTick.change,
      changePct: liveTick.changePct,
      volume: liveTick.volume,
      high: Math.max(quote.high, liveTick.price),
      low: Math.min(quote.low, liveTick.price),
      timestamp: liveTick.timestamp,
    };
  });

  // Crosshair hover state
  let crosshairPrice: number | null = $state(null);

  function handleCrosshairMove(price: number | null) {
    crosshairPrice = price;
  }

  // Display price: crosshair value or live quote
  let displayPrice = $derived.by(() => {
    if (crosshairPrice !== null) return crosshairPrice;
    if (liveQuote) return liveQuote.price;
    return 0;
  });
</script>

<div class="space-y-0.5">
  <!-- Quote header -->
  <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4 panel-enter">
    <div class="flex items-start justify-between">
      <div>
        <!-- Back + symbol name -->
        <div class="flex items-center gap-3 mb-2">
          <a href="/markets" class="text-text-muted hover:text-amber transition-colors">
            <ArrowLeft size={16} strokeWidth={1.5} />
          </a>
          <h1 class="text-xs font-semibold uppercase tracking-widest text-amber">
            {symbol}
          </h1>
          {#if quote}
            <span class="text-sm text-text-secondary">{quote.name}</span>
            <span class="text-[10px] uppercase tracking-wider text-text-muted px-1.5 py-0.5 border border-[rgba(255,255,255,0.06)]">{quote.assetClass}</span>
          {/if}
        </div>

        <!-- Price display -->
        {#if liveQuote}
          <PriceDisplay
            price={displayPrice}
            change={liveQuote.change}
            changePct={liveQuote.changePct}
            size="lg"
          />
        {/if}
      </div>

      <!-- OHLV stats -->
      {#if liveQuote}
        <div class="grid grid-cols-2 gap-x-8 gap-y-1 text-right" style:animation-delay="60ms">
          <div>
            <div class="text-[10px] uppercase tracking-wider text-text-muted">Open</div>
            <div class="font-mono text-sm tabular-nums text-text-primary">{formatPrice(liveQuote.open)}</div>
          </div>
          <div>
            <div class="text-[10px] uppercase tracking-wider text-text-muted">Prev Close</div>
            <div class="font-mono text-sm tabular-nums text-text-primary">{formatPrice(liveQuote.previousClose)}</div>
          </div>
          <div>
            <div class="text-[10px] uppercase tracking-wider text-text-muted">High</div>
            <div class="font-mono text-sm tabular-nums text-gain">{formatPrice(liveQuote.high)}</div>
          </div>
          <div>
            <div class="text-[10px] uppercase tracking-wider text-text-muted">Low</div>
            <div class="font-mono text-sm tabular-nums text-loss">{formatPrice(liveQuote.low)}</div>
          </div>
          <div>
            <div class="text-[10px] uppercase tracking-wider text-text-muted">Volume</div>
            <div class="font-mono text-sm tabular-nums text-text-primary">{formatVolume(liveQuote.volume)}</div>
          </div>
          {#if liveQuote.marketCap}
            <div>
              <div class="text-[10px] uppercase tracking-wider text-text-muted">Mkt Cap</div>
              <div class="font-mono text-sm tabular-nums text-text-primary">{formatCurrencyCompact(liveQuote.marketCap)}</div>
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </div>

  <!-- Chart panel -->
  <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 panel-enter" style:animation-delay="40ms">
    <!-- Interval selector bar -->
    <div class="flex items-center justify-between border-b border-[rgba(255,255,255,0.04)] px-4 py-2">
      <div class="flex items-center gap-1">
        {#each QUICK_INTERVALS as interval}
          <button
            class="px-2.5 py-1 text-xs font-mono transition-colors"
            class:text-amber={selectedInterval === interval.value}
            class:bg-amber-dim={selectedInterval === interval.value}
            class:text-text-muted={selectedInterval !== interval.value}
            class:hover:text-text-primary={selectedInterval !== interval.value}
            onclick={() => selectedInterval = interval.value}
          >
            {interval.label}
          </button>
        {/each}
      </div>
      <div class="flex items-center gap-3 text-xs text-text-muted">
        <span class="font-mono">{selectedInterval}</span>
        {#if priceStream.connected}
          <div class="flex items-center gap-1.5 text-amber">
            <Radio size={10} strokeWidth={1.5} class="animate-pulse" />
            <span class="text-[10px] uppercase tracking-wider">Live</span>
          </div>
        {/if}
      </div>
    </div>

    <!-- Chart -->
    <div class="p-0">
      {#if ohlcData.length > 0}
        <TradingChart
          bind:this={chartComponent}
          data={ohlcData}
          height={480}
          onCrosshairMove={handleCrosshairMove}
        />
      {:else if loading}
        <div class="flex items-center justify-center h-[480px]">
          <span class="text-text-muted text-sm">Loading chart...</span>
        </div>
      {:else}
        <div class="flex items-center justify-center h-[480px]">
          <span class="text-text-muted text-sm">No data available</span>
        </div>
      {/if}
    </div>
  </div>

  <!-- Bottom row: news for this symbol -->
  {#if news.length > 0}
    <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4 panel-enter" style:animation-delay="80ms">
      <h2 class="text-xs font-semibold uppercase tracking-wider text-amber mb-3">Related News</h2>
      <div class="grid grid-cols-1 md:grid-cols-2 gap-3">
        {#each news.slice(0, 6) as item}
          <div class="border-b border-[rgba(255,255,255,0.04)] pb-2 last:border-b-0 md:border-b-0 md:pb-0">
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
              <span>{relativeTime(item.publishedAt)}</span>
            </div>
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>
