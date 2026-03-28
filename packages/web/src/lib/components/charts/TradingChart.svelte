<script lang="ts">
  import { createChart, CandlestickSeries, HistogramSeries, LineSeries, ColorType, CrosshairMode } from 'lightweight-charts';
  import type {
    IChartApi,
    ISeriesApi,
    CandlestickData,
    Time,
  } from 'lightweight-charts';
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
  let chart: IChartApi | undefined = $state(undefined);
  let candleSeries: ISeriesApi<'Candlestick'> | undefined = $state(undefined);
  let volumeSeries: ISeriesApi<'Histogram'> | undefined = $state(undefined);
  let indicatorSeries = $state(new Map<string, ISeriesApi<'Line'>>());

  // Theme colors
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
      indicatorSeries = new Map();
    };
  });

  // Data effect
  $effect(() => {
    if (!candleSeries || !volumeSeries || !data.length) return;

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

  // Indicator overlay effect
  $effect(() => {
    if (!chart || !data.length) return;

    const wantedIds = new Set(indicators.map((i) => i.id));

    // Remove series no longer wanted
    for (const [id, series] of indicatorSeries) {
      if (!wantedIds.has(id)) {
        chart.removeSeries(series);
        indicatorSeries.delete(id);
      }
    }

    // Add or update each indicator
    for (const config of indicators) {
      const points = config.type === 'sma'
        ? computeSMA(data, config.period)
        : computeEMA(data, config.period);

      const lineData = points.map((p) => ({ time: p.time as Time, value: p.value }));

      let series = indicatorSeries.get(config.id);
      if (!series) {
        series = chart.addSeries(LineSeries, {
          color: config.color,
          lineWidth: (config.lineWidth ?? 1) as 1 | 2 | 3 | 4,
          lastValueVisible: false,
          priceLineVisible: false,
        });
        indicatorSeries.set(config.id, series);
      }
      series.setData(lineData);
    }

    indicatorSeries = new Map(indicatorSeries);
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
