<script lang="ts">
  import NewsFeed from './NewsFeed.svelte';
  import TabGroup from '$lib/components/layout/TabGroup.svelte';

  const CATEGORIES = [
    { id: 'all', label: 'All' },
    { id: 'earnings', label: 'Earnings' },
    { id: 'macro', label: 'Macro' },
    { id: 'crypto', label: 'Crypto' },
    { id: 'analysis', label: 'Analysis' },
    { id: 'general', label: 'General' },
  ];

  let activeCategory = $state('all');
</script>

<div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 panel-enter">
  <TabGroup tabs={CATEGORIES} bind:active={activeCategory}>
    {#snippet children(tab)}
      <NewsFeed
        category={tab === 'all' ? undefined : tab}
        maxHeight="calc(100vh - 200px)"
      />
    {/snippet}
  </TabGroup>
</div>
