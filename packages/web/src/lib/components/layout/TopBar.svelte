<script lang="ts">
  import { isMarketOpen, formatTimestamp } from '@middling/shared';
  import { openSearch } from '../market/SymbolSearch.svelte';
  import { Search } from 'lucide-svelte';
  import QuoteStrip from '../market/QuoteStrip.svelte';

  let now = $state(Date.now());
  let marketOpen = $state(isMarketOpen());

  $effect(() => {
    const interval = setInterval(() => {
      now = Date.now();
    }, 1000);
    return () => clearInterval(interval);
  });

  $effect(() => {
    marketOpen = isMarketOpen();
    const interval = setInterval(() => {
      marketOpen = isMarketOpen();
    }, 60_000);
    return () => clearInterval(interval);
  });
</script>

<header class="flex flex-col border-b border-border bg-surface-1">
  <!-- Zone 1: Command bar -->
  <div class="flex h-9 items-center px-4 gap-4">
    <!-- Left: Market session indicator -->
    <div class="hidden sm:flex items-center gap-2 shrink-0">
      <span
        class="h-1.5 w-1.5 rounded-full"
        class:bg-gain={marketOpen}
        class:bg-loss={!marketOpen}
        class:animate-pulse={marketOpen}
      ></span>
      <span class="text-[11px] text-text-secondary whitespace-nowrap">
        {marketOpen ? 'US Markets Open' : 'US Markets Closed'}
      </span>
    </div>

    <!-- Center: Wide search trigger -->
    <button
      onclick={openSearch}
      class="flex-1 max-w-[480px] mx-auto flex h-7 items-center gap-2.5 border border-border bg-surface-0 px-3 text-text-muted cursor-pointer hover:amber-glow-subtle hover:border-amber/30 transition-all"
    >
      <Search size={14} strokeWidth={1.5} class="text-text-muted shrink-0" />
      <span class="text-[12px] font-mono text-text-muted flex-1 text-left">
        Search symbols, navigate...
      </span>
      <kbd class="border border-border-strong px-1.5 py-0.5 text-[10px] text-amber font-mono">/</kbd>
    </button>

    <!-- Right: Clock + Live -->
    <div class="flex items-center gap-3 shrink-0">
      <span class="font-mono text-xs tabular-nums text-text-secondary">
        {formatTimestamp(now)}
      </span>
      <div class="flex items-center gap-1.5">
        <span class="h-1.5 w-1.5 rounded-full bg-amber animate-pulse"></span>
        <span class="text-[10px] text-text-muted">Live</span>
      </div>
    </div>
  </div>

  <!-- Zone 2: Ticker strip -->
  <div class="h-7 overflow-hidden border-t border-border-subtle px-4 flex items-center">
    <QuoteStrip />
  </div>
</header>
