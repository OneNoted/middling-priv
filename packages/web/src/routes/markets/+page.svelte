<script lang="ts">
  import { getQuotes } from '$lib/api/market';
  import { priceStream } from '$lib/stores/websocket.svelte';
  import Panel from '$lib/components/layout/Panel.svelte';
  import TabGroup from '$lib/components/layout/TabGroup.svelte';
  import MiniChart from '$lib/components/charts/MiniChart.svelte';
  import { keyboardNav } from '$lib/actions/keyboard-nav';
  import {
    EQUITIES, CRYPTO, FOREX, COMMODITIES, INDICES, ALL_SYMBOLS,
    formatPrice, formatPercent, formatVolume,
  } from '@middling/shared';
  import type { Quote, SymbolInfo } from '@middling/shared';

  const TABS = [
    { id: 'all', label: 'All' },
    { id: 'equity', label: 'Equities' },
    { id: 'crypto', label: 'Crypto' },
    { id: 'forex', label: 'Forex' },
    { id: 'commodity', label: 'Commodities' },
    { id: 'index', label: 'Indices' },
  ];

  const SYMBOL_MAP: Record<string, SymbolInfo[]> = {
    all: ALL_SYMBOLS,
    equity: EQUITIES,
    crypto: CRYPTO,
    forex: FOREX,
    commodity: COMMODITIES,
    index: INDICES,
  };

  let activeTab = $state('all');
  let quotes: Map<string, Quote> = $state(new Map());
  let loading = $state(true);
  let filter = $state('');

  // Load all quotes
  $effect(() => {
    getQuotes(ALL_SYMBOLS.map((s) => s.symbol)).then((q) => {
      const map = new Map<string, Quote>();
      for (const quote of q) map.set(quote.symbol, quote);
      quotes = map;
      loading = false;
    });

    // Subscribe all symbols for live updates
    const allSyms = ALL_SYMBOLS.map((s) => s.symbol);
    priceStream.subscribe(allSyms);
    return () => priceStream.unsubscribe(allSyms);
  });

  // Filtered + live-merged list
  let visibleSymbols = $derived.by(() => {
    let syms = SYMBOL_MAP[activeTab] ?? ALL_SYMBOLS;
    if (filter.trim()) {
      const q = filter.toLowerCase();
      syms = syms.filter(
        (s) => s.symbol.toLowerCase().includes(q) || s.name.toLowerCase().includes(q),
      );
    }
    return syms;
  });

  function getPrice(symbol: string): number {
    const tick = priceStream.ticks.get(symbol);
    if (tick) return tick.price;
    return quotes.get(symbol)?.price ?? 0;
  }

  function getChangePct(symbol: string): number {
    const tick = priceStream.ticks.get(symbol);
    if (tick) return tick.changePct;
    return quotes.get(symbol)?.changePct ?? 0;
  }

  function getVolume(symbol: string): number {
    const tick = priceStream.ticks.get(symbol);
    if (tick) return tick.volume;
    return quotes.get(symbol)?.volume ?? 0;
  }
</script>

<div class="space-y-0.5">
  <!-- Filter bar -->
  <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 panel-enter">
    <div class="flex items-center gap-3 px-4 py-2">
      <input
        bind:value={filter}
        type="text"
        placeholder="Filter symbols..."
        class="flex-1 bg-transparent text-sm text-text-primary placeholder:text-text-muted outline-none"
      />
      <span class="text-xs text-text-muted font-mono">{visibleSymbols.length} symbols</span>
    </div>
  </div>

  <!-- Table -->
  <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 panel-enter" style:animation-delay="40ms">
    <TabGroup tabs={TABS} bind:active={activeTab} keyboardEnabled>
      {#snippet children(tab)}
        <!-- Table header -->
        <div class="flex items-center gap-2 px-4 py-2 border-b border-[rgba(255,255,255,0.04)] text-[10px] uppercase tracking-wider text-text-muted">
          <div class="w-24 shrink-0">Symbol</div>
          <div class="flex-1">Name</div>
          <div class="w-20 shrink-0 text-center">Trend</div>
          <div class="w-24 text-right">Price</div>
          <div class="w-20 text-right">Chg%</div>
          <div class="w-20 text-right hidden md:block">Volume</div>
          <div class="w-16 text-right hidden lg:block">Class</div>
        </div>

        <!-- Rows -->
        {#if loading}
          <div class="flex items-center justify-center py-12">
            <span class="text-text-muted text-sm">Loading...</span>
          </div>
        {:else}
          <div class="max-h-[calc(100vh-240px)] overflow-y-auto" use:keyboardNav={{ itemSelector: 'a' }}>
            {#each visibleSymbols as info}
              {@const price = getPrice(info.symbol)}
              {@const changePct = getChangePct(info.symbol)}
              {@const volume = getVolume(info.symbol)}
              {@const isGain = changePct >= 0}
              {@const spark = priceStream.getHistory(info.symbol)}
              <a
                href="/markets/{encodeURIComponent(info.symbol)}"
                class="flex items-center gap-2 px-4 py-2 hover:bg-surface-2 transition-colors border-b border-[rgba(255,255,255,0.02)] last:border-b-0"
              >
                <div class="w-24 shrink-0">
                  <span class="font-mono text-sm font-medium text-text-primary">{info.symbol}</span>
                </div>
                <div class="flex-1 text-sm text-text-secondary truncate">{info.name}</div>
                <div class="w-20 shrink-0 flex items-center justify-center">
                  <MiniChart data={spark.length >= 2 ? spark : [price, price]} positive={isGain} width={60} height={20} />
                </div>
                <div class="w-24 text-right font-mono text-sm tabular-nums text-text-primary">
                  {formatPrice(price)}
                </div>
                <div
                  class="w-20 text-right font-mono text-sm tabular-nums"
                  class:text-gain={isGain}
                  class:text-loss={!isGain}
                >
                  {formatPercent(changePct)}
                </div>
                <div class="w-20 text-right font-mono text-xs tabular-nums text-text-muted hidden md:block">
                  {formatVolume(volume)}
                </div>
                <div class="w-16 text-right hidden lg:block">
                  <span class="text-[10px] uppercase tracking-wider text-text-muted">{info.assetClass}</span>
                </div>
              </a>
            {/each}
          </div>
        {/if}
      {/snippet}
    </TabGroup>
  </div>
</div>
