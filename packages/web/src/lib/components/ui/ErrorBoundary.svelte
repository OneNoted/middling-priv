<script lang="ts">
  import { AlertTriangle } from 'lucide-svelte';
  import type { Snippet } from 'svelte';

  interface Props {
    error?: Error | string | null;
    onRetry?: () => void;
    children: Snippet;
  }

  let { error = null, onRetry, children }: Props = $props();

  let message = $derived(
    error instanceof Error ? error.message : (error ?? 'An unexpected error occurred'),
  );
</script>

{#if error}
  <div class="border border-[rgba(224,82,82,0.2)] bg-loss-bg p-6 text-center panel-enter">
    <AlertTriangle size={20} strokeWidth={1.5} class="mx-auto text-loss mb-2" />
    <div class="text-loss text-sm font-medium mb-1">Something went wrong</div>
    <div class="text-text-muted text-xs mb-3">{message}</div>
    {#if onRetry}
      <button
        onclick={onRetry}
        class="text-xs text-amber hover:text-accent-hover transition-colors px-3 py-1.5 border border-[rgba(255,255,255,0.06)]"
      >
        Try again
      </button>
    {/if}
  </div>
{:else}
  {@render children()}
{/if}
