import type { NewsItem, NewsCategory, NewsSentiment } from '@middling/shared';
import { EQUITIES, CRYPTO, FOREX } from '@middling/shared';

interface NewsTemplate {
  headline: string;
  summary: string;
  category: NewsCategory;
  sentiment: NewsSentiment;
  source: string;
}

const SOURCES = ['Reuters', 'Bloomberg', 'CNBC', 'MarketWatch', 'Financial Times', 'WSJ', 'Barron\'s', 'Seeking Alpha'];

const TEMPLATES: NewsTemplate[] = [
  // Earnings
  { headline: '{company} reports Q{quarter} earnings, beats estimates by {pct}%', summary: '{company} delivered stronger-than-expected results with revenue growing {pct}% year-over-year.', category: 'earnings', sentiment: 'positive', source: 'Reuters' },
  { headline: '{company} misses revenue expectations in latest quarter', summary: 'Shares of {company} fell in after-hours trading after the company reported revenue below analyst estimates.', category: 'earnings', sentiment: 'negative', source: 'Bloomberg' },
  { headline: '{company} raises full-year guidance following strong quarter', summary: '{company} updated its fiscal year outlook, projecting revenue growth of {pct}% above prior estimates.', category: 'earnings', sentiment: 'positive', source: 'CNBC' },
  { headline: '{company} announces {pct}% dividend increase', summary: 'The company\'s board approved a significant dividend raise, reflecting confidence in cash flow generation.', category: 'earnings', sentiment: 'positive', source: 'MarketWatch' },
  { headline: '{company} warns of slowing growth in key segment', summary: 'Management flagged headwinds in their core business during the earnings call.', category: 'earnings', sentiment: 'negative', source: 'WSJ' },

  // Macro
  { headline: 'Fed signals {direction} on interest rates amid {condition} data', summary: 'Federal Reserve officials indicated a {direction} stance following the latest economic indicators.', category: 'macro', sentiment: 'neutral', source: 'Reuters' },
  { headline: 'US jobs report shows {value}K positions added in {month}', summary: 'The labor market {condition}, with payroll gains {direction} expectations.', category: 'macro', sentiment: 'neutral', source: 'Bloomberg' },
  { headline: 'Inflation data comes in {direction} than expected', summary: 'Consumer prices rose {pct}% year-over-year, {direction} the consensus forecast of analysts.', category: 'macro', sentiment: 'neutral', source: 'Financial Times' },
  { headline: 'Treasury yields hit {value}-month {direction} on economic outlook', summary: 'Bond markets reacted to shifting expectations for monetary policy.', category: 'macro', sentiment: 'neutral', source: 'CNBC' },
  { headline: 'GDP growth accelerates to {pct}% in latest quarter', summary: 'The economy expanded faster than expected, driven by consumer spending and business investment.', category: 'macro', sentiment: 'positive', source: 'Reuters' },

  // Crypto
  { headline: '{crypto} surges {pct}% as {catalyst} drives momentum', summary: 'The cryptocurrency market saw significant buying pressure across major tokens.', category: 'crypto', sentiment: 'positive', source: 'CNBC' },
  { headline: '{crypto} drops below key support level', summary: 'Technical traders noted the breakdown below the {value}-day moving average.', category: 'crypto', sentiment: 'negative', source: 'Bloomberg' },
  { headline: 'Institutional adoption of {crypto} accelerates', summary: 'Major financial firms announced expanded cryptocurrency custody and trading services.', category: 'crypto', sentiment: 'positive', source: 'Financial Times' },
  { headline: 'Regulatory clarity emerges for digital assets in major markets', summary: 'New frameworks provide clearer guidelines for cryptocurrency exchanges and custodians.', category: 'crypto', sentiment: 'positive', source: 'Reuters' },

  // Forex
  { headline: 'Dollar {direction} as markets digest central bank commentary', summary: 'The US dollar index moved {direction} against a basket of major currencies.', category: 'forex', sentiment: 'neutral', source: 'Reuters' },
  { headline: '{pair} breaks through key resistance at {value}', summary: 'Currency traders noted increased volatility in the pair following central bank announcements.', category: 'forex', sentiment: 'neutral', source: 'Bloomberg' },

  // General
  { headline: '{company} announces strategic acquisition worth ${value}B', summary: 'The deal is expected to close in Q{quarter} pending regulatory approval.', category: 'general', sentiment: 'positive', source: 'Reuters' },
  { headline: 'Sector rotation accelerates as investors shift to {sector}', summary: 'Fund flows data shows significant movement into {sector} stocks this week.', category: 'general', sentiment: 'neutral', source: 'MarketWatch' },
  { headline: 'Market volatility spikes on geopolitical concerns', summary: 'The VIX index rose sharply as investors sought haven assets.', category: 'general', sentiment: 'negative', source: 'CNBC' },
  { headline: '{company} CEO to step down, successor named', summary: 'The leadership transition is expected to occur over the next {quarter} months.', category: 'general', sentiment: 'neutral', source: 'WSJ' },

  // Analysis
  { headline: 'Analysts upgrade {company} citing improving fundamentals', summary: 'Multiple Wall Street firms raised price targets following recent operational improvements.', category: 'analysis', sentiment: 'positive', source: 'Seeking Alpha' },
  { headline: 'Technical outlook: S&P 500 approaches key {value} level', summary: 'Chart patterns suggest a potential breakout above resistance could trigger further upside.', category: 'analysis', sentiment: 'neutral', source: 'Barron\'s' },
  { headline: '{company} downgraded on valuation concerns', summary: 'Analysts noted the stock is trading at a premium to historical multiples.', category: 'analysis', sentiment: 'negative', source: 'MarketWatch' },
];

