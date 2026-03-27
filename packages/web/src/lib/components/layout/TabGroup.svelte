<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Tab {
    id: string;
    label: string;
  }

  interface Props {
    tabs: Tab[];
    active?: string;
    children: Snippet<[string]>;
  }

  let { tabs, active = $bindable(tabs[0]?.id ?? ''), children }: Props = $props();
</script>

<div>
  <!-- Tab bar -->
  <div class="flex items-center gap-1 border-b border-[rgba(255,255,255,0.04)] px-3 py-1.5">
    {#each tabs as tab}
      <button
        class="px-2.5 py-1 text-xs font-medium transition-colors"
        class:text-amber={active === tab.id}
        class:bg-amber-dim={active === tab.id}
        class:text-text-muted={active !== tab.id}
        class:hover:text-text-primary={active !== tab.id}
        onclick={() => active = tab.id}
      >
        {tab.label}
      </button>
    {/each}
  </div>

  <!-- Content -->
  <div>
    {@render children(active)}
  </div>
</div>
