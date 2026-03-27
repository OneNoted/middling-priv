<script lang="ts">
  import { page } from '$app/stores';

  let symbol = $derived($page.params.symbol);
</script>

<div class="border border-[rgba(255,255,255,0.06)] bg-surface-1 p-6 panel-enter">
  <h1 class="text-sm font-semibold uppercase tracking-wider text-amber mb-4">{symbol}</h1>
  <p class="text-text-muted text-sm">Symbol detail page — chart and data coming in Phase 1.</p>
</div>
