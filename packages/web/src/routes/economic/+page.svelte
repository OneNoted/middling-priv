<script lang="ts">
  import EconomicCalendar from '$lib/components/economic/EconomicCalendar.svelte';
  import MacroStrip from '$lib/components/economic/MacroStrip.svelte';
  import TabGroup from '$lib/components/layout/TabGroup.svelte';

  const IMPORTANCE_TABS = [
    { id: 'all', label: 'All' },
    { id: 'high', label: 'High Impact' },
    { id: 'medium', label: 'Medium' },
    { id: 'low', label: 'Low' },
  ];

  let activeImportance = $state('all');
</script>

<div class="space-y-0.5">
  <MacroStrip />

  <div class="border border-border bg-surface-1 panel-enter" style:animation-delay="80ms">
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
