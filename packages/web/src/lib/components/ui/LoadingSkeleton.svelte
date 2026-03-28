<script lang="ts">
  interface Props {
    variant?: 'text' | 'card' | 'chart' | 'row';
    width?: string;
    height?: string;
    lines?: number;
    class?: string;
  }

  let { variant = 'text', width, height, lines = 3, class: className = '' }: Props = $props();
</script>

{#if variant === 'text'}
  <div class="space-y-1.5 {className}">
    {#each Array(lines) as _, i}
      <div
        class="h-3 skeleton-shimmer"
        style:width={i === lines - 1 ? '60%' : '100%'}
      ></div>
    {/each}
  </div>
{:else if variant === 'card'}
  <div
    class="skeleton-shimmer {className}"
    style:width={width ?? '100%'}
    style:height={height ?? '80px'}
  ></div>
{:else if variant === 'chart'}
  <div
    class="skeleton-shimmer {className}"
    style:width={width ?? '100%'}
    style:height={height ?? '480px'}
  ></div>
{:else if variant === 'row'}
  <div class="flex items-center gap-3 px-3 py-2.5 {className}">
    <div class="h-4 w-20 skeleton-shimmer"></div>
    <div class="h-3 flex-1 skeleton-shimmer"></div>
    <div class="h-4 w-16 skeleton-shimmer"></div>
    <div class="h-4 w-14 skeleton-shimmer"></div>
  </div>
{/if}
