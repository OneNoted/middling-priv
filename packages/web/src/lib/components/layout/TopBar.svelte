<script lang="ts">
  import { formatTimestamp } from '@middling/shared';
  import QuoteStrip from '../market/QuoteStrip.svelte';

  let now = $state(Date.now());

  $effect(() => {
    const interval = setInterval(() => {
      now = Date.now();
    }, 1000);
    return () => clearInterval(interval);
  });
</script>

<header class="flex h-12 items-center border-b border-[rgba(255,255,255,0.06)] bg-surface-1">
  <!-- Ticker tape: fills available space -->
  <div class="flex-1 overflow-hidden px-4">
    <QuoteStrip />
  </div>

  <!-- Right: search + clock + live -->
  <div class="flex items-center gap-3 px-4 shrink-0 border-l border-[rgba(255,255,255,0.04)]">
    <div
      class="flex h-7 items-center gap-2 border border-[rgba(255,255,255,0.06)] bg-surface-0 px-2.5 text-text-muted cursor-pointer hover:amber-glow-subtle transition-shadow"
    >
      <span class="text-[11px]">Search</span>
      <kbd class="border border-[rgba(255,255,255,0.08)] px-1 py-0.5 text-[9px] text-amber font-mono">/</kbd>
    </div>
    <span class="font-mono text-xs tabular-nums text-text-secondary">
      {formatTimestamp(now)}
    </span>
    <div class="flex items-center gap-1.5">
      <span class="h-1.5 w-1.5 rounded-full bg-amber animate-pulse"></span>
      <span class="text-[10px] text-text-muted">Live</span>
    </div>
  </div>
</header>
