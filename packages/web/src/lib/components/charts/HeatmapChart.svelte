<script lang="ts">
  import EChart from './EChart.svelte';
  import { TreemapChart as TreemapChartType } from 'echarts/charts';
  import type * as echarts from 'echarts/core';
  import type { EChartsOption } from 'echarts';
  import type { HeatmapNode } from '@middling/shared';
  import { changePctColor } from '$lib/utils/echarts-theme';

  interface Props {
    data: HeatmapNode[];
    height?: string;
  }

  let { data, height = '400px' }: Props = $props();

  function registerCharts(ec: typeof echarts) {
    ec.use([TreemapChartType]);
  }

  // Group by sector, then build treemap data
  let option = $derived.by((): EChartsOption => {
    const sectors = new Map<string, HeatmapNode[]>();
    for (const node of data) {
      const list = sectors.get(node.sector) ?? [];
      list.push(node);
      sectors.set(node.sector, list);
    }

    const treeData = [...sectors.entries()].map(([sector, nodes]) => ({
      name: sector,
      children: nodes.map((n) => ({
        name: n.symbol,
        value: n.marketCap,
        changePct: n.changePct,
        fullName: n.name,
        itemStyle: {
          color: changePctColor(n.changePct),
          borderColor: '#0a0a0b',
          borderWidth: 1,
        },
      })),
    }));

    return {
      tooltip: {
        formatter: (params: any) => {
          const d = params.data;
          if (!d.changePct && d.changePct !== 0) return d.name;
          const color = d.changePct >= 0 ? '#3ecf8e' : '#e05252';
          const sign = d.changePct >= 0 ? '+' : '';
          return `
            <div style="font-family: 'Outfit', sans-serif">
              <div style="font-weight: 600; margin-bottom: 4px">${d.name}</div>
              <div style="color: #8a8886; font-size: 11px; margin-bottom: 2px">${d.fullName ?? ''}</div>
              <div style="color: ${color}; font-family: 'IBM Plex Mono', monospace">${sign}${d.changePct.toFixed(2)}%</div>
            </div>
          `;
        },
      },
      series: [
        {
          type: 'treemap',
          data: treeData,
          width: '100%',
          height: '100%',
          roam: false,
          nodeClick: false,
          breadcrumb: { show: false },
          squareRatio: 0.75,
          label: {
            show: true,
            formatter: (params: any) => {
              const d = params.data;
              if (!d.changePct && d.changePct !== 0) return params.name;
              const sign = d.changePct >= 0 ? '+' : '';
              return `{symbol|${d.name}}\n{pct|${sign}${d.changePct.toFixed(1)}%}`;
            },
            rich: {
              symbol: {
                fontSize: 11,
                fontWeight: 600,
                fontFamily: "'IBM Plex Mono', monospace",
                color: '#e8e6e3',
                lineHeight: 16,
              },
              pct: {
                fontSize: 10,
                fontFamily: "'IBM Plex Mono', monospace",
                color: 'rgba(232, 230, 227, 0.7)',
                lineHeight: 14,
              },
            },
          },
          upperLabel: {
            show: true,
            height: 22,
            color: '#d4a853',
            fontSize: 10,
            fontWeight: 600,
            fontFamily: "'Outfit', sans-serif",
            backgroundColor: '#121214',
            borderColor: 'rgba(255, 255, 255, 0.04)',
            borderWidth: 1,
            padding: [2, 6],
          },
          levels: [
            {
              itemStyle: {
                borderColor: '#0a0a0b',
                borderWidth: 2,
                gapWidth: 2,
              },
            },
            {
              itemStyle: {
                borderColor: '#0a0a0b',
                borderWidth: 1,
                gapWidth: 1,
              },
            },
          ],
        },
      ],
    };
  });
</script>

<EChart {option} {height} {registerCharts} />
