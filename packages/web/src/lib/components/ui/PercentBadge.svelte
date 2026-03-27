<script lang="ts">
  import { formatPercent } from '@middling/shared';

  interface Props {
    value: number;
  }

  let { value }: Props = $props();
  let isGain = $derived(value >= 0);
</script>

<span
  class="inline-flex items-center font-mono text-xs tabular-nums px-1.5 py-0.5"
  class:text-gain={isGain}
  class:bg-gain-bg={isGain}
  class:text-loss={!isGain}
  class:bg-loss-bg={!isGain}
>
  {formatPercent(value)}
</span>
