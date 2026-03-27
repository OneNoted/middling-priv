import type { SymbolInfo } from '../types/market';

export const EQUITIES: SymbolInfo[] = [
  { symbol: 'AAPL', name: 'Apple Inc.', assetClass: 'equity', exchange: 'NASDAQ', sector: 'Technology', industry: 'Consumer Electronics' },
  { symbol: 'MSFT', name: 'Microsoft Corp.', assetClass: 'equity', exchange: 'NASDAQ', sector: 'Technology', industry: 'Software' },
  { symbol: 'GOOGL', name: 'Alphabet Inc.', assetClass: 'equity', exchange: 'NASDAQ', sector: 'Technology', industry: 'Internet Services' },
  { symbol: 'AMZN', name: 'Amazon.com Inc.', assetClass: 'equity', exchange: 'NASDAQ', sector: 'Consumer Discretionary', industry: 'E-Commerce' },
  { symbol: 'NVDA', name: 'NVIDIA Corp.', assetClass: 'equity', exchange: 'NASDAQ', sector: 'Technology', industry: 'Semiconductors' },
  { symbol: 'META', name: 'Meta Platforms Inc.', assetClass: 'equity', exchange: 'NASDAQ', sector: 'Technology', industry: 'Social Media' },
  { symbol: 'TSLA', name: 'Tesla Inc.', assetClass: 'equity', exchange: 'NASDAQ', sector: 'Consumer Discretionary', industry: 'Auto Manufacturers' },
  { symbol: 'BRK.B', name: 'Berkshire Hathaway', assetClass: 'equity', exchange: 'NYSE', sector: 'Financials', industry: 'Insurance' },
  { symbol: 'JPM', name: 'JPMorgan Chase & Co.', assetClass: 'equity', exchange: 'NYSE', sector: 'Financials', industry: 'Banking' },
  { symbol: 'V', name: 'Visa Inc.', assetClass: 'equity', exchange: 'NYSE', sector: 'Financials', industry: 'Payments' },
  { symbol: 'JNJ', name: 'Johnson & Johnson', assetClass: 'equity', exchange: 'NYSE', sector: 'Healthcare', industry: 'Pharmaceuticals' },
  { symbol: 'UNH', name: 'UnitedHealth Group', assetClass: 'equity', exchange: 'NYSE', sector: 'Healthcare', industry: 'Health Insurance' },
  { symbol: 'XOM', name: 'Exxon Mobil Corp.', assetClass: 'equity', exchange: 'NYSE', sector: 'Energy', industry: 'Oil & Gas' },
  { symbol: 'PG', name: 'Procter & Gamble', assetClass: 'equity', exchange: 'NYSE', sector: 'Consumer Staples', industry: 'Household Products' },
  { symbol: 'MA', name: 'Mastercard Inc.', assetClass: 'equity', exchange: 'NYSE', sector: 'Financials', industry: 'Payments' },
  { symbol: 'HD', name: 'Home Depot Inc.', assetClass: 'equity', exchange: 'NYSE', sector: 'Consumer Discretionary', industry: 'Home Improvement' },
  { symbol: 'DIS', name: 'Walt Disney Co.', assetClass: 'equity', exchange: 'NYSE', sector: 'Communication Services', industry: 'Entertainment' },
  { symbol: 'NFLX', name: 'Netflix Inc.', assetClass: 'equity', exchange: 'NASDAQ', sector: 'Communication Services', industry: 'Streaming' },
  { symbol: 'AMD', name: 'Advanced Micro Devices', assetClass: 'equity', exchange: 'NASDAQ', sector: 'Technology', industry: 'Semiconductors' },
  { symbol: 'CRM', name: 'Salesforce Inc.', assetClass: 'equity', exchange: 'NYSE', sector: 'Technology', industry: 'Software' },
];

export const CRYPTO: SymbolInfo[] = [
  { symbol: 'BTC-USD', name: 'Bitcoin', assetClass: 'crypto', exchange: 'Crypto' },
  { symbol: 'ETH-USD', name: 'Ethereum', assetClass: 'crypto', exchange: 'Crypto' },
  { symbol: 'BNB-USD', name: 'BNB', assetClass: 'crypto', exchange: 'Crypto' },
  { symbol: 'SOL-USD', name: 'Solana', assetClass: 'crypto', exchange: 'Crypto' },
  { symbol: 'XRP-USD', name: 'XRP', assetClass: 'crypto', exchange: 'Crypto' },
  { symbol: 'ADA-USD', name: 'Cardano', assetClass: 'crypto', exchange: 'Crypto' },
  { symbol: 'DOGE-USD', name: 'Dogecoin', assetClass: 'crypto', exchange: 'Crypto' },
  { symbol: 'AVAX-USD', name: 'Avalanche', assetClass: 'crypto', exchange: 'Crypto' },
  { symbol: 'DOT-USD', name: 'Polkadot', assetClass: 'crypto', exchange: 'Crypto' },
  { symbol: 'LINK-USD', name: 'Chainlink', assetClass: 'crypto', exchange: 'Crypto' },
];

export const FOREX: SymbolInfo[] = [
  { symbol: 'EUR-USD', name: 'Euro / US Dollar', assetClass: 'forex', exchange: 'Forex' },
  { symbol: 'GBP-USD', name: 'British Pound / US Dollar', assetClass: 'forex', exchange: 'Forex' },
  { symbol: 'USD-JPY', name: 'US Dollar / Japanese Yen', assetClass: 'forex', exchange: 'Forex' },
  { symbol: 'USD-CHF', name: 'US Dollar / Swiss Franc', assetClass: 'forex', exchange: 'Forex' },
  { symbol: 'AUD-USD', name: 'Australian Dollar / US Dollar', assetClass: 'forex', exchange: 'Forex' },
  { symbol: 'USD-CAD', name: 'US Dollar / Canadian Dollar', assetClass: 'forex', exchange: 'Forex' },
  { symbol: 'NZD-USD', name: 'New Zealand Dollar / US Dollar', assetClass: 'forex', exchange: 'Forex' },
];

export const COMMODITIES: SymbolInfo[] = [
  { symbol: 'GC=F', name: 'Gold Futures', assetClass: 'commodity', exchange: 'COMEX' },
  { symbol: 'SI=F', name: 'Silver Futures', assetClass: 'commodity', exchange: 'COMEX' },
  { symbol: 'CL=F', name: 'Crude Oil WTI', assetClass: 'commodity', exchange: 'NYMEX' },
  { symbol: 'NG=F', name: 'Natural Gas', assetClass: 'commodity', exchange: 'NYMEX' },
  { symbol: 'HG=F', name: 'Copper Futures', assetClass: 'commodity', exchange: 'COMEX' },
];

export const INDICES: SymbolInfo[] = [
  { symbol: '^SPX', name: 'S&P 500', assetClass: 'index', exchange: 'INDEX' },
  { symbol: '^NDX', name: 'NASDAQ 100', assetClass: 'index', exchange: 'INDEX' },
  { symbol: '^DJI', name: 'Dow Jones Industrial', assetClass: 'index', exchange: 'INDEX' },
  { symbol: '^RUT', name: 'Russell 2000', assetClass: 'index', exchange: 'INDEX' },
  { symbol: '^VIX', name: 'CBOE Volatility Index', assetClass: 'index', exchange: 'INDEX' },
];

export const ALL_SYMBOLS: SymbolInfo[] = [
  ...EQUITIES,
  ...CRYPTO,
  ...FOREX,
  ...COMMODITIES,
  ...INDICES,
];
