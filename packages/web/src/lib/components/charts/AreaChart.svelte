<script lang="ts">
  import EChart from './EChart.svelte';
  import { LineChart as LineChartType } from 'echarts/charts';
  import type * as echarts from 'echarts/core';
  import type { EChartsOption } from 'echarts';
  import type { OHLCBar } from '@middling/shared';
  import { getThemeColors } from '$lib/utils/theme';

  interface Props {
    data: OHLCBar[];
    label?: string;
    color?: string;
    height?: string;
  }

  let { data, label = '', color = '', height = '200px' }: Props = $props();

  function registerCharts(ec: typeof echarts) {
    ec.use([LineChartType]);
  }

  let option = $derived.by((): EChartsOption => {
    const t = getThemeColors();
    const effectiveColor = color || t.amber;

    const times = data.map((b) => {
      const d = new Date(b.time * 1000);
      return `${d.getMonth() + 1}/${d.getDate()}`;
    });
    const closes = data.map((b) => b.close);

    // Determine color based on first vs last
    const isUp = closes.length > 1 && closes[closes.length - 1] >= closes[0];
    const lineColor = isUp ? t.gain : t.loss;

    return {
      grid: {
        top: 20,
        right: 12,
        bottom: 24,
        left: 50,
        containLabel: false,
      },
      xAxis: {
        type: 'category',
        data: times,
        boundaryGap: false,
        axisLine: { lineStyle: { color: t.border } },
        axisTick: { show: false },
        axisLabel: { color: t.textMuted, fontSize: 10, interval: Math.floor(times.length / 6) },
      },
      yAxis: {
        type: 'value',
        splitLine: { lineStyle: { color: t.grid } },
        axisLine: { show: false },
        axisTick: { show: false },
        axisLabel: {
          color: t.textMuted,
          fontSize: 10,
          formatter: (v: number) => v >= 1000 ? `${(v / 1000).toFixed(1)}k` : v.toFixed(0),
        },
        scale: true,
      },
      tooltip: {
        trigger: 'axis',
        axisPointer: {
          type: 'cross',
          lineStyle: { color: t.amberAxis },
          crossStyle: { color: t.amberAxis },
          label: { backgroundColor: t.amber, color: t.surface0, fontSize: 10 },
        },
      },
      series: [
        {
          name: label,
          type: 'line',
          data: closes,
          smooth: 0.3,
          symbol: 'none',
          lineStyle: { color: lineColor, width: 1.5 },
          areaStyle: {
            color: {
              type: 'linear',
              x: 0, y: 0, x2: 0, y2: 1,
              colorStops: [
                { offset: 0, color: lineColor.replace(')', ', 0.25)').replace('rgb', 'rgba') },
                { offset: 1, color: 'transparent' },
              ],
            } as any,
          },
        },
      ],
    };
  });
</script>

<EChart {option} {height} {registerCharts} />
