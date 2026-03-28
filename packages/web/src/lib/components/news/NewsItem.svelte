<script lang="ts">
  import { relativeTime } from '@middling/shared';
  import type { NewsItem } from '@middling/shared';
  import { ExternalLink } from 'lucide-svelte';

  interface Props {
    item: NewsItem;
    compact?: boolean;
  }

  let { item, compact = false }: Props = $props();

  const CATEGORY_LABELS: Record<string, string> = {
    earnings: 'Earnings',
    macro: 'Macro',
    crypto: 'Crypto',
    forex: 'Forex',
    general: 'General',
    analysis: 'Analysis',
  };
</script>

<article class="group border-b border-[rgba(255,255,255,0.04)] last:border-b-0 px-3 py-2.5 hover:bg-surface-2 transition-colors">
  <div class="flex items-start gap-2">
    <!-- Sentiment dot -->
    <span
      class="mt-1.5 h-1.5 w-1.5 rounded-full shrink-0"
      class:bg-gain={item.sentiment === 'positive'}
      class:bg-loss={item.sentiment === 'negative'}
      class:bg-unchanged={item.sentiment === 'neutral'}
    ></span>

    <div class="flex-1 min-w-0">
      <!-- Headline -->
      <div class="text-sm leading-snug text-text-primary">{item.headline}</div>

      <!-- Summary (non-compact mode) -->
      {#if !compact}
        <div class="mt-1 text-xs text-text-muted leading-relaxed line-clamp-2">{item.summary}</div>
      {/if}

      <!-- Meta row -->
      <div class="mt-1.5 flex items-center gap-2 flex-wrap">
        <span class="text-[10px] uppercase tracking-wider text-text-muted px-1.5 py-0.5 border border-[rgba(255,255,255,0.06)]">
          {CATEGORY_LABELS[item.category] ?? item.category}
        </span>
        <span class="text-xs text-text-muted">{item.source}</span>
        <span class="text-xs text-text-muted">·</span>
        <span class="text-xs text-text-muted">{relativeTime(item.publishedAt)}</span>

        <!-- Related tickers -->
        {#each item.symbols.slice(0, 3) as sym}
          <a
            href="/markets/{encodeURIComponent(sym)}"
            class="font-mono text-[11px] text-amber hover:text-accent-hover transition-colors"
          >
            {sym}
          </a>
        {/each}
      </div>
    </div>
  </div>
</article>
