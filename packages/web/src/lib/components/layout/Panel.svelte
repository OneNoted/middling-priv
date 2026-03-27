<script lang="ts">
  import { ChevronDown, ChevronRight } from 'lucide-svelte';
  import type { Snippet } from 'svelte';

  interface Props {
    title: string;
    collapsed?: boolean;
    class?: string;
    delay?: number;
    children: Snippet;
    headerRight?: Snippet;
  }

  let {
    title,
    collapsed = $bindable(false),
    class: className = '',
    delay = 0,
    children,
    headerRight,
  }: Props = $props();
</script>

<div
  class="border border-[rgba(255,255,255,0.06)] bg-surface-1 panel-enter {className}"
  style:animation-delay="{delay}ms"
>
  <!-- Header -->
  <div class="flex items-center justify-between border-b border-[rgba(255,255,255,0.04)] px-3 py-2">
    <button
      class="flex items-center gap-2 text-xs font-semibold uppercase tracking-wider text-amber hover:text-accent-hover transition-colors"
      onclick={() => collapsed = !collapsed}
    >
      {#if collapsed}
        <ChevronRight size={12} strokeWidth={1.5} />
      {:else}
        <ChevronDown size={12} strokeWidth={1.5} />
      {/if}
      {title}
    </button>
    {#if headerRight && !collapsed}
      {@render headerRight()}
    {/if}
  </div>

  <!-- Body -->
  {#if !collapsed}
    <div class="overflow-auto">
      {@render children()}
    </div>
  {/if}
</div>
