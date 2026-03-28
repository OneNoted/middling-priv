<script lang="ts">
  import EventRow from './EventRow.svelte';
  import { getEconomicCalendar } from '$lib/api/economic';
  import type { EconomicEvent } from '@middling/shared';

  interface Props {
    importance?: string;
    maxHeight?: string;
  }

  let { importance, maxHeight = '600px' }: Props = $props();

  let events: EconomicEvent[] = $state([]);
  let loading = $state(true);

  $effect(() => {
    loadEvents(importance);
  });

  async function loadEvents(imp?: string) {
    loading = true;
    try {
      events = await getEconomicCalendar(imp);
    } catch (err) {
      console.error('Failed to load economic calendar:', err);
    } finally {
      loading = false;
    }
  }

  // Split into past and upcoming
  let now = Date.now();
  let upcoming = $derived(events.filter((e) => e.scheduledAt >= now));
  let past = $derived(events.filter((e) => e.scheduledAt < now).reverse());
</script>

<div class="overflow-y-auto" style:max-height={maxHeight}>
  {#if loading}
    <div class="flex items-center justify-center py-8">
      <span class="text-text-muted text-sm">Loading calendar...</span>
    </div>
  {:else}
    <!-- Upcoming -->
    {#if upcoming.length > 0}
      <div class="px-3 py-2 border-b border-[rgba(255,255,255,0.04)]">
        <span class="text-[10px] font-semibold uppercase tracking-wider text-amber">Upcoming</span>
      </div>
      {#each upcoming as event (event.id)}
        <EventRow {event} />
      {/each}
    {/if}

    <!-- Past (released) -->
    {#if past.length > 0}
      <div class="px-3 py-2 border-b border-[rgba(255,255,255,0.04)]">
        <span class="text-[10px] font-semibold uppercase tracking-wider text-text-muted">Released</span>
      </div>
      {#each past as event (event.id)}
        <EventRow {event} />
      {/each}
    {/if}
  {/if}
</div>
