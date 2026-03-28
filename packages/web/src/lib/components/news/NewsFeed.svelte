<script lang="ts">
  import NewsItemComponent from './NewsItem.svelte';
  import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';
  import { getNews } from '$lib/api/news';
  import type { NewsItem } from '@middling/shared';
  import { ChevronDown } from 'lucide-svelte';

  interface Props {
    category?: string;
    compact?: boolean;
    maxHeight?: string;
  }

  let { category, compact = false, maxHeight = '600px' }: Props = $props();

  let items: NewsItem[] = $state([]);
  let page = $state(1);
  let loading = $state(true);
  let hasMore = $state(true);

  $effect(() => {
    // Reset when category changes
    items = [];
    page = 1;
    hasMore = true;
    loadPage(1, category);
  });

  async function loadPage(p: number, cat?: string) {
    loading = true;
    try {
      const batch = await getNews(p, 20, cat);
      if (p === 1) {
        items = batch;
      } else {
        items = [...items, ...batch];
      }
      hasMore = batch.length === 20;
    } catch (err) {
      console.error('Failed to load news:', err);
    } finally {
      loading = false;
    }
  }

  function loadMore() {
    page += 1;
    loadPage(page, category);
  }
</script>

<div class="overflow-y-auto" style:max-height={maxHeight}>
  {#each items as item (item.id)}
    <NewsItemComponent {item} {compact} />
  {/each}

  {#if loading && items.length === 0}
    <div class="p-3 space-y-4">
      {#each Array(4) as _}
        <LoadingSkeleton variant="text" lines={2} />
      {/each}
    </div>
  {/if}

  {#if hasMore && !loading && items.length > 0}
    <button
      onclick={loadMore}
      class="flex w-full items-center justify-center gap-1.5 py-3 text-xs text-text-muted hover:text-amber transition-colors"
    >
      <ChevronDown size={12} strokeWidth={1.5} />
      Load more
    </button>
  {/if}
</div>
