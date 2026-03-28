<script lang="ts">
  import { createChart, CandlestickSeries, HistogramSeries, LineSeries, ColorType, CrosshairMode } from 'lightweight-charts';
  import type {
    IChartApi,
    ISeriesApi,
    CandlestickData,
    Time,
  } from 'lightweight-charts';
  import { untrack } from 'svelte';
  import type { OHLCBar } from '@middling/shared';
  import { computeSMA, computeEMA } from '@middling/shared';

  export interface IndicatorConfig {
    id: string;
    type: 'sma' | 'ema';
    period: number;
    color: string;
    lineWidth?: number;
  }

  interface Props {
    data: OHLCBar[];
    height?: number;
    indicators?: IndicatorConfig[];
    onCrosshairMove?: (price: number | null, time: Time | null) => void;
  }

  let { data, height = 500, indicators = [], onCrosshairMove }: Props = $props();

  let container = $state<HTMLDivElement | undefined>(undefined);

  // Non-reactive refs — these are internal to the chart, not UI state
  let chart: IChartApi | undefined;
  let candleSeries: ISeriesApi<'Candlestick'> | undefined;
  let volumeSeries: ISeriesApi<'Histogram'> | undefined;
  let indicatorMap = new Map<string, ISeriesApi<'Line'>>();

  // Signal for data effects to know chart is ready
  let chartReady = $state(false);

  const CHART_BG = '#0a0a0b';
  const GRID_COLOR = 'rgba(255, 255, 255, 0.03)';
  const BORDER_COLOR = 'rgba(255, 255, 255, 0.06)';
  const TEXT_COLOR = '#5a5856';
  const CROSSHAIR_COLOR = 'rgba(212, 168, 83, 0.4)';
  const UP_COLOR = '#3ecf8e';
  const DOWN_COLOR = '#e05252';
  const VOLUME_UP = 'rgba(62, 207, 142, 0.15)';
  const VOLUME_DOWN = 'rgba(224, 82, 82, 0.15)';

  // Create chart once when container mounts
  $effect(() => {
    if (!container) return;

    // Read height and onCrosshairMove outside the tracked scope
    // so they don't cause chart recreation
    const h = untrack(() => height);
    const crosshairCb = untrack(() => onCrosshairMove);

    chart = createChart(container, {
      layout: {
        background: { type: ColorType.Solid, color: CHART_BG },
        textColor: TEXT_COLOR,
        fontFamily: "'IBM Plex Mono', 'SF Mono', ui-monospace, monospace",
        fontSize: 11,
      },
      grid: {
        vertLines: { color: GRID_COLOR },
        horzLines: { color: GRID_COLOR },
      },
      width: container.clientWidth,
      height: h,
      crosshair: {
        mode: CrosshairMode.Normal,
        vertLine: { color: CROSSHAIR_COLOR, width: 1, style: 2, labelBackgroundColor: '#d4a853' },
        horzLine: { color: CROSSHAIR_COLOR, width: 1, style: 2, labelBackgroundColor: '#d4a853' },
      },
      rightPriceScale: { borderColor: BORDER_COLOR, scaleMargins: { top: 0.1, bottom: 0.25 } },
      timeScale: { borderColor: BORDER_COLOR, timeVisible: true, secondsVisible: false, rightOffset: 5, barSpacing: 8 },
      handleScroll: { vertTouchDrag: false },
    });

    candleSeries = chart.addSeries(CandlestickSeries, {
      upColor: UP_COLOR, downColor: DOWN_COLOR,
      borderDownColor: DOWN_COLOR, borderUpColor: UP_COLOR,
      wickDownColor: DOWN_COLOR, wickUpColor: UP_COLOR,
    });

    volumeSeries = chart.addSeries(HistogramSeries, {
      priceFormat: { type: 'volume' },
      priceScaleId: 'volume',
    });

    chart.priceScale('volume').applyOptions({ scaleMargins: { top: 0.8, bottom: 0 } });

    if (crosshairCb) {
      chart.subscribeCrosshairMove((param) => {
        if (!param.time || !param.seriesData) {
          crosshairCb(null, null);
          return;
        }
        const candleData = param.seriesData.get(candleSeries!) as CandlestickData<Time> | undefined;
        if (candleData) {
          crosshairCb(candleData.close, param.time);
        }
      });
    }

    const ro = new ResizeObserver((entries) => {
      const { width } = entries[0].contentRect;
      chart?.applyOptions({ width });
    });
    ro.observe(container);

    chartReady = true;

    return () => {
      ro.disconnect();
      chart?.remove();
      chart = undefined;
      candleSeries = undefined;
      volumeSeries = undefined;
      indicatorMap.clear();
      chartReady = false;
    };
  });

  // Data effect — only depends on chartReady + data
  $effect(() => {
    if (!chartReady || !candleSeries || !volumeSeries || !data.length) return;

    candleSeries.setData(
      data.map((bar) => ({
        time: bar.time as Time, open: bar.open, high: bar.high, low: bar.low, close: bar.close,
      })),
    );
    volumeSeries.setData(
      data.map((bar) => ({
        time: bar.time as Time, value: bar.volume,
        color: bar.close >= bar.open ? VOLUME_UP : VOLUME_DOWN,
      })),
    );
  });

  // Indicator overlay effect — depends on chartReady + data + indicators
  $effect(() => {
    if (!chartReady || !chart || !data.length) return;

    // Read indicators to track as dependency
    const wanted = indicators;
    const wantedIds = new Set(wanted.map((i) => i.id));

    // Remove series no longer wanted
    for (const [id, series] of indicatorMap) {
      if (!wantedIds.has(id)) {
        chart.removeSeries(series);
        indicatorMap.delete(id);
      }
    }

    // Add or update each indicator
    for (const config of wanted) {
      const points = config.type === 'sma'
        ? computeSMA(data, config.period)
        : computeEMA(data, config.period);

      const lineData = points.map((p) => ({ time: p.time as Time, value: p.value }));

      let series = indicatorMap.get(config.id);
      if (!series) {
        series = chart.addSeries(LineSeries, {
          color: config.color,
          lineWidth: (config.lineWidth ?? 1) as 1 | 2 | 3 | 4,
          lastValueVisible: false,
          priceLineVisible: false,
        });
        indicatorMap.set(config.id, series);
      }
      series.setData(lineData);
    }
  });

  export function updateLastBar(bar: OHLCBar): void {
    candleSeries?.update({
      time: bar.time as Time, open: bar.open, high: bar.high, low: bar.low, close: bar.close,
    });
    volumeSeries?.update({
      time: bar.time as Time, value: bar.volume,
      color: bar.close >= bar.open ? VOLUME_UP : VOLUME_DOWN,
    });
  }

  export function fitContent(): void {
    chart?.timeScale().fitContent();
  }
</script>

<div bind:this={container} class="w-full"></div>
