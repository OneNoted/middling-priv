<script lang="ts">
  import '../app.css';
  import DashboardShell from '$lib/components/layout/DashboardShell.svelte';

  let { children } = $props();
</script>

<svelte:head>
  <title>Middling</title>
</svelte:head>

<DashboardShell>
  {@render children()}
</DashboardShell>
