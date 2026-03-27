<script lang="ts">
  import WatchlistTable from '$lib/components/watchlist/WatchlistTable.svelte';
  import {
    getWatchlists,
    createWatchlist,
    deleteWatchlist,
    addSymbolToWatchlist,
    removeSymbolFromWatchlist,
  } from '$lib/api/watchlist';
  import { searchSymbols } from '$lib/api/market';
  import { Plus, Trash2, Search } from 'lucide-svelte';
  import type { Watchlist, SymbolInfo } from '@middling/shared';

  let watchlists: Watchlist[] = $state([]);
  let activeId: string = $state('');
  let loading = $state(true);

  // Add symbol form
  let addQuery = $state('');
  let addResults: SymbolInfo[] = $state([]);
  let addDebounce: ReturnType<typeof setTimeout>;

  // New watchlist form
  let showNewForm = $state(false);
  let newName = $state('');

  $effect(() => {
    loadWatchlists();
  });

  async function loadWatchlists() {
    try {
      watchlists = await getWatchlists();
      if (watchlists.length > 0 && !activeId) {
        activeId = watchlists[0].id;
      }
    } catch (err) {
      console.error('Failed to load watchlists:', err);
    } finally {
      loading = false;
    }
  }

  let activeWatchlist = $derived(watchlists.find((w) => w.id === activeId));

  async function handleCreateWatchlist() {
    if (!newName.trim()) return;
    const wl = await createWatchlist(newName.trim());
    watchlists = [...watchlists, wl];
    activeId = wl.id;
    newName = '';
    showNewForm = false;
  }

  async function handleDeleteWatchlist(id: string) {
    await deleteWatchlist(id);
    watchlists = watchlists.filter((w) => w.id !== id);
    if (activeId === id) {
      activeId = watchlists[0]?.id ?? '';
    }
  }

  async function handleAddSymbol(symbol: string) {
    if (!activeWatchlist) return;
    const updated = await addSymbolToWatchlist(activeWatchlist.id, symbol);
    watchlists = watchlists.map((w) => (w.id === updated.id ? updated : w));
    addQuery = '';
    addResults = [];
  }

  async function handleRemoveSymbol(symbol: string) {
    if (!activeWatchlist) return;
    const updated = await removeSymbolFromWatchlist(activeWatchlist.id, symbol);
    watchlists = watchlists.map((w) => (w.id === updated.id ? updated : w));
  }

  function handleAddSearch() {
    clearTimeout(addDebounce);
    if (!addQuery.trim()) {
      addResults = [];
      return;
    }
    addDebounce = setTimeout(async () => {
      addResults = await searchSymbols(addQuery);
    }, 200);
  }
</script>

<div class="space-y-0.5">
  <!-- Watchlist tabs -->
  <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 panel-enter">
    <div class="flex items-center gap-1 px-3 py-2 border-b border-[rgba(255,255,255,0.04)] overflow-x-auto">
      {#each watchlists as wl}
        <button
          class="flex items-center gap-2 px-3 py-1.5 text-xs font-medium transition-colors shrink-0"
          class:text-amber={activeId === wl.id}
          class:bg-amber-dim={activeId === wl.id}
          class:text-text-secondary={activeId !== wl.id}
          class:hover:text-text-primary={activeId !== wl.id}
          onclick={() => activeId = wl.id}
        >
          {wl.name}
          <span class="text-text-muted text-[10px]">({wl.symbols.length})</span>
        </button>
      {/each}

      <button
        class="flex items-center gap-1 px-2 py-1.5 text-xs text-text-muted hover:text-amber transition-colors shrink-0"
        onclick={() => showNewForm = !showNewForm}
      >
        <Plus size={12} strokeWidth={1.5} />
        New
      </button>
    </div>

    <!-- New watchlist form -->
    {#if showNewForm}
      <div class="flex items-center gap-2 px-3 py-2 border-b border-[rgba(255,255,255,0.04)]">
        <input
          bind:value={newName}
          onkeydown={(e) => { if (e.key === 'Enter') handleCreateWatchlist(); if (e.key === 'Escape') showNewForm = false; }}
          type="text"
          placeholder="Watchlist name..."
          class="flex-1 bg-transparent text-sm text-text-primary placeholder:text-text-muted outline-none"
        />
        <button
          onclick={handleCreateWatchlist}
          class="text-xs text-amber hover:text-accent-hover transition-colors px-2 py-1"
        >
          Create
        </button>
      </div>
    {/if}

    <!-- Table -->
    {#if activeWatchlist}
      <WatchlistTable
        watchlist={activeWatchlist}
        editable={true}
        onRemoveSymbol={handleRemoveSymbol}
      />
    {/if}
  </div>

  <!-- Add symbol -->
  {#if activeWatchlist}
    <div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-4 panel-enter" style:animation-delay="40ms">
      <h2 class="text-xs font-semibold uppercase tracking-wider text-amber mb-3">Add Symbol</h2>
      <div class="relative">
        <div class="flex items-center gap-2 border border-[rgba(255,255,255,0.06)] bg-surface-0 px-3 py-2">
          <Search size={14} strokeWidth={1.5} class="text-text-muted shrink-0" />
          <input
            bind:value={addQuery}
            oninput={handleAddSearch}
            type="text"
            placeholder="Search symbols to add..."
            class="flex-1 bg-transparent text-sm text-text-primary placeholder:text-text-muted outline-none"
          />
        </div>

        {#if addResults.length > 0}
          <div class="absolute top-full left-0 right-0 z-10 mt-0.5 border border-[rgba(255,255,255,0.08)] bg-surface-1 max-h-48 overflow-y-auto">
            {#each addResults as result}
              {@const alreadyAdded = activeWatchlist.symbols.includes(result.symbol)}
              <button
                class="flex w-full items-center justify-between px-3 py-2 text-left hover:bg-surface-2 transition-colors"
                class:opacity-40={alreadyAdded}
                disabled={alreadyAdded}
                onclick={() => handleAddSymbol(result.symbol)}
              >
                <div class="flex items-center gap-3">
                  <span class="font-mono text-sm text-text-primary">{result.symbol}</span>
                  <span class="text-sm text-text-secondary truncate">{result.name}</span>
                </div>
                {#if alreadyAdded}
                  <span class="text-[10px] text-text-muted">Added</span>
                {:else}
                  <Plus size={12} strokeWidth={1.5} class="text-amber" />
                {/if}
              </button>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  {/if}

  <!-- Watchlist actions -->
  {#if activeWatchlist && activeWatchlist.id !== 'default'}
    <div class="flex justify-end px-2">
      <button
        onclick={() => handleDeleteWatchlist(activeWatchlist!.id)}
        class="flex items-center gap-1.5 text-xs text-text-muted hover:text-loss transition-colors py-2"
      >
        <Trash2 size={12} strokeWidth={1.5} />
        Delete watchlist
      </button>
    </div>
  {/if}
</div>
