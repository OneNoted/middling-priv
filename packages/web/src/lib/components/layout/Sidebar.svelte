<script lang="ts">
  import { page } from '$app/stores';
  import {
    LayoutDashboard,
    TrendingUp,
    Bitcoin,
    ArrowLeftRight,
    Calendar,
    Star,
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
    { href: '/', label: 'Dashboard', icon: LayoutDashboard },
    { href: '/markets', label: 'Markets', icon: TrendingUp },
    { href: '/crypto', label: 'Crypto', icon: Bitcoin },
    { href: '/forex', label: 'Forex', icon: ArrowLeftRight },
    { href: '/economic', label: 'Economic', icon: Calendar },
    { href: '/watchlists', label: 'Watchlists', icon: Star },
  ];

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
  class="flex flex-col border-r border-[rgba(255,255,255,0.06)] bg-surface-1 transition-all duration-200"
  class:w-48={!collapsed}
  class:w-14={collapsed}
>
  <div class="flex h-12 items-center justify-between border-b border-[rgba(255,255,255,0.06)] px-3">
    {#if !collapsed}
      <span class="text-sm font-semibold text-amber tracking-widest">MIDDLING</span>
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
        class="relative flex items-center gap-3 px-2.5 py-2 text-sm transition-colors"
        class:text-amber={isActive}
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
</aside>
