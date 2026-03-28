<script lang="ts">
  import type { EconomicEvent } from '@middling/shared';

  interface Props {
    event: EconomicEvent;
  }

  let { event }: Props = $props();

  let isPast = $derived(event.scheduledAt < Date.now());

  // Beat/miss logic: actual vs forecast
  let beat = $derived.by(() => {
    if (event.actual == null || event.forecast == null) return null;
    const diff = event.actual - event.forecast;
    if (Math.abs(diff) < 0.01) return 'inline';
    return diff > 0 ? 'beat' : 'miss';
  });

  const IMPORTANCE_CLASSES: Record<string, string> = {
    high: 'bg-amber text-surface-0',
    medium: 'bg-amber-dim text-amber',
    low: 'bg-surface-3 text-text-muted',
  };

  const COUNTRY_FLAGS: Record<string, string> = {
    US: '🇺🇸', EU: '🇪🇺', GB: '🇬🇧', JP: '🇯🇵', CN: '🇨🇳',
  };

  function formatDate(ts: number): string {
    const d = new Date(ts);
    return d.toLocaleDateString('en-US', { month: 'short', day: 'numeric' });
  }

  function formatTime(ts: number): string {
    return new Date(ts).toLocaleTimeString('en-US', { hour: '2-digit', minute: '2-digit', hour12: false });
  }
</script>

<div
  class="flex items-center gap-3 px-3 py-2.5 border-b border-[rgba(255,255,255,0.04)] last:border-b-0 hover:bg-surface-2 transition-colors"
  class:opacity-60={isPast && event.actual != null}
>
  <!-- Date + time -->
  <div class="w-20 shrink-0 text-right">
    <div class="text-xs text-text-secondary">{formatDate(event.scheduledAt)}</div>
    <div class="text-[10px] font-mono text-text-muted">{formatTime(event.scheduledAt)}</div>
  </div>

  <!-- Importance badge -->
  <span
    class="w-5 h-5 flex items-center justify-center text-[9px] font-bold uppercase shrink-0 {IMPORTANCE_CLASSES[event.importance]}"
  >
    {event.importance.charAt(0).toUpperCase()}
  </span>

  <!-- Country flag -->
  <span class="text-sm shrink-0" title={event.country}>
    {COUNTRY_FLAGS[event.country] ?? event.country}
  </span>

  <!-- Event name -->
  <div class="flex-1 min-w-0">
    <div class="text-sm text-text-primary truncate">{event.name}</div>
  </div>

  <!-- Previous -->
  <div class="w-16 text-right shrink-0">
    <div class="text-[10px] uppercase text-text-muted">Prev</div>
    <div class="font-mono text-xs tabular-nums text-text-secondary">
      {event.previous != null ? `${event.previous}${event.unit}` : '—'}
    </div>
  </div>

  <!-- Forecast -->
  <div class="w-16 text-right shrink-0">
    <div class="text-[10px] uppercase text-text-muted">Fcast</div>
    <div class="font-mono text-xs tabular-nums text-text-secondary">
      {event.forecast != null ? `${event.forecast}${event.unit}` : '—'}
    </div>
  </div>

  <!-- Actual -->
  <div class="w-16 text-right shrink-0">
    <div class="text-[10px] uppercase text-text-muted">Actual</div>
    {#if event.actual != null}
      <div
        class="font-mono text-xs tabular-nums font-medium"
        class:text-gain={beat === 'beat'}
        class:text-loss={beat === 'miss'}
        class:text-text-primary={beat === 'inline' || beat === null}
      >
        {event.actual}{event.unit}
      </div>
    {:else}
      <div class="font-mono text-xs text-text-muted">—</div>
    {/if}
  </div>
</div>