const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
const DIRECTIONS = ['higher', 'lower', 'steady'];
const CONDITIONS = ['strong', 'mixed', 'weakening', 'improving'];
const CATALYSTS = ['ETF inflows', 'institutional buying', 'regulatory clarity', 'network upgrades', 'whale accumulation'];
const SECTORS = ['Technology', 'Healthcare', 'Energy', 'Financials', 'Consumer Discretionary'];

function pick<T>(arr: T[]): T {
  return arr[Math.floor(Math.random() * arr.length)];
}

function fillTemplate(template: NewsTemplate, symbol?: string): NewsItem {
  const company = symbol
    ? EQUITIES.find((e) => e.symbol === symbol)?.name ?? symbol
    : pick(EQUITIES).name;
  const relatedSymbols = symbol ? [symbol] : [pick(EQUITIES).symbol];

  const replacements: Record<string, string> = {
    '{company}': company,
    '{pct}': (Math.random() * 15 + 1).toFixed(1),
    '{quarter}': String(Math.ceil(Math.random() * 4)),
    '{value}': String(Math.floor(Math.random() * 50 + 5)),
    '{direction}': pick(DIRECTIONS),
    '{condition}': pick(CONDITIONS),
    '{month}': pick(MONTHS),
    '{crypto}': pick(CRYPTO).name,
    '{catalyst}': pick(CATALYSTS),
    '{sector}': pick(SECTORS),
    '{pair}': pick(FOREX).name,
  };

  let headline = template.headline;
  let summary = template.summary;
  for (const [key, val] of Object.entries(replacements)) {
    headline = headline.replaceAll(key, val);
    summary = summary.replaceAll(key, val);
  }

  return {
    id: crypto.randomUUID(),
    headline,
    summary,
    source: pick(SOURCES),
    url: '#',
    symbols: relatedSymbols,
    category: template.category,
    sentiment: template.sentiment,
    publishedAt: Date.now() - Math.floor(Math.random() * 86400000 * 3), // Last 3 days
  };
}

// Cache news so repeated calls in the same session return consistent results
let cachedNews: NewsItem[] | null = null;

function getNewsPool(): NewsItem[] {
  if (!cachedNews) {
    cachedNews = [];
    for (let i = 0; i < 200; i++) {
      cachedNews.push(fillTemplate(pick(TEMPLATES)));
    }
    cachedNews.sort((a, b) => b.publishedAt - a.publishedAt);
  }
  return cachedNews;
}

export function generateNews(
  page: number = 1,
  pageSize: number = 20,
  category?: string,
): NewsItem[] {
  let pool = getNewsPool();
  if (category) {
    pool = pool.filter((n) => n.category === category);
  }
  const start = (page - 1) * pageSize;
  return pool.slice(start, start + pageSize);
}

export function generateNewsForSymbol(symbol: string): NewsItem[] {
  // Generate 5-10 news items specifically for this symbol
  const count = 5 + Math.floor(Math.random() * 6);
  const items: NewsItem[] = [];
  for (let i = 0; i < count; i++) {
    items.push(fillTemplate(pick(TEMPLATES), symbol));
  }
  return items.sort((a, b) => b.publishedAt - a.publishedAt);
}
