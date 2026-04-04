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

<div class="flex items-center border-b border-border-subtle px-3 py-1.5 relative">
  <div class="flex items-center gap-1">
    {#each g7 as country}
      <button
        onclick={() => select(country.code)}
        class="px-2.5 py-1 text-xs font-medium transition-colors flex items-center gap-1.5"
        class:text-amber={active === country.code}
        class:bg-amber-dim={active === country.code}
        class:text-text-muted={active !== country.code}
        class:hover:text-text-primary={active !== country.code}
      >
        <span>{country.flag}</span>
        <span>{country.code}</span>
      </button>
    {/each}
  </div>

  {#if tertiary.length > 0}
    <div class="relative ml-1">
      <button
        onclick={() => moreOpen = !moreOpen}
        class="px-2.5 py-1 text-xs font-medium text-text-muted hover:text-text-primary transition-colors flex items-center gap-1"
        class:text-amber={tertiary.some(c => c.code === active)}
        class:bg-amber-dim={tertiary.some(c => c.code === active)}
      >
        {#if tertiary.some(c => c.code === active)}
          {countries.find(c => c.code === active)?.flag}
          {active}
        {:else}
          More
        {/if}
        <ChevronDown size={12} strokeWidth={1.5} />
      </button>

      {#if moreOpen}
        <button
          class="fixed inset-0 z-40"
          onclick={() => moreOpen = false}
          aria-label="Close dropdown"
        ></button>
        <div class="absolute top-full left-0 z-50 mt-1 border border-border bg-surface-1 shadow-lg min-w-[140px]">
          {#each tertiary as country}
            <button
              onclick={() => select(country.code)}
              class="flex w-full items-center gap-2 px-3 py-2 text-xs transition-colors"
              class:text-amber={active === country.code}
              class:bg-amber-dim={active === country.code}
              class:text-text-secondary={active !== country.code}
              class:hover:bg-surface-2={active !== country.code}
            >
              <span>{country.flag}</span>
              <span class="font-medium">{country.code}</span>
              <span class="text-text-muted">{country.name}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>
