<script lang="ts">
  import { page } from '$app/stores';
  import {
    Gauge,
    ChartCandlestick,
    Bitcoin,
    Banknote,
    Landmark,
    Globe,
    Eye,
    Settings,
    PanelLeftClose,
    PanelLeftOpen,
  } from 'lucide-svelte';
  interface NavItem {
    href: string;
    label: string;
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    icon: any;
  }

  const navItems: NavItem[] = [
    { href: '/', label: 'Dashboard', icon: Gauge },
    { href: '/markets', label: 'Markets', icon: ChartCandlestick },
    { href: '/crypto', label: 'Crypto', icon: Bitcoin },
    { href: '/forex', label: 'Forex', icon: Banknote },
    { href: '/economic', label: 'Economic', icon: Landmark },
    { href: '/economy', label: 'Economy', icon: Globe },
    { href: '/watchlists', label: 'Watchlists', icon: Eye },
  ];

  let dateLabel = $derived.by(() => {
    const d = new Date();
    const day = d.toLocaleDateString('en-US', { weekday: 'short' });
    const month = d.toLocaleDateString('en-US', { month: 'short' });
    const date = d.getDate();
    return `${day} \u00b7 ${month} ${date}`;
  });

  let autoCollapsed = $state(false);
  let manualOverride = $state<boolean | null>(null);
  let collapsed = $derived(manualOverride ?? autoCollapsed);

  // Auto-collapse on narrow viewports
  $effect(() => {
    const mql = window.matchMedia('(max-width: 768px)');
    function handle(e: MediaQueryListEvent | MediaQueryList) {
      autoCollapsed = e.matches;
      manualOverride = null;
    }
    handle(mql);
    mql.addEventListener('change', handle);
    return () => mql.removeEventListener('change', handle);
  });
</script>

<aside
  class="flex flex-col border-r border-border bg-surface-1 transition-all duration-200"
  class:w-48={!collapsed}
  class:w-14={collapsed}
>
  <div class="flex h-16 items-center justify-between border-b border-border px-3">
    {#if !collapsed}
      <span class="text-xs text-text-secondary tracking-wide">{dateLabel}</span>
    {/if}
    <button
      onclick={() => manualOverride = !collapsed}
      class="flex h-7 w-7 items-center justify-center text-text-muted hover:text-amber transition-colors"
      title={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
    >
      {#if collapsed}
        <PanelLeftOpen size={16} strokeWidth={1.5} />
      {:else}
        <PanelLeftClose size={16} strokeWidth={1.5} />
      {/if}
    </button>
  </div>

  <nav class="flex flex-col gap-0.5 p-2">
    {#each navItems as item}
      {@const Icon = item.icon}
      {@const isActive = $page.url.pathname === item.href ||
        (item.href !== '/' && $page.url.pathname.startsWith(item.href))}
      <a
        href={item.href}
        class="relative flex items-center gap-3 px-2.5 py-2.5 text-sm transition-colors"
        class:text-amber={isActive}
        class:bg-amber-dim={isActive}
        class:text-text-secondary={!isActive}
        class:hover:bg-surface-2={!isActive}
        class:hover:text-text-primary={!isActive}
        title={collapsed ? item.label : undefined}
      >
        {#if isActive}
          <span class="absolute left-0 top-1.5 bottom-1.5 w-0.5 bg-amber rounded-r-sm"></span>
        {/if}
        <span class="w-5 flex items-center justify-center">
          <Icon size={18} strokeWidth={1.5} />
        </span>
        {#if !collapsed}
          <span>{item.label}</span>
        {/if}
      </a>
    {/each}
  </nav>

  <!-- Settings link pinned to bottom -->
  {#each ['/settings'] as settingsHref}
    {@const isActive = $page.url.pathname.startsWith(settingsHref)}
    <div class="mt-auto border-t border-border p-2">
      <a
        href={settingsHref}
        class="relative flex items-center gap-3 px-2.5 py-2.5 text-sm transition-colors"
        class:text-amber={isActive}
        class:bg-amber-dim={isActive}
        class:text-text-secondary={!isActive}
        class:hover:bg-surface-2={!isActive}
        class:hover:text-text-primary={!isActive}
        title={collapsed ? 'Settings' : undefined}
      >
        {#if isActive}
          <span class="absolute left-0 top-1.5 bottom-1.5 w-0.5 bg-amber rounded-r-sm"></span>
        {/if}
        <span class="w-5 flex items-center justify-center">
          <Settings size={18} strokeWidth={1.5} />
        </span>
        {#if !collapsed}
          <span>Settings</span>
        {/if}
      </a>
    </div>
  {/each}
</aside>
