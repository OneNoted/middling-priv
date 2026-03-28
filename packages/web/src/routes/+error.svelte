<script lang="ts">
  import { page } from '$app/stores';
</script>

<div class="flex items-center justify-center h-full">
  <div class="border border-[rgba(224,82,82,0.2)] bg-surface-1 p-8 max-w-md text-center panel-enter">
    <div class="text-amber font-mono text-4xl mb-2">{$page.status}</div>
    <div class="text-text-primary text-sm mb-1">Something went wrong</div>
    <div class="text-text-muted text-xs mb-4">{$page.error?.message}</div>
    <a
      href="/"
      class="text-xs text-amber hover:text-accent-hover transition-colors px-3 py-1.5 border border-[rgba(255,255,255,0.06)]"
    >
      Return to dashboard
    </a>
  </div>
</div>
