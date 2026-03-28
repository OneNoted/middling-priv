<script lang="ts">
  import { getMarketBreadth } from '$lib/api/market';
  import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';
  import type { MarketBreadth } from '@middling/shared';

  let data: MarketBreadth | null = $state(null);
  let loading = $state(true);

  $effect(() => {
    getMarketBreadth()
      .then((d) => { data = d; })
      .catch((err) => console.error('MarketBreadth fetch failed:', err))
      .finally(() => { loading = false; });
  });

  let pcLabel = $derived.by(() => {
    if (!data) return '';
    if (data.putCallRatio < 0.7) return 'Bullish';
    if (data.putCallRatio > 1.0) return 'Bearish';
    return 'Neutral';
  });
</script>

{#if loading || !data}
  <div class="p-3">
    <LoadingSkeleton variant="text" lines={6} />
  </div>
{:else}
  <div class="p-3 space-y-4">
    <!-- Advance / Decline -->
    <div>
      <div class="flex items-center justify-between mb-1.5">
        <span class="text-xs text-gain font-mono">{data.advancers} Adv</span>
        <span class="text-[10px] text-text-muted">A/D Ratio: {data.advanceDeclineRatio}</span>
        <span class="text-xs text-loss font-mono">{data.decliners} Dec</span>
      </div>
      <div class="h-2 flex overflow-hidden bg-surface-3">
        <div class="bg-gain transition-all" style:width="{data.breadthPct}%"></div>
        <div class="bg-loss flex-1"></div>
      </div>
      {#if data.unchanged > 0}
        <div class="mt-1 text-[10px] text-text-muted text-center">{data.unchanged} unchanged</div>
      {/if}
    </div>

    <!-- New Highs / Lows -->
    <div>
      <div class="text-[10px] uppercase tracking-wider text-text-muted mb-1.5">52-Week Highs / Lows</div>
      <div class="flex items-center justify-between">
        <div class="flex items-center gap-2">
          <span class="font-mono text-lg tabular-nums text-gain">{data.newHighs}</span>
          <span class="text-[10px] text-text-muted">Highs</span>
        </div>
        <div class="h-1.5 flex-1 mx-4 flex overflow-hidden bg-surface-3">
          <div class="bg-gain transition-all" style:width="{(data.newHighs / Math.max(data.newHighs + data.newLows, 1)) * 100}%"></div>
          <div class="bg-loss flex-1"></div>
        </div>
        <div class="flex items-center gap-2">
          <span class="text-[10px] text-text-muted">Lows</span>
          <span class="font-mono text-lg tabular-nums text-loss">{data.newLows}</span>
        </div>
      </div>
    </div>

    <!-- Put/Call Ratio -->
    <div class="flex items-center justify-between">
      <div>
        <div class="text-[10px] uppercase tracking-wider text-text-muted">Put/Call Ratio</div>
        <div
          class="font-mono text-xl tabular-nums mt-0.5"
          class:text-gain={data.putCallRatio < 0.7}
          class:text-loss={data.putCallRatio > 1.0}
          class:text-text-primary={data.putCallRatio >= 0.7 && data.putCallRatio <= 1.0}
        >
          {data.putCallRatio.toFixed(2)}
        </div>
      </div>
      <span
        class="text-xs font-medium px-2 py-0.5 border border-border"
        class:text-gain={data.putCallRatio < 0.7}
        class:text-loss={data.putCallRatio > 1.0}
        class:text-text-secondary={data.putCallRatio >= 0.7 && data.putCallRatio <= 1.0}
      >
        {pcLabel}
      </span>
    </div>

    <!-- Overall Breadth -->
    <div class="flex items-center justify-between border-t border-border-subtle pt-3">
      <div class="text-[10px] uppercase tracking-wider text-text-muted">Market Breadth</div>
      <span
        class="font-mono text-lg tabular-nums"
        class:text-gain={data.breadthPct > 60}
        class:text-loss={data.breadthPct < 40}
        class:text-text-primary={data.breadthPct >= 40 && data.breadthPct <= 60}
      >
        {data.breadthPct.toFixed(1)}%
      </span>
    </div>
  </div>
{/if}
