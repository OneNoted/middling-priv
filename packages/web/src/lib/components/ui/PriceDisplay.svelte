<script lang="ts">
  import { formatPrice, formatPercent } from '@middling/shared';

  interface Props {
    price: number;
    change: number;
    changePct: number;
    size?: 'sm' | 'md' | 'lg';
    showChange?: boolean;
  }

  let { price, change, changePct, size = 'md', showChange = true }: Props = $props();

  let isGain = $derived(changePct >= 0);
  let flashClass = $state('');

  // Track previous price for flash animation
  let prevPrice = $state(0);
  $effect(() => {
    if (prevPrice !== 0 && price !== prevPrice) {
      flashClass = price > prevPrice ? 'flash-gain' : 'flash-loss';
      const timer = setTimeout(() => { flashClass = ''; }, 600);
      return () => clearTimeout(timer);
    }
    prevPrice = price;
  });

  const sizes = {
    sm: { price: 'text-sm', change: 'text-xs' },
    md: { price: 'text-xl', change: 'text-sm' },
    lg: { price: 'text-3xl', change: 'text-base' },
  };
</script>

<div class="flex items-baseline gap-3">
  <span
    class="font-mono tabular-nums text-text-primary {sizes[size].price} {flashClass}"
  >
    {formatPrice(price)}
  </span>
  {#if showChange}
    <span
      class="font-mono tabular-nums {sizes[size].change}"
      class:text-gain={isGain}
      class:text-loss={!isGain}
    >
      {change >= 0 ? '+' : ''}{formatPrice(Math.abs(change))}
    </span>
    <span
      class="font-mono tabular-nums {sizes[size].change}"
      class:text-gain={isGain}
      class:text-loss={!isGain}
    >
      ({formatPercent(changePct)})
    </span>
  {/if}
</div>
