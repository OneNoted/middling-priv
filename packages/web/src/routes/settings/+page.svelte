<script lang="ts">
  import { Palette } from 'lucide-svelte';
  import { settings } from '$lib/stores/settings.svelte';
  import {
    FLAVORS, FLAVOR_NAMES, ACCENT_NAMES,
    FLAVOR_LABELS, ACCENT_LABELS,
    type Flavor, type AccentName,
  } from '$lib/themes/catppuccin';

  // ─── Section registry (extensibility pattern) ───

  interface Section {
    id: string;
    label: string;
    // eslint-disable-next-line @typescript-eslint/no-explicit-any
    icon: any;
  }

  const SECTIONS: Section[] = [
    { id: 'appearance', label: 'Appearance', icon: Palette },
  ];

  let activeSection = $state('appearance');

  // ─── Flavor preview data ───

  const FLAVOR_SURFACES: Record<Flavor, string[]> = {
    mocha:     ['#11111b', '#181825', '#1e1e2e', '#313244'],
    macchiato: ['#181926', '#1e2030', '#24273a', '#363a4f'],
    frappe:    ['#232634', '#292c3c', '#303446', '#414559'],
    latte:     ['#eff1f5', '#e6e9ef', '#dce0e8', '#ccd0da'],
  };

  function flavorPreviewColors(flavor: Flavor): string[] {
    return [...FLAVOR_SURFACES[flavor], FLAVORS[flavor].accents[settings.accent]];
  }

  function accentHex(accent: AccentName): string {
    return FLAVORS[settings.flavor].accents[accent];
  }
</script>

<div class="flex flex-col gap-6 max-w-4xl mx-auto">
  <!-- Page header -->
  <div class="panel-enter">
    <h1 class="text-lg font-medium text-text-primary tracking-tight">Settings</h1>
    <p class="text-xs text-text-muted mt-1">Configure your dashboard preferences</p>
  </div>

  <!-- Two-column layout -->
  <div class="flex gap-6">
    <!-- Left: Section nav -->
    <nav class="w-44 shrink-0 flex flex-col gap-0.5 panel-enter" style:animation-delay="40ms">
      {#each SECTIONS as section}
        {@const Icon = section.icon}
        {@const isActive = activeSection === section.id}
        <button
          onclick={() => activeSection = section.id}
          class="relative flex items-center gap-3 px-3 py-2.5 text-sm transition-colors text-left w-full"
          class:text-amber={isActive}
          class:bg-amber-dim={isActive}
          class:text-text-secondary={!isActive}
          class:hover:bg-surface-2={!isActive}
          class:hover:text-text-primary={!isActive}
        >
          {#if isActive}
            <span class="absolute left-0 top-1.5 bottom-1.5 w-0.5 bg-amber rounded-r-sm"></span>
          {/if}
          <Icon size={16} strokeWidth={1.5} />
          {section.label}
        </button>
      {/each}
    </nav>

    <!-- Right: Content area -->
    <div class="flex-1 min-w-0 space-y-8">
      {#if activeSection === 'appearance'}
        <!-- Theme flavor -->
        <div class="panel-enter" style:animation-delay="80ms">
          <h2 class="text-[10px] uppercase tracking-wider text-text-muted mb-4">Theme</h2>
          <div class="grid grid-cols-2 gap-3 lg:grid-cols-4">
            {#each FLAVOR_NAMES as flavor, i}
              {@const isActive = settings.flavor === flavor}
              {@const colors = flavorPreviewColors(flavor)}
              <button
                onclick={() => settings.setFlavor(flavor)}
                class="border bg-surface-1 p-3 transition-all text-left panel-enter"
                class:border-amber={isActive}
                class:amber-glow-subtle={isActive}
                class:border-border={!isActive}
                class:hover:border-border-strong={!isActive}
                style:animation-delay="{120 + i * 60}ms"
              >
                <!-- Color palette strip -->
                <div class="flex h-4 w-full overflow-hidden mb-3">
                  {#each colors as color}
                    <div class="flex-1" style:background-color={color}></div>
                  {/each}
                </div>
                <!-- Flavor label -->
                <div class="flex items-center justify-between">
                  <span class="text-xs font-medium" class:text-amber={isActive} class:text-text-secondary={!isActive}>
                    {FLAVOR_LABELS[flavor]}
                  </span>
                  {#if isActive}
                    <span class="text-[9px] text-amber font-mono uppercase tracking-wider">Active</span>
                  {/if}
                </div>
              </button>
            {/each}
          </div>
        </div>

        <!-- Accent color -->
        <div class="panel-enter" style:animation-delay="160ms">
          <h2 class="text-[10px] uppercase tracking-wider text-text-muted mb-4">Accent Color</h2>
          <div class="grid grid-cols-7 gap-x-4 gap-y-5">
            {#each ACCENT_NAMES as accent}
              {@const isActive = settings.accent === accent}
              <button
                onclick={() => settings.setAccent(accent)}
                class="group flex flex-col items-center gap-2"
                title={ACCENT_LABELS[accent]}
              >
                <span
                  class="h-7 w-7 rounded-full transition-all duration-150"
                  class:scale-125={isActive}
                  class:ring-2={isActive}
                  class:ring-amber={isActive}
                  class:ring-offset-2={isActive}
                  class:ring-offset-surface-0={isActive}
                  class:group-hover:scale-110={!isActive}
                  style:background-color={accentHex(accent)}
                ></span>
                <span
                  class="text-[10px] leading-none transition-colors"
                  class:text-amber={isActive}
                  class:text-text-muted={!isActive}
                  class:group-hover:text-text-secondary={!isActive}
                >
                  {ACCENT_LABELS[accent]}
                </span>
              </button>
            {/each}
          </div>
        </div>

        <!-- Preview strip showing current theme in action -->
        <div class="panel-enter border border-border bg-surface-1 p-4" style:animation-delay="200ms">
          <h2 class="text-[10px] uppercase tracking-wider text-text-muted mb-3">Preview</h2>
          <div class="flex items-center gap-4">
            <div class="flex gap-1">
              <span class="h-8 w-8 bg-surface-0 border border-border"></span>
              <span class="h-8 w-8 bg-surface-1 border border-border"></span>
              <span class="h-8 w-8 bg-surface-2 border border-border"></span>
              <span class="h-8 w-8 bg-surface-3 border border-border"></span>
            </div>
            <div class="h-8 w-px bg-border"></div>
            <div class="flex items-center gap-3">
              <span class="text-sm text-text-primary">Primary</span>
              <span class="text-sm text-text-secondary">Secondary</span>
              <span class="text-sm text-text-muted">Muted</span>
            </div>
            <div class="h-8 w-px bg-border"></div>
            <div class="flex items-center gap-3">
              <span class="text-sm text-amber font-medium">Accent</span>
              <span class="text-sm text-gain font-mono">+2.45%</span>
              <span class="text-sm text-loss font-mono">-1.32%</span>
            </div>
          </div>
        </div>
      {/if}
    </div>
  </div>
</div>
