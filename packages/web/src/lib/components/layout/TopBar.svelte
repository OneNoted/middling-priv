<script lang="ts">
  import { formatTimestamp } from '@middling/shared';

  let now = $state(Date.now());

  $effect(() => {
    const interval = setInterval(() => {
      now = Date.now();
    }, 1000);
    return () => clearInterval(interval);
  });
</script>

<header class="flex h-12 items-center justify-between border-b border-[rgba(255,255,255,0.06)] bg-surface-1 px-4">
  <div class="flex items-center gap-4">
    <span class="text-xs text-text-muted">Market conditions dashboard</span>
  </div>

  <div class="flex-1 max-w-md mx-4">
    <div
      class="flex h-8 items-center gap-2 border border-[rgba(255,255,255,0.06)] bg-surface-0 px-3 text-sm text-text-muted cursor-pointer hover:amber-glow-subtle transition-shadow"
    >
      <span class="text-xs">Search symbols...</span>
      <kbd class="ml-auto border border-[rgba(255,255,255,0.08)] px-1.5 py-0.5 text-[10px] text-amber font-mono">/</kbd>
    </div>
  </div>

  <div class="flex items-center gap-4">
    <span class="font-mono text-xs tabular-nums text-text-secondary">
      {formatTimestamp(now)}
    </span>
    <div class="flex items-center gap-1.5">
      <span class="h-2 w-2 rounded-full bg-amber animate-pulse"></span>
      <span class="text-xs text-text-muted">Live</span>
    </div>
  </div>
</header>
