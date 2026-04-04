<script lang="ts">
  import type { CountryIndicator, OHLCBar } from '@middling/shared';
  import { formatIndicatorValue, relativeTime } from '@middling/shared';
  import { getIndicatorHistory } from '$lib/api/economy';
  import { TrendingUp, TrendingDown, Minus, ChevronRight } from 'lucide-svelte';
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

  // Magnitude bar: how far is the change relative to the value?
  let changeMagnitude = $derived.by(() => {
    if (indicator.previousValue === 0) return 0;
    const pct = Math.abs(indicator.change / indicator.previousValue) * 100;
    return Math.min(pct * 8, 100); // Scale up for visibility, cap at 100%
  });
</script>

<button
  onclick={ontoggle}
  class="group relative border border-border bg-surface-1 text-left panel-enter cursor-pointer transition-all duration-150 overflow-hidden
    hover:border-border-strong hover:shadow-[0_1px_8px_rgba(0,0,0,0.3)]"
  class:col-span-full={expanded}
  class:border-amber={expanded}
  class:bg-surface-0={expanded}
  style:animation-delay="{delay}ms"
>
  <!-- Content -->
  <div class="p-3">
    <div class="flex items-start justify-between gap-2">
      <div class="min-w-0 flex-1">
        <!-- Indicator name -->
        <div class="flex items-center gap-1.5 mb-1.5">
          <span class="text-[10px] uppercase tracking-wider text-text-muted truncate">{indicator.name}</span>
          {#if expanded}
            <ChevronRight size={10} strokeWidth={1.5} class="text-amber rotate-90 shrink-0" />
          {/if}
        </div>

        <!-- Value -->
        <div class="font-mono text-xl tabular-nums text-text-primary leading-none">
          {formatIndicatorValue(indicator.value, indicator.unit)}
        </div>
      </div>

      <!-- Change badge -->
      <div class="flex flex-col items-end gap-0.5 shrink-0 mt-0.5">
        <div class="flex items-center gap-0.5 font-mono text-xs tabular-nums"
          class:text-gain={isPositive}
          class:text-loss={isNegative}
          class:text-text-muted={!isPositive && !isNegative}
        >
          {#if isPositive}
            <TrendingUp size={11} strokeWidth={2} />
            <span>+{formatIndicatorValue(indicator.change, indicator.unit)}</span>
          {:else if isNegative}
            <TrendingDown size={11} strokeWidth={2} />
            <span>{formatIndicatorValue(indicator.change, indicator.unit)}</span>
          {:else}
            <Minus size={11} strokeWidth={2} />
            <span>0.00</span>
          {/if}
        </div>
        <span class="text-[9px] font-mono text-text-muted tabular-nums">
          {relativeTime(indicator.updatedAt)}
        </span>
      </div>
    </div>

    <!-- Previous value -->
    <div class="mt-2 text-[10px] text-text-muted">
      <span class="text-[9px] uppercase tracking-wider">prev</span>
      <span class="font-mono tabular-nums ml-1">
        {formatIndicatorValue(indicator.previousValue, indicator.unit)}
      </span>
    </div>
  </div>

  <!-- Change magnitude bar — anchored to bottom -->
  {#if changeMagnitude > 0}
    <div class="h-[2px] w-full bg-surface-2">
      <div
        class="h-full transition-all duration-500"
        class:bg-gain={isPositive}
        class:bg-loss={isNegative}
        class:bg-text-muted={!isPositive && !isNegative}
        style:width="{changeMagnitude}%"
        style:opacity="0.7"
      ></div>
    </div>
  {:else}
    <div class="h-[2px] w-full bg-surface-2"></div>
  {/if}

  <!-- Expanded chart area -->
  {#if expanded}
    <div transition:slide={{ duration: 200 }} class="border-t border-border-subtle">
      <div class="p-3">
        {#if historyLoading}
          <LoadingSkeleton variant="chart" height="220px" />
        {:else if historyData && historyData.length > 0}
          <div class="mb-2 flex items-center gap-2">
            <span class="text-[9px] uppercase tracking-widest text-text-muted">5yr monthly</span>
            <div class="flex-1 h-px bg-border-subtle"></div>
            <span class="text-[9px] font-mono text-text-muted tabular-nums">
              {historyData.length} pts
            </span>
          </div>
          <AreaChart data={historyData} label={indicator.name} height="220px" />
        {:else}
          <div class="flex items-center justify-center h-[220px] text-xs text-text-muted">
            No history available
          </div>
        {/if}
      </div>
    </div>
  {/if}
</button>
