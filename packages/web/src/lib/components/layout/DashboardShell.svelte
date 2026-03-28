<script lang="ts">
  import { page } from '$app/stores';
  import Sidebar from './Sidebar.svelte';
  import TopBar from './TopBar.svelte';
  import SymbolSearch from '../market/SymbolSearch.svelte';
  import { untrack } from 'svelte';
  import { keyboard } from '$lib/stores/keyboard.svelte';
  import { settings } from '$lib/stores/settings.svelte';
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();

  $effect(() => {
    untrack(() => settings.init());
  });

  function handleKeydown(e: KeyboardEvent) {
    keyboard.handle(e);
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="grain-overlay relative flex flex-col h-screen w-screen overflow-hidden bg-surface-0">
  <div class="h-0.5 w-full bg-amber shrink-0"></div>
  <div class="flex flex-1 overflow-hidden">
    <Sidebar />
    <div class="flex flex-1 flex-col overflow-hidden">
      <TopBar />
      <main class="flex-1 overflow-auto p-2">
        {#key `${$page.url.pathname}-${settings.themeVersion}`}
          <div class="panel-enter">
            {@render children()}
          </div>
        {/key}
      </main>
    </div>
    <SymbolSearch />
  </div>
</div>
