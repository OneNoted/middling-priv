<script lang="ts">
  import MiniChart from '$lib/components/charts/MiniChart.svelte';
  import { priceStream } from '$lib/stores/websocket.svelte';
  import { formatPrice, formatPercent, formatVolume } from '@middling/shared';
  import type { Quote } from '@middling/shared';
  import { X } from 'lucide-svelte';

  interface Props {
    quote: Quote;
    showRemove?: boolean;
    onRemove?: () => void;
  }

  let { quote, showRemove = false, onRemove }: Props = $props();

  // Live tick override
  let tick = $derived(priceStream.ticks.get(quote.symbol));
  let livePrice = $derived(tick?.price ?? quote.price);
  let liveChange = $derived(tick?.changePct ?? quote.changePct);
  let liveVolume = $derived(tick?.volume ?? quote.volume);
  let isGain = $derived(liveChange >= 0);

  // Sparkline from price history
  let sparkData = $derived(priceStream.getHistory(quote.symbol));

  // Flash on tick
  let flashClass = $state('');
  let prevPrice = $state(0);
  $effect(() => {
    if (prevPrice !== 0 && livePrice !== prevPrice) {
      flashClass = livePrice > prevPrice ? 'flash-gain' : 'flash-loss';
      const t = setTimeout(() => { flashClass = ''; }, 600);
      return () => clearTimeout(t);
    }
    prevPrice = livePrice;
  });
</script>

<a
  href="/markets/{encodeURIComponent(quote.symbol)}"
  class="group flex items-center gap-2 px-3 py-2 hover:bg-surface-2 transition-colors {flashClass}"
>
  <!-- Symbol + name -->
  <div class="w-24 shrink-0">
    <div class="text-sm font-medium text-text-primary font-mono">{quote.symbol}</div>
    <div class="text-[10px] text-text-muted truncate">{quote.name}</div>
  </div>

  <!-- Sparkline -->
  <div class="w-20 shrink-0 flex items-center justify-center">
    <MiniChart data={sparkData.length >= 2 ? sparkData : [livePrice, livePrice]} positive={isGain} />
  </div>

  <!-- Price -->
  <div class="flex-1 text-right font-mono text-sm tabular-nums text-text-primary">
    {formatPrice(livePrice)}
  </div>

  <!-- Change % -->
  <div
    class="w-20 text-right font-mono text-sm tabular-nums"
    class:text-gain={isGain}
    class:text-loss={!isGain}
  >
    {formatPercent(liveChange)}
  </div>

  <!-- Volume -->
  <div class="w-16 text-right font-mono text-xs tabular-nums text-text-muted hidden lg:block">
    {formatVolume(liveVolume)}
  </div>

  <!-- Remove button -->
  {#if showRemove && onRemove}
    <button
      onclick={(e) => { e.preventDefault(); e.stopPropagation(); onRemove(); }}
      class="w-6 shrink-0 flex items-center justify-center opacity-0 group-hover:opacity-100 text-text-muted hover:text-loss transition-all"
    >
      <X size={12} strokeWidth={1.5} />
    </button>
  {/if}
</a>
