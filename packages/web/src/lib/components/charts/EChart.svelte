<script lang="ts">
  import * as echarts from 'echarts/core';
  import { CanvasRenderer } from 'echarts/renderers';
  import { TooltipComponent, GridComponent, VisualMapComponent, LegendComponent } from 'echarts/components';
  import type { EChartsOption, SetOptionOpts } from 'echarts';
  import { getEchartsTheme } from '$lib/utils/echarts-theme';

  // Register renderer + common components once
  echarts.use([CanvasRenderer, TooltipComponent, GridComponent, VisualMapComponent, LegendComponent]);

  interface Props {
    option: EChartsOption;
    height?: string;
    registerCharts?: (ec: typeof echarts) => void;
    notMerge?: boolean;
  }

  let { option, height = '300px', registerCharts, notMerge = true }: Props = $props();

  let container = $state<HTMLDivElement | undefined>(undefined);
  let instance: echarts.ECharts | undefined = $state(undefined);

  // Mount
  $effect(() => {
    if (!container) return;

    // Allow parent to register additional chart types
    registerCharts?.(echarts);

    echarts.registerTheme('middling', getEchartsTheme());
    instance = echarts.init(container, 'middling', { renderer: 'canvas' });

    const ro = new ResizeObserver(() => instance?.resize());
    ro.observe(container);

    return () => {
      ro.disconnect();
      instance?.dispose();
      instance = undefined;
    };
  });

  // Update options reactively
  $effect(() => {
    if (!instance || !option) return;
    instance.setOption(option, { notMerge });
  });
</script>

<div bind:this={container} style:height class="w-full"></div>
