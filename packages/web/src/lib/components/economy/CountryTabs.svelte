<script lang="ts">
  import type { CountryCode, CountryProfile } from '@middling/shared';
  import { ChevronDown } from 'lucide-svelte';

  interface Props {
    countries: CountryProfile[];
    active: CountryCode;
    onchange?: (code: CountryCode) => void;
  }

  let { countries, active, onchange }: Props = $props();

  let g7 = $derived(countries.filter(c => c.tier !== 'tertiary'));
  let tertiary = $derived(countries.filter(c => c.tier === 'tertiary'));
  let moreOpen = $state(false);

  function select(code: CountryCode) {
    moreOpen = false;
    onchange?.(code);
  }
</script>

<div class="relative flex items-center px-2 py-1">
  <!-- G7 tabs -->
  <div class="flex items-center gap-0.5">
    {#each g7 as country}
      {@const isActive = active === country.code}
      <button
        onclick={() => select(country.code)}
        class="group relative flex items-center gap-1.5 px-3 py-2 text-xs font-medium transition-all duration-150"
        class:text-amber={isActive}
        class:text-text-muted={!isActive}
        class:hover:text-text-primary={!isActive}
      >
        <span class="text-sm">{country.flag}</span>
        <span class="font-mono tracking-wide">{country.code}</span>

        <!-- Active indicator bar -->
        {#if isActive}
          <span class="absolute bottom-0 left-2 right-2 h-[2px] bg-amber"></span>
        {:else}
          <span class="absolute bottom-0 left-2 right-2 h-[2px] bg-transparent group-hover:bg-border transition-colors"></span>
        {/if}
      </button>
    {/each}
  </div>

  <!-- Separator -->
  <div class="mx-1.5 h-4 w-px bg-border-subtle"></div>

  <!-- More dropdown -->
  {#if tertiary.length > 0}
    {#each [tertiary.some(c => c.code === active)] as tertiaryActive}
    <div class="relative">
      <button
        onclick={() => moreOpen = !moreOpen}
        class="group relative flex items-center gap-1 px-3 py-2 text-xs font-medium transition-all duration-150"
        class:text-amber={tertiaryActive}
        class:text-text-muted={!tertiaryActive}
        class:hover:text-text-primary={!tertiaryActive}
      >
        {#if tertiaryActive}
          <span class="text-sm">{countries.find(c => c.code === active)?.flag}</span>
          <span class="font-mono tracking-wide">{active}</span>
        {:else}
          <span class="text-[10px] uppercase tracking-wider">More</span>
        {/if}
        <ChevronDown
          size={11} strokeWidth={1.5}
          class="transition-transform duration-150 {moreOpen ? 'rotate-180' : ''}"
        />
        {#if tertiaryActive}
          <span class="absolute bottom-0 left-2 right-2 h-[2px] bg-amber"></span>
        {/if}
      </button>

      {#if moreOpen}
        <!-- Backdrop -->
        <button
          class="fixed inset-0 z-40"
          onclick={() => moreOpen = false}
          aria-label="Close dropdown"
        ></button>

        <!-- Flyout -->
        <div class="absolute top-full left-0 z-50 mt-1.5 border border-border bg-surface-1 shadow-xl min-w-[180px] py-1 panel-enter">
          <div class="px-3 py-1.5 text-[9px] uppercase tracking-widest text-text-muted">
            Emerging Markets
          </div>
          {#each tertiary as country}
            {@const isActive = active === country.code}
            <button
              onclick={() => select(country.code)}
              class="flex w-full items-center gap-2.5 px-3 py-2 text-xs transition-colors"
              class:text-amber={isActive}
              class:bg-amber-dim={isActive}
              class:text-text-secondary={!isActive}
              class:hover:bg-surface-2={!isActive}
            >
              <span class="text-sm">{country.flag}</span>
              <span class="font-mono font-medium tracking-wide w-6">{country.code}</span>
              <span class="text-text-muted truncate">{country.name}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
    {/each}
  {/if}
</div>
