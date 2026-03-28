<script lang="ts">
  import EconomicCalendar from '$lib/components/economic/EconomicCalendar.svelte';
  import Panel from '$lib/components/layout/Panel.svelte';
  import PanelGrid from '$lib/components/layout/PanelGrid.svelte';
  import TabGroup from '$lib/components/layout/TabGroup.svelte';
  import { getMacroIndicators } from '$lib/api/economic';
  import { TrendingUp, TrendingDown } from 'lucide-svelte';
  import type { MacroIndicator } from '@middling/shared';
  import { relativeTime } from '@middling/shared';

  let indicators: MacroIndicator[] = $state([]);

  $effect(() => {
    getMacroIndicators().then((d) => (indicators = d));
  });

  const IMPORTANCE_TABS = [
    { id: 'all', label: 'All' },
    { id: 'high', label: 'High Impact' },
    { id: 'medium', label: 'Medium' },
    { id: 'low', label: 'Low' },
  ];

  let activeImportance = $state('all');
</script>

<div class="space-y-0.5">
  <!-- Macro indicators strip -->
  {#if indicators.length > 0}
    <div class="grid grid-cols-2 gap-0.5 md:grid-cols-3 lg:grid-cols-6">
      {#each indicators as ind, i}
        <div
          class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-3 panel-enter"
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

  <!-- Calendar -->
  <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 panel-enter" style:animation-delay="80ms">
    <TabGroup tabs={IMPORTANCE_TABS} bind:active={activeImportance}>
      {#snippet children(tab)}
        <EconomicCalendar
          importance={tab === 'all' ? undefined : tab}
          maxHeight="calc(100vh - 320px)"
        />
      {/snippet}
    </TabGroup>
  </div>
</div>
