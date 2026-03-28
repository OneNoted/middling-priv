<script lang="ts">
  import { getThemeColors } from '$lib/utils/theme';

  interface Props {
    data: number[];
    width?: number;
    height?: number;
    positive?: boolean;
  }

  let { data, width = 80, height = 24, positive = true }: Props = $props();

  let pathD = $derived.by(() => {
    if (data.length < 2) return '';
    const min = Math.min(...data);
    const max = Math.max(...data);
    const range = max - min || 1;
    const stepX = width / (data.length - 1);
    const padY = 2;
    const scaleY = (height - padY * 2) / range;

    return data
      .map((v, i) => {
        const x = i * stepX;
        const y = height - padY - (v - min) * scaleY;
        return `${i === 0 ? 'M' : 'L'}${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(' ');
  });

  let strokeColor = $derived.by(() => {
    const t = getThemeColors();
    return positive ? t.gain : t.loss;
  });
</script>

<svg {width} {height} viewBox="0 0 {width} {height}" class="shrink-0">
  {#if pathD}
    <path
      d={pathD}
      fill="none"
      stroke={strokeColor}
      stroke-width="1.5"
      stroke-linecap="round"
      stroke-linejoin="round"
      vector-effect="non-scaling-stroke"
    />
  {/if}
</svg>
