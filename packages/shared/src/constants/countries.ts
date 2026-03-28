import type { CountryCode, CountryProfile, CountryTier, IndicatorCategory } from '../types/economic';

export const COUNTRY_PROFILES: CountryProfile[] = [
  { code: 'US', name: 'United States', flag: '\u{1F1FA}\u{1F1F8}', tier: 'primary', currency: 'USD' },
  { code: 'GB', name: 'United Kingdom', flag: '\u{1F1EC}\u{1F1E7}', tier: 'secondary', currency: 'GBP' },
  { code: 'JP', name: 'Japan', flag: '\u{1F1EF}\u{1F1F5}', tier: 'secondary', currency: 'JPY' },
  { code: 'DE', name: 'Germany', flag: '\u{1F1E9}\u{1F1EA}', tier: 'secondary', currency: 'EUR' },
  { code: 'CA', name: 'Canada', flag: '\u{1F1E8}\u{1F1E6}', tier: 'secondary', currency: 'CAD' },
  { code: 'FR', name: 'France', flag: '\u{1F1EB}\u{1F1F7}', tier: 'secondary', currency: 'EUR' },
  { code: 'IT', name: 'Italy', flag: '\u{1F1EE}\u{1F1F9}', tier: 'secondary', currency: 'EUR' },
  { code: 'CN', name: 'China', flag: '\u{1F1E8}\u{1F1F3}', tier: 'tertiary', currency: 'CNY' },
  { code: 'IN', name: 'India', flag: '\u{1F1EE}\u{1F1F3}', tier: 'tertiary', currency: 'INR' },
  { code: 'BR', name: 'Brazil', flag: '\u{1F1E7}\u{1F1F7}', tier: 'tertiary', currency: 'BRL' },
  { code: 'AU', name: 'Australia', flag: '\u{1F1E6}\u{1F1FA}', tier: 'tertiary', currency: 'AUD' },
];

export interface IndicatorTemplate {
  id: string;
  name: string;
  country: CountryCode;
  category: IndicatorCategory;
  baseValue: number;
  variance: number;
  unit: string;
  frequency: string;
}

// US primary indicators (~18)
const US_INDICATORS: IndicatorTemplate[] = [
  { id: 'us-fed-funds-rate', name: 'Fed Funds Rate', country: 'US', category: 'rates', baseValue: 5.25, variance: 0.25, unit: '%', frequency: 'quarterly' },
  { id: 'us-10y-yield', name: 'US 10Y Yield', country: 'US', category: 'rates', baseValue: 4.35, variance: 0.4, unit: '%', frequency: 'daily' },
  { id: 'us-nfp', name: 'Non-Farm Payrolls', country: 'US', category: 'jobs', baseValue: 200, variance: 80, unit: 'K', frequency: 'monthly' },
  { id: 'us-unemployment', name: 'Unemployment Rate', country: 'US', category: 'jobs', baseValue: 3.8, variance: 0.3, unit: '%', frequency: 'monthly' },
  { id: 'us-initial-claims', name: 'Initial Jobless Claims', country: 'US', category: 'jobs', baseValue: 220, variance: 20, unit: 'K', frequency: 'weekly' },
  { id: 'us-cpi-yoy', name: 'CPI YoY', country: 'US', category: 'inflation', baseValue: 3.2, variance: 0.5, unit: '%', frequency: 'monthly' },
  { id: 'us-core-cpi-mom', name: 'Core CPI MoM', country: 'US', category: 'inflation', baseValue: 0.3, variance: 0.1, unit: '%', frequency: 'monthly' },
  { id: 'us-pce-yoy', name: 'PCE YoY', country: 'US', category: 'inflation', baseValue: 2.8, variance: 0.4, unit: '%', frequency: 'monthly' },
  { id: 'us-gdp-qoq', name: 'GDP QoQ', country: 'US', category: 'growth', baseValue: 2.5, variance: 1.0, unit: '%', frequency: 'quarterly' },
  { id: 'us-industrial-prod', name: 'Industrial Production', country: 'US', category: 'growth', baseValue: 0.2, variance: 0.5, unit: '%', frequency: 'monthly' },
  { id: 'us-housing-starts', name: 'Housing Starts', country: 'US', category: 'housing', baseValue: 1.4, variance: 0.15, unit: 'M', frequency: 'monthly' },
  { id: 'us-building-permits', name: 'Building Permits', country: 'US', category: 'housing', baseValue: 1.45, variance: 0.12, unit: 'M', frequency: 'monthly' },
  { id: 'us-existing-home-sales', name: 'Existing Home Sales', country: 'US', category: 'housing', baseValue: 4.1, variance: 0.3, unit: 'M', frequency: 'monthly' },
  { id: 'us-ism-mfg-pmi', name: 'ISM Manufacturing PMI', country: 'US', category: 'manufacturing', baseValue: 49.5, variance: 3.0, unit: 'idx', frequency: 'monthly' },
  { id: 'us-ism-svc-pmi', name: 'ISM Services PMI', country: 'US', category: 'manufacturing', baseValue: 53.0, variance: 2.5, unit: 'idx', frequency: 'monthly' },
  { id: 'us-consumer-confidence', name: 'Consumer Confidence', country: 'US', category: 'consumer', baseValue: 102, variance: 8, unit: 'idx', frequency: 'monthly' },
  { id: 'us-retail-sales-mom', name: 'Retail Sales MoM', country: 'US', category: 'consumer', baseValue: 0.4, variance: 0.5, unit: '%', frequency: 'monthly' },
  { id: 'us-trade-balance', name: 'Trade Balance', country: 'US', category: 'trade', baseValue: -65.0, variance: 8.0, unit: 'B', frequency: 'monthly' },
];

