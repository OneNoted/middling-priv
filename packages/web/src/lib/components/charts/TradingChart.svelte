<script lang="ts">
  import { createChart, CandlestickSeries, HistogramSeries, ColorType, CrosshairMode } from 'lightweight-charts';
  import type {
    IChartApi,
    ISeriesApi,
    CandlestickData,
    Time,
  } from 'lightweight-charts';
  import type { OHLCBar } from '@middling/shared';

  interface Props {
    data: OHLCBar[];
    height?: number;
    onCrosshairMove?: (price: number | null, time: Time | null) => void;
  }

  let { data, height = 500, onCrosshairMove }: Props = $props();

  let container = $state<HTMLDivElement | undefined>(undefined);
  let chart: IChartApi | undefined = $state(undefined);
  let candleSeries: ISeriesApi<'Candlestick'> | undefined = $state(undefined);
  let volumeSeries: ISeriesApi<'Histogram'> | undefined = $state(undefined);

  // Theme colors matching the warm dark design
  const CHART_BG = '#0a0a0b';
  const GRID_COLOR = 'rgba(255, 255, 255, 0.03)';
  const BORDER_COLOR = 'rgba(255, 255, 255, 0.06)';
  const TEXT_COLOR = '#5a5856';
  const CROSSHAIR_COLOR = 'rgba(212, 168, 83, 0.4)';
  const UP_COLOR = '#3ecf8e';
  const DOWN_COLOR = '#e05252';
  const VOLUME_UP = 'rgba(62, 207, 142, 0.15)';
  const VOLUME_DOWN = 'rgba(224, 82, 82, 0.15)';

  // Create chart on mount
  $effect(() => {
    if (!container) return;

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
      height,
      crosshair: {
        mode: CrosshairMode.Normal,
        vertLine: {
          color: CROSSHAIR_COLOR,
          width: 1,
          style: 2,
          labelBackgroundColor: '#d4a853',
        },
        horzLine: {
          color: CROSSHAIR_COLOR,
          width: 1,
          style: 2,
          labelBackgroundColor: '#d4a853',
        },
      },
      rightPriceScale: {
        borderColor: BORDER_COLOR,
        scaleMargins: { top: 0.1, bottom: 0.25 },
      },
      timeScale: {
        borderColor: BORDER_COLOR,
        timeVisible: true,
        secondsVisible: false,
        rightOffset: 5,
        barSpacing: 8,
      },
      handleScroll: { vertTouchDrag: false },
    });

    candleSeries = chart.addSeries(CandlestickSeries, {
      upColor: UP_COLOR,
      downColor: DOWN_COLOR,
      borderDownColor: DOWN_COLOR,
      borderUpColor: UP_COLOR,
      wickDownColor: DOWN_COLOR,
      wickUpColor: UP_COLOR,
    });

    volumeSeries = chart.addSeries(HistogramSeries, {
      priceFormat: { type: 'volume' },
      priceScaleId: 'volume',
    });

    chart.priceScale('volume').applyOptions({
      scaleMargins: { top: 0.8, bottom: 0 },
    });

    // Crosshair data callback
    if (onCrosshairMove) {
      chart.subscribeCrosshairMove((param) => {
        if (!param.time || !param.seriesData) {
          onCrosshairMove(null, null);
          return;
        }
        const candleData = param.seriesData.get(candleSeries!) as CandlestickData<Time> | undefined;
        if (candleData) {
          onCrosshairMove(candleData.close, param.time);
        }
      });
    }

    // Responsive resize
    const ro = new ResizeObserver((entries) => {
      const { width } = entries[0].contentRect;
      chart?.applyOptions({ width });
    });
    ro.observe(container);

    return () => {
      ro.disconnect();
      chart?.remove();
      chart = undefined;
      candleSeries = undefined;
      volumeSeries = undefined;
    };
  });

  // React to data changes without recreating chart
  $effect(() => {
    if (!candleSeries || !volumeSeries || !data.length) return;

    candleSeries.setData(
      data.map((bar) => ({
        time: bar.time as Time,
        open: bar.open,
        high: bar.high,
        low: bar.low,
        close: bar.close,
      })),
    );

    volumeSeries.setData(
      data.map((bar) => ({
        time: bar.time as Time,
        value: bar.volume,
        color: bar.close >= bar.open ? VOLUME_UP : VOLUME_DOWN,
      })),
    );
  });

  /**
   * Update the last bar with a live tick.
   */
  export function updateLastBar(bar: OHLCBar): void {
    candleSeries?.update({
      time: bar.time as Time,
      open: bar.open,
      high: bar.high,
      low: bar.low,
      close: bar.close,
    });
    volumeSeries?.update({
      time: bar.time as Time,
      value: bar.volume,
      color: bar.close >= bar.open ? VOLUME_UP : VOLUME_DOWN,
    });
  }

  export function fitContent(): void {
    chart?.timeScale().fitContent();
  }
</script>

<div bind:this={container} class="w-full"></div>
