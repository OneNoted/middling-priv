import {
  FLAVORS, FLAVOR_NAMES, ACCENT_NAMES,
  type Flavor, type AccentName,
} from '$lib/themes/catppuccin';

const STORAGE_KEY = 'middling-theme';

class SettingsManager {
  flavor = $state<Flavor>('mocha');
  accent = $state<AccentName>('mauve');
  themeVersion = $state(0);
  #initialized = false;

  init() {
    if (this.#initialized || typeof window === 'undefined') return;
    this.#initialized = true;
    try {
      const raw = localStorage.getItem(STORAGE_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (FLAVOR_NAMES.includes(parsed.flavor)) this.flavor = parsed.flavor;
        if (ACCENT_NAMES.includes(parsed.accent)) this.accent = parsed.accent;
      }
    } catch { /* ignore corrupt data */ }
    this.#apply();
  }

  setFlavor(f: Flavor) {
    this.flavor = f;
    this.#apply();
  }

  setAccent(a: AccentName) {
    this.accent = a;
    this.#apply();
  }

  #apply() {
    if (typeof document === 'undefined') return;
    const el = document.documentElement;

    // Apply flavor via data attribute (drives CSS selector overrides)
    el.dataset.theme = this.flavor;

    // Apply accent color + all derived variants via inline styles
    const accentHex = FLAVORS[this.flavor].accents[this.accent];
    const [r, g, b] = hexToRgb(accentHex);

    el.style.setProperty('--color-amber', accentHex);
    el.style.setProperty('--color-amber-dim', `rgba(${r},${g},${b},0.15)`);
    el.style.setProperty('--color-amber-glow', `rgba(${r},${g},${b},0.3)`);
    el.style.setProperty('--color-amber-glow-subtle', `rgba(${r},${g},${b},0.15)`);
    el.style.setProperty('--color-amber-glow-bg', `rgba(${r},${g},${b},0.08)`);
    el.style.setProperty('--color-amber-glow-bg-subtle', `rgba(${r},${g},${b},0.04)`);
    el.style.setProperty('--color-amber-crosshair', `rgba(${r},${g},${b},0.4)`);
    el.style.setProperty('--color-amber-axis', `rgba(${r},${g},${b},0.3)`);
    el.style.setProperty('--color-accent', accentHex);
    el.style.setProperty('--color-accent-hover', lighten(accentHex, 0.15));
    el.style.setProperty('--color-scrollbar-hover', `rgba(${r},${g},${b},0.4)`);

    this.themeVersion++;
    this.#persist();
  }

  #persist() {
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify({
        flavor: this.flavor,
        accent: this.accent,
      }));
    } catch { /* storage full or unavailable */ }
  }
}

function hexToRgb(hex: string): [number, number, number] {
  const h = hex.replace('#', '');
  return [
    parseInt(h.slice(0, 2), 16),
    parseInt(h.slice(2, 4), 16),
    parseInt(h.slice(4, 6), 16),
  ];
}

function lighten(hex: string, amount: number): string {
  const [r, g, b] = hexToRgb(hex);
  const lr = Math.min(255, Math.round(r + (255 - r) * amount));
  const lg = Math.min(255, Math.round(g + (255 - g) * amount));
  const lb = Math.min(255, Math.round(b + (255 - b) * amount));
  return `#${lr.toString(16).padStart(2, '0')}${lg.toString(16).padStart(2, '0')}${lb.toString(16).padStart(2, '0')}`;
}

export const settings = new SettingsManager();
