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
</script>

<Panel title={CATEGORY_LABELS[category] ?? category} {delay}>
  <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-6 gap-0.5 p-2">
    {#each indicators as indicator, i (indicator.id)}
      <IndicatorCard
        {indicator}
        expanded={expandedId === indicator.id}
        ontoggle={() => toggle(indicator.id)}
        delay={delay + 30 + i * 20}
      />
    {/each}
  </div>
</Panel>