// G7 secondary indicators template (applied per country)
function g7Indicators(code: CountryCode, rateBase: number, rateName: string): IndicatorTemplate[] {
  const lc = code.toLowerCase();
  return [
    { id: `${lc}-central-rate`, name: rateName, country: code, category: 'rates', baseValue: rateBase, variance: 0.25, unit: '%', frequency: 'quarterly' },
    { id: `${lc}-gdp-qoq`, name: 'GDP QoQ', country: code, category: 'growth', baseValue: 0.3, variance: 0.6, unit: '%', frequency: 'quarterly' },
    { id: `${lc}-cpi-yoy`, name: 'CPI YoY', country: code, category: 'inflation', baseValue: 2.5, variance: 0.6, unit: '%', frequency: 'monthly' },
    { id: `${lc}-unemployment`, name: 'Unemployment Rate', country: code, category: 'jobs', baseValue: 4.5, variance: 0.8, unit: '%', frequency: 'monthly' },
    { id: `${lc}-mfg-pmi`, name: 'Manufacturing PMI', country: code, category: 'manufacturing', baseValue: 48.5, variance: 3.0, unit: 'idx', frequency: 'monthly' },
    { id: `${lc}-trade-balance`, name: 'Trade Balance', country: code, category: 'trade', baseValue: -5.0, variance: 4.0, unit: 'B', frequency: 'monthly' },
    { id: `${lc}-industrial-prod`, name: 'Industrial Production', country: code, category: 'growth', baseValue: 0.1, variance: 0.5, unit: '%', frequency: 'monthly' },
    { id: `${lc}-retail-sales`, name: 'Retail Sales MoM', country: code, category: 'consumer', baseValue: 0.3, variance: 0.4, unit: '%', frequency: 'monthly' },
  ];
}

// Tertiary indicators (fewer, core only)
function tertiaryIndicators(code: CountryCode, rateBase: number, rateName: string): IndicatorTemplate[] {
  const lc = code.toLowerCase();
  return [
    { id: `${lc}-central-rate`, name: rateName, country: code, category: 'rates', baseValue: rateBase, variance: 0.5, unit: '%', frequency: 'quarterly' },
    { id: `${lc}-gdp-qoq`, name: 'GDP QoQ', country: code, category: 'growth', baseValue: 1.2, variance: 1.0, unit: '%', frequency: 'quarterly' },
    { id: `${lc}-cpi-yoy`, name: 'CPI YoY', country: code, category: 'inflation', baseValue: 4.0, variance: 1.5, unit: '%', frequency: 'monthly' },
    { id: `${lc}-unemployment`, name: 'Unemployment Rate', country: code, category: 'jobs', baseValue: 5.5, variance: 1.2, unit: '%', frequency: 'monthly' },
    { id: `${lc}-mfg-pmi`, name: 'Manufacturing PMI', country: code, category: 'manufacturing', baseValue: 50.0, variance: 3.0, unit: 'idx', frequency: 'monthly' },
    { id: `${lc}-trade-balance`, name: 'Trade Balance', country: code, category: 'trade', baseValue: 0, variance: 8.0, unit: 'B', frequency: 'monthly' },
  ];
}

// Country-specific overrides for realistic base values
const GB_INDICATORS = g7Indicators('GB', 5.0, 'BOE Rate');
GB_INDICATORS.find(i => i.id === 'gb-cpi-yoy')!.baseValue = 3.5;
GB_INDICATORS.find(i => i.id === 'gb-unemployment')!.baseValue = 4.2;
GB_INDICATORS.find(i => i.id === 'gb-trade-balance')!.baseValue = -18.0;

const JP_INDICATORS = g7Indicators('JP', 0.1, 'BOJ Rate');
JP_INDICATORS.find(i => i.id === 'jp-central-rate')!.variance = 0.05;
JP_INDICATORS.find(i => i.id === 'jp-cpi-yoy')!.baseValue = 2.8;
JP_INDICATORS.find(i => i.id === 'jp-unemployment')!.baseValue = 2.6;
JP_INDICATORS.find(i => i.id === 'jp-unemployment')!.variance = 0.3;
JP_INDICATORS.find(i => i.id === 'jp-trade-balance')!.baseValue = -3.5;

