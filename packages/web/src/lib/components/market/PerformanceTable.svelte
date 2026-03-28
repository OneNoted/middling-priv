<script lang="ts">
  import { goto } from '$app/navigation';
  import { getPerformance } from '$lib/api/market';
  import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';
  import { ChevronUp, ChevronDown } from 'lucide-svelte';
  import type { SymbolPerformance, ReturnPeriod } from '@middling/shared';
  import { formatPrice, formatPercent } from '@middling/shared';

  interface Props {
    symbols?: string[];
    maxHeight?: string;
  }

  let { symbols, maxHeight = '400px' }: Props = $props();

  let data: SymbolPerformance[] = $state([]);
  let loading = $state(true);
  let sortCol: ReturnPeriod | 'symbol' | 'price' = $state('symbol');
  let sortDir: 'asc' | 'desc' = $state('asc');

  const PERIODS: ReturnPeriod[] = ['1D', '1W', '1M', '3M', 'YTD'];

  $effect(() => {
    getPerformance(symbols)
      .then((d) => { data = d; })
      .catch((err) => console.error('Performance fetch failed:', err))
      .finally(() => { loading = false; });
  });

  function toggleSort(col: ReturnPeriod | 'symbol' | 'price') {
    if (sortCol === col) {
      sortDir = sortDir === 'asc' ? 'desc' : 'asc';
    } else {
      sortCol = col;
      sortDir = col === 'symbol' ? 'asc' : 'desc';
    }
  }

  let sorted = $derived.by(() => {
    const copy = [...data];
    copy.sort((a, b) => {
      let cmp: number;
      if (sortCol === 'symbol') cmp = a.symbol.localeCompare(b.symbol);
      else if (sortCol === 'price') cmp = a.price - b.price;
      else cmp = a.returns[sortCol] - b.returns[sortCol];
      return sortDir === 'asc' ? cmp : -cmp;
    });
    return copy;
  });
</script>

{#if loading}
  <div class="p-3">
    {#each Array(8) as _}
      <LoadingSkeleton variant="row" />
    {/each}
  </div>
{:else}
  <div class="overflow-x-auto overflow-y-auto" style:max-height={maxHeight}>
    <table class="w-full text-sm">
      <thead class="sticky top-0 bg-surface-1 z-10">
        <tr class="border-b border-border-subtle">
          <th class="text-left px-3 py-2">
            <button
              class="text-[10px] uppercase tracking-wider text-text-muted hover:text-text-primary transition-colors flex items-center gap-1"
              onclick={() => toggleSort('symbol')}
            >
              Symbol
              {#if sortCol === 'symbol'}
                {#if sortDir === 'asc'}<ChevronUp size={10} />{:else}<ChevronDown size={10} />{/if}
              {/if}
            </button>
          </th>
          <th class="text-right px-3 py-2">
            <button
              class="text-[10px] uppercase tracking-wider text-text-muted hover:text-text-primary transition-colors flex items-center gap-1 ml-auto"
              onclick={() => toggleSort('price')}
            >
              Price
              {#if sortCol === 'price'}
                {#if sortDir === 'asc'}<ChevronUp size={10} />{:else}<ChevronDown size={10} />{/if}
              {/if}
            </button>
          </th>
          {#each PERIODS as period}
            <th class="text-right px-3 py-2">
              <button
                class="text-[10px] uppercase tracking-wider hover:text-text-primary transition-colors flex items-center gap-1 ml-auto"
                class:text-amber={sortCol === period}
                class:text-text-muted={sortCol !== period}
                onclick={() => toggleSort(period)}
              >
                {period}
                {#if sortCol === period}
                  {#if sortDir === 'asc'}<ChevronUp size={10} />{:else}<ChevronDown size={10} />{/if}
                {/if}
              </button>
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each sorted as row}
          <tr
            class="border-b border-border-faint hover:bg-surface-2 transition-colors cursor-pointer"
            onclick={() => goto(`/markets/${encodeURIComponent(row.symbol)}`)}
          >
            <td class="px-3 py-2">
              <div class="font-mono text-sm font-medium text-text-primary">{row.symbol}</div>
              <div class="text-[10px] text-text-muted">{row.name}</div>
            </td>
            <td class="px-3 py-2 text-right font-mono tabular-nums text-text-primary">
              {formatPrice(row.price)}
            </td>
            {#each PERIODS as period}
              {@const val = row.returns[period]}
              {@const isGain = val >= 0}
              <td
                class="px-3 py-2 text-right font-mono text-sm tabular-nums"
                class:text-gain={isGain}
                class:text-loss={!isGain}
                class:bg-gain-bg={isGain}
                class:bg-loss-bg={!isGain}
              >
                {formatPercent(val)}
              </td>
            {/each}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{/if}
