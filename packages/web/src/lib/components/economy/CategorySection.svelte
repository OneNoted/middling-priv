<script lang="ts">
  import type { CountryIndicator, IndicatorCategory } from '@middling/shared';
  import { CATEGORY_LABELS } from '@middling/shared';
  import Panel from '$lib/components/layout/Panel.svelte';
  import IndicatorCard from './IndicatorCard.svelte';

  interface Props {
    category: IndicatorCategory;
    indicators: CountryIndicator[];
    delay?: number;
  }

  let { category, indicators, delay = 0 }: Props = $props();

  let expandedId = $state<string | null>(null);

  function toggle(id: string) {
    expandedId = expandedId === id ? null : id;
  }

  // Category accent colors for left border
  const CATEGORY_ACCENTS: Record<string, string> = {
    rates: 'border-l-amber',
    jobs: 'border-l-indicator-blue',
    inflation: 'border-l-loss',
    growth: 'border-l-gain',
    housing: 'border-l-teal',
    manufacturing: 'border-l-text-secondary',
    consumer: 'border-l-amber',
    trade: 'border-l-gain-medium',
  };

  let accentClass = $derived(CATEGORY_ACCENTS[category] ?? 'border-l-border');

  // Summary: how many improving vs declining
  let improving = $derived(indicators.filter(i => i.change > 0).length);
  let declining = $derived(indicators.filter(i => i.change < 0).length);
</script>

<Panel title={CATEGORY_LABELS[category] ?? category} {delay}>
  {#snippet headerRight()}
    <div class="flex items-center gap-2 text-[10px] font-mono tabular-nums">
      {#if improving > 0}
        <span class="text-gain">{improving}&#x2191;</span>
      {/if}
      {#if declining > 0}
        <span class="text-loss">{declining}&#x2193;</span>
      {/if}
      <span class="text-text-muted">{indicators.length}</span>
    </div>
  {/snippet}

  <div class="border-l-2 {accentClass} ml-1">
    <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6 gap-0.5 p-1.5 pl-2">
      {#each indicators as indicator, i (indicator.id)}
        <IndicatorCard
          {indicator}
          expanded={expandedId === indicator.id}
          ontoggle={() => toggle(indicator.id)}
          delay={delay + 30 + i * 20}
        />
      {/each}
    </div>
  </div>
</Panel>
