export type NewsCategory = 'earnings' | 'macro' | 'crypto' | 'forex' | 'general' | 'analysis';

export type NewsSentiment = 'positive' | 'negative' | 'neutral';

export interface NewsItem {
  id: string;
  headline: string;
  summary: string;
  source: string;
  url: string;
  symbols: string[];
  category: NewsCategory;
  sentiment: NewsSentiment;
  publishedAt: number;
}
