<script lang="ts">
  import type { CountryCode, CountryProfile, CountryIndicator, IndicatorCategory } from '@middling/shared';
  import { COUNTRY_PROFILES, CATEGORY_ORDER } from '@middling/shared';
  import { getCountryIndicators } from '$lib/api/economy';
  import CountryTabs from '$lib/components/economy/CountryTabs.svelte';
  import CategorySection from '$lib/components/economy/CategorySection.svelte';
  import LoadingSkeleton from '$lib/components/ui/LoadingSkeleton.svelte';
  import { TrendingUp, TrendingDown, Activity } from 'lucide-svelte';

  let selectedCountry: CountryCode = $state('US');
  let indicators: CountryIndicator[] = $state([]);
  let loading = $state(true);

  let currentProfile = $derived(
    COUNTRY_PROFILES.find(c => c.code === selectedCountry) ?? COUNTRY_PROFILES[0]
  );

  let indicatorsByCategory = $derived.by(() => {
    const map = new Map<IndicatorCategory, CountryIndicator[]>();
    for (const ind of indicators) {
      const list = map.get(ind.category) ?? [];
      list.push(ind);
      map.set(ind.category, list);
    }
    return map;
  });

  let categories = $derived(
    CATEGORY_ORDER.filter(cat => indicatorsByCategory.has(cat))
  );

  // Aggregate stats
  let improving = $derived(indicators.filter(i => i.change > 0).length);
  let declining = $derived(indicators.filter(i => i.change < 0).length);
  let unchanged = $derived(indicators.filter(i => i.change === 0).length);

  const TIER_LABELS: Record<string, string> = {
    primary: 'Deep Coverage',
    secondary: 'Core Indicators',
    tertiary: 'Key Metrics',
  };

  async function loadIndicators(country: CountryCode) {
    loading = true;
    try {
      indicators = await getCountryIndicators(country);
    } catch {
      indicators = [];
    } finally {
      loading = false;
    }
  }

  $effect(() => {
    loadIndicators(selectedCountry);
  });

  function handleCountryChange(code: CountryCode) {
    selectedCountry = code;
  }
</script>

<div class="space-y-0.5 p-2">
  <!-- Country selector bar -->
  <div class="border border-border bg-surface-1 panel-enter">
    <CountryTabs
      countries={COUNTRY_PROFILES}
      active={selectedCountry}
      onchange={handleCountryChange}
    />
  </div>

  <!-- Country header banner -->
  <div class="border border-border bg-surface-1 panel-enter" style:animation-delay="40ms">
    <div class="flex items-stretch">
      <!-- Flag + Identity -->
      <div class="flex items-center gap-3.5 px-4 py-3 flex-1 min-w-0">
        <span class="text-3xl leading-none">{currentProfile.flag}</span>
        <div class="min-w-0">
          <h2 class="text-base font-semibold text-text-primary leading-tight truncate">
            {currentProfile.name}
          </h2>
          <div class="flex items-center gap-1.5 mt-0.5">
            <span class="text-[9px] uppercase tracking-widest text-text-muted font-medium">
              {TIER_LABELS[currentProfile.tier] ?? currentProfile.tier}
            </span>
            <span class="text-[9px] text-border-strong">/</span>
            <span class="font-mono text-[10px] text-text-muted tracking-wide">{currentProfile.currency}</span>
          </div>
        </div>
      </div>

      <!-- Aggregate stats strip (right side) -->
      {#if !loading && indicators.length > 0}
        <div class="flex items-center gap-4 px-4 border-l border-border-subtle">
          <div class="text-center">
            <div class="font-mono text-sm tabular-nums text-text-primary">{indicators.length}</div>
            <div class="text-[8px] uppercase tracking-widest text-text-muted mt-0.5">Total</div>
          </div>
          <div class="h-6 w-px bg-border-subtle"></div>
          <div class="flex items-center gap-1">
            <TrendingUp size={11} strokeWidth={2} class="text-gain" />
            <span class="font-mono text-xs tabular-nums text-gain">{improving}</span>
          </div>
          <div class="flex items-center gap-1">
            <TrendingDown size={11} strokeWidth={2} class="text-loss" />
            <span class="font-mono text-xs tabular-nums text-loss">{declining}</span>
          </div>
          {#if unchanged > 0}
            <div class="flex items-center gap-1">
              <Activity size={11} strokeWidth={2} class="text-text-muted" />
              <span class="font-mono text-xs tabular-nums text-text-muted">{unchanged}</span>
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </div>

  <!-- Content -->
  {#if loading}
    <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-0.5 panel-enter" style:animation-delay="80ms">
      {#each Array(12) as _, i}
        <div class="border border-border bg-surface-1 p-3">
          <LoadingSkeleton variant="text" lines={3} />
        </div>
      {/each}
    </div>
  {:else if indicators.length === 0}
    <div class="border border-border bg-surface-1 p-8 text-center panel-enter" style:animation-delay="80ms">
      <div class="text-sm text-text-muted">No indicators available for {currentProfile.name}</div>
    </div>
  {:else}
    {#each categories as cat, i (cat)}
      <CategorySection
        category={cat}
        indicators={indicatorsByCategory.get(cat) ?? []}
        delay={80 + i * 40}
      />
    {/each}
  {/if}
</div>
