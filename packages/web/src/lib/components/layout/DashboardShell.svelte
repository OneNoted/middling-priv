<script lang="ts">
  import { page } from '$app/stores';
  import Sidebar from './Sidebar.svelte';
  import TopBar from './TopBar.svelte';
  import SymbolSearch from '../market/SymbolSearch.svelte';
  import { keyboard } from '$lib/stores/keyboard.svelte';
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();

  function handleKeydown(e: KeyboardEvent) {
    keyboard.handle(e);
  }
</script>

<svelte:window onkeydown={handleKeydown} />

<div class="grain-overlay relative flex h-screen w-screen overflow-hidden bg-surface-0">
  <Sidebar />
  <div class="flex flex-1 flex-col overflow-hidden">
    <TopBar />
    <main class="flex-1 overflow-auto p-2">
      {#key $page.url.pathname}
        <div class="panel-enter">
          {@render children()}
        </div>
      {/key}
    </main>
  </div>
  <SymbolSearch />
</div>
