<script lang="ts">
  import type { IndicatorConfig } from './TradingChart.svelte';
  import { getThemeColors } from '$lib/utils/theme';

  interface Props {
    active: IndicatorConfig[];
  }

  let { active = $bindable([]) }: Props = $props();

  let PRESETS = $derived.by((): IndicatorConfig[] => {
    const t = getThemeColors();
    return [
      { id: 'sma-20', type: 'sma', period: 20, color: t.amber },
      { id: 'sma-50', type: 'sma', period: 50, color: t.indicatorBlue },
      { id: 'ema-12', type: 'ema', period: 12, color: t.gain },
      { id: 'ema-26', type: 'ema', period: 26, color: t.loss },
    ];
  });

  function toggle(preset: IndicatorConfig) {
    const idx = active.findIndex((a) => a.id === preset.id);
    if (idx >= 0) {
      active = active.filter((a) => a.id !== preset.id);
    } else {
      active = [...active, preset];
    }
  }

  function isActive(id: string): boolean {
    return active.some((a) => a.id === id);
  }

  function label(preset: IndicatorConfig): string {
    return `${preset.type.toUpperCase()} ${preset.period}`;
  }
</script>

<div class="flex items-center gap-1">
  {#each PRESETS as preset}
    <button
      class="flex items-center gap-1.5 px-2 py-1 text-[11px] font-mono transition-colors"
      class:text-text-primary={isActive(preset.id)}
      class:bg-surface-3={isActive(preset.id)}
      class:text-text-muted={!isActive(preset.id)}
      class:hover:text-text-secondary={!isActive(preset.id)}
      onclick={() => toggle(preset)}
    >
      <span
        class="h-1.5 w-1.5 rounded-full shrink-0"
        style:background-color={preset.color}
        class:opacity-100={isActive(preset.id)}
        class:opacity-40={!isActive(preset.id)}
      ></span>
      {label(preset)}
    </button>
  {/each}
</div>
