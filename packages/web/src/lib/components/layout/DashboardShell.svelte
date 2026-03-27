<script lang="ts">
  import Sidebar from './Sidebar.svelte';
  import TopBar from './TopBar.svelte';
  import SymbolSearch from '../market/SymbolSearch.svelte';
  import type { Snippet } from 'svelte';

  interface Props {
    children: Snippet;
  }

  let { children }: Props = $props();
</script>

<div class="grain-overlay relative flex h-screen w-screen overflow-hidden bg-surface-0">
  <Sidebar />
  <div class="flex flex-1 flex-col overflow-hidden">
    <TopBar />
    <main class="flex-1 overflow-auto p-2">
      {@render children()}
    </main>
  </div>
  <SymbolSearch />
</div>
