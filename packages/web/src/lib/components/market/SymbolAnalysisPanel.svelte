<script lang="ts">
  import type { AnalysisBias, SymbolAnalysis } from '@middling/shared';
  import { formatPrice } from '@middling/shared';

  interface Props {
    analysis: SymbolAnalysis;
  }

  let { analysis }: Props = $props();

  function humanize(value: string): string {
    return value
      .split('_')
      .map((part) => part.charAt(0).toUpperCase() + part.slice(1))
      .join(' ');
  }

  function toneClass(bias: AnalysisBias): string {
    switch (bias) {
      case 'bullish':
        return 'bg-gain-bg text-gain';
      case 'bearish':
        return 'bg-loss-bg text-loss';
      default:
        return 'bg-surface-2 text-text-primary';
    }
  }
</script>

<div class="grid gap-4 p-4 lg:grid-cols-[1.5fr_0.9fr]">
  <div class="space-y-3">
    <div class="flex flex-wrap items-center gap-2">
      <span class="px-2 py-1 text-[10px] font-semibold uppercase tracking-wider {toneClass(analysis.bias)}">
        {humanize(analysis.bias)}
      </span>
      <span class="px-2 py-1 text-[10px] font-semibold uppercase tracking-wider bg-surface-2 text-text-primary">
        {humanize(analysis.setup)}
      </span>
      <span class="px-2 py-1 text-[10px] font-semibold uppercase tracking-wider bg-amber-dim text-amber">
        Confidence {analysis.confidence}%
      </span>
    </div>

    <p class="text-sm leading-6 text-text-secondary">{analysis.summary}</p>

    <div class="grid gap-2 md:grid-cols-2">
      {#each analysis.signals as signal}
        <div class="border border-border-subtle bg-surface-2 p-3">
          <div class="flex items-start justify-between gap-3">
            <div>
              <div class="text-[10px] uppercase tracking-wider text-text-muted">{signal.label}</div>
              <div class="mt-1 font-mono text-sm text-text-primary">{signal.valueLabel}</div>
            </div>
            <span class="px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wider {toneClass(signal.state)}">
              {humanize(signal.state)}
            </span>
          </div>
          <p class="mt-2 text-xs leading-5 text-text-muted">{signal.detail}</p>
        </div>
      {/each}
    </div>
  </div>

  <div class="space-y-3">
    <div class="border border-border-subtle bg-surface-2 p-3">
      <div class="text-[10px] uppercase tracking-wider text-text-muted">Risk Map</div>
      <p class="mt-2 text-sm leading-6 text-text-secondary">{analysis.riskSummary}</p>
    </div>

    <div class="grid gap-2 sm:grid-cols-3 lg:grid-cols-1">
      <div class="border border-border-subtle bg-surface-2 p-3">
        <div class="text-[10px] uppercase tracking-wider text-text-muted">Support</div>
        <div class="mt-1 font-mono text-sm text-text-primary">
          {#if analysis.levels.support != null}
            {formatPrice(analysis.levels.support)}
          {:else}
            n/a
          {/if}
        </div>
      </div>
      <div class="border border-border-subtle bg-surface-2 p-3">
        <div class="text-[10px] uppercase tracking-wider text-text-muted">Resistance</div>
        <div class="mt-1 font-mono text-sm text-text-primary">
          {#if analysis.levels.resistance != null}
            {formatPrice(analysis.levels.resistance)}
          {:else}
            n/a
          {/if}
        </div>
      </div>
      <div class="border border-border-subtle bg-surface-2 p-3">
        <div class="text-[10px] uppercase tracking-wider text-text-muted">Invalidation</div>
        <div class="mt-1 font-mono text-sm text-text-primary">
          {#if analysis.levels.invalidation != null}
            {formatPrice(analysis.levels.invalidation)}
          {:else}
            n/a
          {/if}
        </div>
      </div>
    </div>

    <div class="border border-border-subtle bg-surface-2 p-3">
      <div class="text-[10px] uppercase tracking-wider text-text-muted">Headline Read</div>
      <div class="mt-2 flex items-center gap-2">
        <span class="px-1.5 py-0.5 text-[10px] font-semibold uppercase tracking-wider {toneClass(analysis.newsBias)}">
          {humanize(analysis.newsBias)}
        </span>
        <span class="text-xs text-text-muted">{analysis.headlineCount} linked headlines</span>
      </div>
    </div>
  </div>
</div>