const DE_INDICATORS = g7Indicators('DE', 3.75, 'ECB Rate');
DE_INDICATORS.find(i => i.id === 'de-gdp-qoq')!.baseValue = 0.1;
DE_INDICATORS.find(i => i.id === 'de-unemployment')!.baseValue = 5.8;
DE_INDICATORS.find(i => i.id === 'de-trade-balance')!.baseValue = 16.0;
DE_INDICATORS.find(i => i.id === 'de-trade-balance')!.variance = 5.0;

const CA_INDICATORS = g7Indicators('CA', 4.5, 'BOC Rate');
CA_INDICATORS.find(i => i.id === 'ca-unemployment')!.baseValue = 5.5;
CA_INDICATORS.find(i => i.id === 'ca-trade-balance')!.baseValue = -2.5;

const FR_INDICATORS = g7Indicators('FR', 3.75, 'ECB Rate');
FR_INDICATORS.find(i => i.id === 'fr-unemployment')!.baseValue = 7.3;
FR_INDICATORS.find(i => i.id === 'fr-trade-balance')!.baseValue = -8.0;

const IT_INDICATORS = g7Indicators('IT', 3.75, 'ECB Rate');
IT_INDICATORS.find(i => i.id === 'it-unemployment')!.baseValue = 7.8;
IT_INDICATORS.find(i => i.id === 'it-cpi-yoy')!.baseValue = 1.8;
IT_INDICATORS.find(i => i.id === 'it-trade-balance')!.baseValue = 4.5;

const CN_INDICATORS = tertiaryIndicators('CN', 3.45, 'PBOC LPR');
CN_INDICATORS.find(i => i.id === 'cn-gdp-qoq')!.baseValue = 5.2;
CN_INDICATORS.find(i => i.id === 'cn-cpi-yoy')!.baseValue = 0.5;
CN_INDICATORS.find(i => i.id === 'cn-cpi-yoy')!.variance = 0.5;
CN_INDICATORS.find(i => i.id === 'cn-unemployment')!.baseValue = 5.2;
CN_INDICATORS.find(i => i.id === 'cn-trade-balance')!.baseValue = 75.0;
CN_INDICATORS.find(i => i.id === 'cn-trade-balance')!.variance = 15.0;

const IN_INDICATORS = tertiaryIndicators('IN', 6.5, 'RBI Repo Rate');
IN_INDICATORS.find(i => i.id === 'in-gdp-qoq')!.baseValue = 7.8;
IN_INDICATORS.find(i => i.id === 'in-cpi-yoy')!.baseValue = 5.1;
IN_INDICATORS.find(i => i.id === 'in-trade-balance')!.baseValue = -22.0;

const BR_INDICATORS = tertiaryIndicators('BR', 10.5, 'SELIC Rate');
BR_INDICATORS.find(i => i.id === 'br-gdp-qoq')!.baseValue = 2.9;
BR_INDICATORS.find(i => i.id === 'br-cpi-yoy')!.baseValue = 4.6;
BR_INDICATORS.find(i => i.id === 'br-unemployment')!.baseValue = 7.9;
BR_INDICATORS.find(i => i.id === 'br-trade-balance')!.baseValue = 8.5;

const AU_INDICATORS = tertiaryIndicators('AU', 4.1, 'RBA Cash Rate');
AU_INDICATORS.find(i => i.id === 'au-unemployment')!.baseValue = 3.9;
AU_INDICATORS.find(i => i.id === 'au-cpi-yoy')!.baseValue = 3.4;
AU_INDICATORS.find(i => i.id === 'au-trade-balance')!.baseValue = 10.0;
AU_INDICATORS.find(i => i.id === 'au-trade-balance')!.variance = 4.0;

export const INDICATOR_TEMPLATES: Record<CountryCode, IndicatorTemplate[]> = {
  US: US_INDICATORS,
  GB: GB_INDICATORS,
  JP: JP_INDICATORS,
  DE: DE_INDICATORS,
  CA: CA_INDICATORS,
  FR: FR_INDICATORS,
  IT: IT_INDICATORS,
  CN: CN_INDICATORS,
  IN: IN_INDICATORS,
  BR: BR_INDICATORS,
  AU: AU_INDICATORS,
};

export const CATEGORY_LABELS: Record<IndicatorCategory, string> = {
  rates: 'Interest Rates',
  jobs: 'Employment',
  inflation: 'Inflation',
  growth: 'Growth & Output',
  housing: 'Housing',
  manufacturing: 'Manufacturing',
  consumer: 'Consumer',
  trade: 'Trade',
};

export const CATEGORY_ORDER: IndicatorCategory[] = [
  'rates', 'jobs', 'inflation', 'growth', 'housing', 'manufacturing', 'consumer', 'trade',
];
