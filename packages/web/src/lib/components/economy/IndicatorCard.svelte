<script lang="ts">
  import type { CountryIndicator, OHLCBar } from '@middling/shared';
  import { formatIndicatorValue, relativeTime } from '@middling/shared';
  import { getIndicatorHistory } from '$lib/api/economy';
  import { TrendingUp, TrendingDown } from 'lucide-svelte';
  import AreaChart from '$lib/components/charts/AreaChart.svelte';
  import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';
  import { slide } from 'svelte/transition';

  interface Props {
    indicator: CountryIndicator;
    expanded?: boolean;
    delay?: number;
    ontoggle?: () => void;
  }

  let { indicator, expanded = false, delay = 0, ontoggle }: Props = $props();

  let historyData: OHLCBar[] | null = $state(null);
  let historyLoading = $state(false);

  $effect(() => {
    if (expanded && !historyData) {
      historyLoading = true;
      getIndicatorHistory(indicator.country, indicator.id)
        .then(h => {
          historyData = h.points.map(p => ({
            time: p.time,
            open: p.value,
            high: p.value,
            low: p.value,
            close: p.value,
            volume: 0,
          }));
        })
        .catch(() => {
          historyData = [];
        })
        .finally(() => {
          historyLoading = false;
        });
    }
  });

  let isPositive = $derived(indicator.change > 0);
  let isNegative = $derived(indicator.change < 0);
</script>

<button
  onclick={ontoggle}
  class="border border-border bg-surface-1 p-3 text-left panel-enter cursor-pointer hover:amber-glow-subtle transition-shadow"
  class:col-span-full={expanded}
  style:animation-delay="{delay}ms"
>
  <div class="flex items-start justify-between gap-2">
    <div class="min-w-0 flex-1">
      <div class="text-[10px] uppercase tracking-wider text-text-muted mb-1 truncate">{indicator.name}</div>
      <div class="font-mono text-lg tabular-nums text-text-primary">
        {formatIndicatorValue(indicator.value, indicator.unit)}
      </div>
    </div>
    <div class="flex items-center gap-0.5 font-mono text-xs tabular-nums shrink-0 mt-1"
      class:text-gain={isPositive}
      class:text-loss={isNegative}
      class:text-text-muted={!isPositive && !isNegative}
    >
      {#if isPositive}
        <TrendingUp size={12} strokeWidth={1.5} />
        <span>+{formatIndicatorValue(indicator.change, indicator.unit)}</span>
      {:else if isNegative}
        <TrendingDown size={12} strokeWidth={1.5} />
        <span>{formatIndicatorValue(indicator.change, indicator.unit)}</span>
      {:else}
        <span>0.00</span>
      {/if}
    </div>
  </div>

  <div class="flex items-center gap-2 mt-1.5">
    <span class="text-[10px] text-text-muted">
      prev: {formatIndicatorValue(indicator.previousValue, indicator.unit)}
    </span>
    <span class="text-[10px] text-text-muted">&middot;</span>
    <span class="text-[10px] text-text-muted">{relativeTime(indicator.updatedAt)}</span>
  </div>

  {#if expanded}
    <div transition:slide={{ duration: 200 }} class="border-t border-border-subtle mt-3 pt-3">
      {#if historyLoading}
        <LoadingSkeleton variant="chart" height="200px" />
      {:else if historyData && historyData.length > 0}
        <AreaChart data={historyData} label={indicator.name} height="200px" />
      {:else}
        <div class="text-center text-xs text-text-muted py-8">No history available</div>
      {/if}
    </div>
  {/if}
</button>
