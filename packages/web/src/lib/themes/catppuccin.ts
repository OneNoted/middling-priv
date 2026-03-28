export type Flavor = 'latte' | 'frappe' | 'macchiato' | 'mocha';
export type AccentName =
  | 'rosewater' | 'flamingo' | 'pink' | 'mauve'
  | 'red' | 'maroon' | 'peach' | 'yellow'
  | 'green' | 'teal' | 'sky' | 'sapphire'
  | 'blue' | 'lavender';

export const FLAVOR_NAMES: Flavor[] = ['latte', 'frappe', 'macchiato', 'mocha'];

export const ACCENT_NAMES: AccentName[] = [
  'rosewater', 'flamingo', 'pink', 'mauve',
  'red', 'maroon', 'peach', 'yellow',
  'green', 'teal', 'sky', 'sapphire',
  'blue', 'lavender',
];

export const FLAVOR_LABELS: Record<Flavor, string> = {
  latte: 'Latte',
  frappe: 'Frapp\u00e9',
  macchiato: 'Macchiato',
  mocha: 'Mocha',
};

export const ACCENT_LABELS: Record<AccentName, string> = {
  rosewater: 'Rosewater',
  flamingo: 'Flamingo',
  pink: 'Pink',
  mauve: 'Mauve',
  red: 'Red',
  maroon: 'Maroon',
  peach: 'Peach',
  yellow: 'Yellow',
  green: 'Green',
  teal: 'Teal',
  sky: 'Sky',
  sapphire: 'Sapphire',
  blue: 'Blue',
  lavender: 'Lavender',
};

export interface FlavorPalette {
  base: string;
  accents: Record<AccentName, string>;
}

export const FLAVORS: Record<Flavor, FlavorPalette> = {
  mocha: {
    base: '#1e1e2e',
    accents: {
      rosewater: '#f5e0dc',
      flamingo: '#f2cdcd',
      pink: '#f5c2e7',
      mauve: '#cba6f7',
      red: '#f38ba8',
      maroon: '#eba0ac',
      peach: '#fab387',
      yellow: '#f9e2af',
      green: '#a6e3a1',
      teal: '#94e2d5',
      sky: '#89dceb',
      sapphire: '#74c7ec',
      blue: '#89b4fa',
      lavender: '#b4befe',
    },
  },
  macchiato: {
    base: '#24273a',
    accents: {
      rosewater: '#f4dbd6',
      flamingo: '#f0c6c6',
      pink: '#f5bde6',
      mauve: '#c6a0f6',
      red: '#ed8796',
      maroon: '#ee99a0',
      peach: '#f5a97f',
      yellow: '#eed49f',
      green: '#a6da95',
      teal: '#8bd5ca',
      sky: '#91d7e3',
      sapphire: '#7dc4e4',
      blue: '#8aadf4',
      lavender: '#b7bdf8',
    },
  },
  frappe: {
    base: '#303446',
    accents: {
      rosewater: '#f2d5cf',
      flamingo: '#eebebe',
      pink: '#f4b8e4',
      mauve: '#ca9ee6',
      red: '#e78284',
      maroon: '#ea999c',
      peach: '#ef9f76',
      yellow: '#e5c890',
      green: '#a6d189',
      teal: '#81c8be',
      sky: '#99d1db',
      sapphire: '#85c1dc',
      blue: '#8caaee',
      lavender: '#babbf1',
    },
  },
  latte: {
    base: '#eff1f5',
    accents: {
      rosewater: '#dc8a78',
      flamingo: '#dd7878',
      pink: '#ea76cb',
      mauve: '#8839ef',
      red: '#d20f39',
      maroon: '#e64553',
      peach: '#fe640b',
      yellow: '#df8e1d',
      green: '#40a02b',
      teal: '#179299',
      sky: '#04a5e5',
      sapphire: '#209fb5',
      blue: '#1e66f5',
      lavender: '#7287fd',
    },
  },
};

export function isLightFlavor(flavor: Flavor): boolean {
  return flavor === 'latte';
}
