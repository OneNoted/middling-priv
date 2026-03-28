<script lang="ts" module>
  let _openFn: (() => void) | null = null;
  export function openSearch() {
    _openFn?.();
  }
</script>

<script lang="ts">
  import { goto } from '$app/navigation';
  import { searchSymbols } from '$lib/api/market';
  import { Search, ArrowRight } from 'lucide-svelte';
  import type { SymbolInfo } from '@middling/shared';

  let open = $state(false);

  // Register opener for external callers
  $effect(() => {
    _openFn = () => { open = true; };
    return () => { _openFn = null; };
  });
  let query = $state('');
  let results: SymbolInfo[] = $state([]);
  let selectedIndex = $state(0);
  let loading = $state(false);
  let inputEl = $state<HTMLInputElement | undefined>(undefined);
  let debounceTimer: ReturnType<typeof setTimeout>;

  // Global keyboard shortcut: / to open
  function handleGlobalKeydown(e: KeyboardEvent) {
    if (e.key === '/' && !open && !(e.target instanceof HTMLInputElement) && !(e.target instanceof HTMLTextAreaElement)) {
      e.preventDefault();
      open = true;
    }
    if (e.key === 'Escape' && open) {
      close();
    }
  }

  function close() {
    open = false;
    query = '';
    results = [];
    selectedIndex = 0;
  }

  function handleInput() {
    clearTimeout(debounceTimer);
    if (!query.trim()) {
      results = [];
      return;
    }
    loading = true;
    debounceTimer = setTimeout(async () => {
      try {
        results = await searchSymbols(query);
        selectedIndex = 0;
      } catch {
        results = [];
      } finally {
        loading = false;
      }
    }, 150);
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') {
      e.preventDefault();
      selectedIndex = Math.min(selectedIndex + 1, results.length - 1);
    } else if (e.key === 'ArrowUp') {
      e.preventDefault();
      selectedIndex = Math.max(selectedIndex - 1, 0);
    } else if (e.key === 'Enter' && results[selectedIndex]) {
      e.preventDefault();
      navigate(results[selectedIndex].symbol);
    }
  }

  function navigate(symbol: string) {
    close();
    goto(`/markets/${encodeURIComponent(symbol)}`);
  }

  const ASSET_LABELS: Record<string, string> = {
    equity: 'Stock',
    crypto: 'Crypto',
    forex: 'Forex',
    commodity: 'Commodity',
    index: 'Index',
  };

  // Focus input when opened
  $effect(() => {
    if (open && inputEl) {
      inputEl.focus();
    }
  });
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

{#if open}
  <!-- Backdrop -->
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div
    class="fixed inset-0 z-50 flex items-start justify-center pt-[15vh] bg-black/60 backdrop-blur-sm"
    onclick={close}
  >
    <!-- Panel -->
    <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
    <div
      class="w-full max-w-lg border border-border-strong bg-surface-1 shadow-2xl panel-enter"
      onclick={(e) => e.stopPropagation()}
    >
      <!-- Search input -->
      <div class="flex items-center gap-3 border-b border-border px-4 py-3">
        <Search size={16} strokeWidth={1.5} class="text-amber shrink-0" />
        <input
          bind:this={inputEl}
          bind:value={query}
          oninput={handleInput}
          onkeydown={handleKeydown}
          type="text"
          placeholder="Search symbols..."
          class="flex-1 bg-transparent text-sm text-text-primary placeholder:text-text-muted outline-none"
        />
        <kbd class="border border-border-strong px-1.5 py-0.5 text-[10px] text-text-muted font-mono">ESC</kbd>
      </div>

      <!-- Results -->
      {#if results.length > 0}
        <div class="max-h-80 overflow-y-auto py-1">
          {#each results as result, i}
            <button
              class="flex w-full items-center justify-between px-4 py-2.5 text-left transition-colors"
              class:bg-surface-2={i === selectedIndex}
              onmouseenter={() => selectedIndex = i}
              onclick={() => navigate(result.symbol)}
            >
              <div class="flex items-center gap-3">
                <span class="font-mono text-sm font-medium text-text-primary w-20">{result.symbol}</span>
                <span class="text-sm text-text-secondary truncate">{result.name}</span>
              </div>
              <div class="flex items-center gap-2">
                <span class="text-[10px] uppercase tracking-wider text-text-muted">{ASSET_LABELS[result.assetClass] ?? result.assetClass}</span>
                {#if i === selectedIndex}
                  <ArrowRight size={12} strokeWidth={1.5} class="text-amber" />
                {/if}
              </div>
            </button>
          {/each}
        </div>
      {:else if query.trim() && !loading}
        <div class="px-4 py-8 text-center text-sm text-text-muted">No results for "{query}"</div>
      {:else if !query.trim()}
        <div class="px-4 py-8 text-center text-sm text-text-muted">Type to search symbols</div>
      {/if}
    </div>
  </div>
{/if}
