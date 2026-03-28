<script lang="ts">
  import { keyboard } from '$lib/stores/keyboard.svelte';
  import type { Snippet } from 'svelte';

  interface Tab {
    id: string;
    label: string;
  }

  interface Props {
    tabs: Tab[];
    active?: string;
    keyboardEnabled?: boolean;
    children: Snippet<[string]>;
  }

  let { tabs, active = $bindable(tabs[0]?.id ?? ''), keyboardEnabled = false, children }: Props = $props();

  // Register number key shortcuts when enabled
  $effect(() => {
    if (!keyboardEnabled) return;

    const cleanups = tabs.slice(0, 9).map((tab, i) =>
      keyboard.register(String(i + 1), () => {
        active = tab.id;
        return true;
      }, 5),
    );

    return () => cleanups.forEach((fn) => fn());
  });
</script>

<div>
  <!-- Tab bar -->
  <div class="flex items-center gap-1 border-b border-[rgba(255,255,255,0.04)] px-3 py-1.5">
    {#each tabs as tab, i}
      <button
        class="px-2.5 py-1 text-xs font-medium transition-colors"
        class:text-amber={active === tab.id}
        class:bg-amber-dim={active === tab.id}
        class:text-text-muted={active !== tab.id}
        class:hover:text-text-primary={active !== tab.id}
        onclick={() => active = tab.id}
      >
        {#if keyboardEnabled}
          <span class="text-[9px] text-text-muted mr-0.5">{i + 1}</span>
        {/if}
        {tab.label}
      </button>
    {/each}
  </div>

  <!-- Content -->
  <div>
    {@render children(active)}
  </div>
</div>
