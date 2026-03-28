<script lang="ts">
  import { getMacroIndicators } from '$lib/api/economic';
  import { TrendingUp, TrendingDown } from 'lucide-svelte';
  import type { MacroIndicator } from '@middling/shared';
  import { relativeTime } from '@middling/shared';
  import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';

  interface Props {
    indicators?: MacroIndicator[];
  }

  let { indicators: externalIndicators }: Props = $props();

  let fetched: MacroIndicator[] = $state([]);
  let loading = $state(true);

  $effect(() => {
    if (externalIndicators) {
      fetched = externalIndicators;
      loading = false;
      return;
    }
    getMacroIndicators()
      .then((d) => { fetched = d; })
      .catch((err) => console.error('MacroStrip fetch failed:', err))
      .finally(() => { loading = false; });
  });

  let items = $derived(externalIndicators ?? fetched);
</script>

{#if loading}
  <div class="grid grid-cols-2 gap-0.5 md:grid-cols-3 lg:grid-cols-6">
    {#each Array(6) as _}
      <div class="border border-border bg-surface-1 p-3">
        <LoadingSkeleton variant="text" lines={3} />
      </div>
    {/each}
  </div>
{:else}
  <div class="grid grid-cols-2 gap-0.5 md:grid-cols-3 lg:grid-cols-6">
    {#each items as ind, i}
      <div
        class="border border-border bg-surface-1 p-3 panel-enter"
        style:animation-delay="{i * 30}ms"
      >
        <div class="text-[10px] uppercase tracking-wider text-text-muted">{ind.name}</div>
        <div class="mt-1 flex items-baseline gap-2">
          <span class="font-mono text-lg tabular-nums text-text-primary">
            {ind.value}{ind.unit}
          </span>
          <span
            class="flex items-center gap-0.5 font-mono text-xs tabular-nums"
            class:text-gain={ind.change > 0}
            class:text-loss={ind.change < 0}
            class:text-unchanged={ind.change === 0}
          >
            {#if ind.change > 0}
              <TrendingUp size={10} strokeWidth={1.5} />
            {:else if ind.change < 0}
              <TrendingDown size={10} strokeWidth={1.5} />
            {/if}
            {ind.change >= 0 ? '+' : ''}{ind.change.toFixed(2)}{ind.unit}
          </span>
        </div>
        <div class="mt-0.5 text-[10px] text-text-muted">
          prev: {ind.previousValue}{ind.unit} · {relativeTime(ind.updatedAt)}
        </div>
      </div>
    {/each}
  </div>
{/if}
