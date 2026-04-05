use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
    time::Duration,
};

use chrono::{Datelike, TimeZone, Utc};
use rand::Rng;
use reqwest::Client;
use serde::Deserialize;
use sqlx::PgPool;
use tokio::{
    sync::{RwLock, broadcast},
    time,
};
use tracing::{debug, warn};
use uuid::Uuid;

use crate::{
    catalog::{InstrumentRecord, catalog, find_instrument},
    config::Config,
    error::{AppError, AppResult},
    models::{
        AnalysisBias, AnalysisLevels, AnalysisSetup, AnalysisSignal, AssetClass, CountryIndicator,
        CountryProfile, CountryTier, EconomicEvent, EventImportance, HeatmapNode, HistoryPoint,
        IndicatorHistory, Interval, MacroIndicator, MarketBreadth, Mover, NewsCategory, NewsItem,
        NewsSentiment, OhlcBar, Quote, ReturnPeriod, SectorMover, SectorPerformance,
        SymbolAnalysis, SymbolPerformance, Tick,
    },
};

#[derive(Debug, Clone)]
struct QuoteState {
    instrument: InstrumentRecord,
    price: f64,
    previous_close: f64,
    open: f64,
    high: f64,
    low: f64,
    volume: i64,
    timestamp: i64,
}

impl QuoteState {
    fn into_quote(self) -> Quote {
        let change = self.price - self.previous_close;
        let change_pct = if self.previous_close.abs() > f64::EPSILON {
            (change / self.previous_close) * 100.0
        } else {
            0.0
        };
        Quote {
            symbol: self.instrument.symbol.to_string(),
            name: self.instrument.name.to_string(),
            asset_class: self.instrument.asset_class,
            price: round(self.price),
            previous_close: round(self.previous_close),
            open: round(self.open),
            high: round(self.high),
            low: round(self.low),
            change: round(change),
            change_pct: round(change_pct),
            volume: self.volume,
            market_cap: (self.instrument.asset_class == AssetClass::Equity).then_some(round(
                self.price * self.instrument.base_volume as f64 * 50.0,
            )),
            timestamp: self.timestamp,
        }
    }

    fn to_tick(&self) -> Tick {
        let change = self.price - self.previous_close;
        let change_pct = if self.previous_close.abs() > f64::EPSILON {
            (change / self.previous_close) * 100.0
        } else {
            0.0
        };
        Tick {
            r#type: "tick".to_string(),
            symbol: self.instrument.symbol.to_string(),
            price: round(self.price),
            change: round(change),
            change_pct: round(change_pct),
            volume: self.volume,
            timestamp: self.timestamp,
        }
    }
}

#[derive(Clone)]
pub struct MarketService {
    quotes: Arc<RwLock<HashMap<String, QuoteState>>>,
    bars: Arc<RwLock<HashMap<(String, Interval), Vec<OhlcBar>>>>,
    broadcaster: broadcast::Sender<Tick>,
    tracked_symbols: Arc<RwLock<HashMap<String, usize>>>,
    twelve_data: Option<TwelveDataClient>,
    db_pool: Option<PgPool>,
}

impl MarketService {
    pub fn new(config: &Config, db_pool: Option<PgPool>) -> Self {
        let (broadcaster, _) = broadcast::channel(2048);
        let quotes = catalog()
            .iter()
            .map(|instrument| {
                (
                    instrument.symbol.to_string(),
                    QuoteState {
                        instrument: *instrument,
                        price: instrument.base_price,
                        previous_close: instrument.base_price * 0.998,
                        open: instrument.base_price * 0.9995,
                        high: instrument.base_price * 1.0015,
                        low: instrument.base_price * 0.9975,
                        volume: instrument.base_volume,
                        timestamp: Utc::now().timestamp_millis(),
                    },
                )
            })
            .collect();

        Self {
            quotes: Arc::new(RwLock::new(quotes)),
            bars: Arc::new(RwLock::new(HashMap::new())),
            broadcaster,
            tracked_symbols: Arc::new(RwLock::new(HashMap::new())),
            twelve_data: config
                .twelve_data_api_key
                .as_ref()
                .map(|api_key| TwelveDataClient::new(api_key.clone())),
            db_pool,
        }
    }

    pub fn mode(&self) -> &'static str {
        if self.twelve_data.is_some() {
            "hybrid"
        } else {
            "seeded"
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Tick> {
        self.broadcaster.subscribe()
    }

    pub async fn track_symbols(&self, symbols: &[String]) {
        let mut guard = self.tracked_symbols.write().await;
        for symbol in symbols {
            *guard.entry(symbol.clone()).or_insert(0) += 1;
        }
    }

    pub async fn untrack_symbols(&self, symbols: &[String]) {
        let mut guard = self.tracked_symbols.write().await;
        for symbol in symbols {
            if let Some(count) = guard.get_mut(symbol) {
                if *count <= 1 {
                    guard.remove(symbol);
                } else {
                    *count -= 1;
                }
            }
        }
    }

    pub async fn current_tick(&self, symbol: &str) -> Option<Tick> {
        self.quotes
            .read()
            .await
            .get(symbol)
            .map(QuoteState::to_tick)
    }

    pub async fn get_quote(&self, symbol: &str) -> AppResult<Quote> {
        self.quotes
            .read()
            .await
            .get(symbol)
            .cloned()
            .map(QuoteState::into_quote)
            .ok_or_else(|| AppError::NotFound(format!("Symbol {symbol} not found")))
    }

    pub async fn get_quotes(&self, symbols: &[String]) -> Vec<Quote> {
        let guard = self.quotes.read().await;
        symbols
            .iter()
            .filter_map(|symbol| guard.get(symbol).cloned())
            .map(QuoteState::into_quote)
            .collect()
    }

    pub async fn get_ohlc(
        &self,
        symbol: &str,
        interval: Interval,
        limit: usize,
    ) -> AppResult<Vec<OhlcBar>> {
        if find_instrument(symbol).is_none() {
            return Err(AppError::NotFound(format!("Symbol {symbol} not found")));
        }

        if let Some(client) = &self.twelve_data {
            if let Some(instrument) = find_instrument(symbol) {
                if let Some(provider_symbol) = instrument.provider_symbol {
                    match client.fetch_ohlc(provider_symbol, interval, limit).await {
                        Ok(bars) if !bars.is_empty() => {
                            self.persist_bars(symbol, interval, &bars).await;
                            self.bars
                                .write()
                                .await
                                .insert((symbol.to_string(), interval), bars.clone());
                            return Ok(bars);
                        }
                        Ok(_) => {}
                        Err(error) => warn!("twelve data ohlc fallback for {symbol}: {error}"),
                    }
                }
            }
        }

        if let Some(cached) = self
            .bars
            .read()
            .await
            .get(&(symbol.to_string(), interval))
            .cloned()
        {
            return Ok(cached
                .into_iter()
                .rev()
                .take(limit)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect());
        }

        let generated = self.generate_ohlc(symbol, interval, limit).await?;
        self.bars
            .write()
            .await
            .insert((symbol.to_string(), interval), generated.clone());
        Ok(generated)
    }

    pub async fn search(
        &self,
        query: &str,
        asset_type: Option<&str>,
    ) -> Vec<crate::models::SymbolInfo> {
        let query = query.to_ascii_lowercase();
        catalog()
            .iter()
            .filter(|instrument| {
                let matches_query = instrument.symbol.to_ascii_lowercase().contains(&query)
                    || instrument.name.to_ascii_lowercase().contains(&query);
                let matches_type = asset_type
                    .map(|asset_type| instrument.asset_class.matches_query(asset_type))
                    .unwrap_or(true);
                matches_query && matches_type
            })
            .take(20)
            .map(|instrument| instrument.to_symbol_info())
            .collect()
    }

    pub async fn movers(&self, mover_type: &str, count: usize) -> Vec<Mover> {
        let mut quotes = self
            .quotes
            .read()
            .await
            .values()
            .cloned()
            .map(QuoteState::into_quote)
            .collect::<Vec<_>>();
        quotes.sort_by(|left, right| {
            let ordering = left
                .change_pct
                .partial_cmp(&right.change_pct)
                .unwrap_or(std::cmp::Ordering::Equal);
            if mover_type == "losers" {
                ordering
            } else {
                ordering.reverse()
            }
        });

        quotes
            .into_iter()
            .take(count)
            .map(|quote| Mover {
                symbol: quote.symbol,
                name: quote.name,
                price: quote.price,
                change_pct: quote.change_pct,
                volume: quote.volume,
            })
            .collect()
    }

    pub async fn performance(&self, symbols: &[String]) -> Vec<SymbolPerformance> {
        let selected = if symbols.is_empty() {
            vec![
                "^SPX", "^NDX", "^DJI", "^RUT", "BTC-USD", "ETH-USD", "AAPL", "MSFT", "NVDA",
                "TSLA", "GC=F", "CL=F", "EUR-USD", "USD-JPY", "^VIX",
            ]
            .into_iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
        } else {
            symbols.to_vec()
        };

        let mut results = Vec::new();
        for symbol in selected {
            let Some(quote_state) = self.quotes.read().await.get(&symbol).cloned() else {
                continue;
            };

            let daily_bars = match self.get_ohlc(&symbol, Interval::D1, 260).await {
                Ok(bars) => bars,
                Err(_) => continue,
            };
            if daily_bars.is_empty() {
                continue;
            }

            let mut returns = BTreeMap::new();
            let price = quote_state.price;
            returns.insert(
                ReturnPeriod::D1,
                percentage_change(price, reference_close(&daily_bars, 1)),
            );
            returns.insert(
                ReturnPeriod::W1,
                percentage_change(price, reference_close(&daily_bars, 5)),
            );
            returns.insert(
                ReturnPeriod::M1,
                percentage_change(price, reference_close(&daily_bars, 21)),
            );
            returns.insert(
                ReturnPeriod::M3,
                percentage_change(price, reference_close(&daily_bars, 63)),
            );
            returns.insert(
                ReturnPeriod::Ytd,
                percentage_change(price, ytd_close(&daily_bars)),
            );

            results.push(SymbolPerformance {
                symbol: quote_state.instrument.symbol.to_string(),
                name: quote_state.instrument.name.to_string(),
                asset_class: quote_state.instrument.asset_class,
                price: round(price),
                returns,
            });
        }

        results
    }

    pub async fn breadth(&self) -> MarketBreadth {
        let quotes = self
            .quotes
            .read()
            .await
            .values()
            .cloned()
            .map(QuoteState::into_quote)
            .collect::<Vec<_>>();

        let mut advancers = 0u32;
        let mut decliners = 0u32;
        let mut unchanged = 0u32;

        for quote in &quotes {
            if quote.change_pct > 0.05 {
                advancers += 1;
            } else if quote.change_pct < -0.05 {
                decliners += 1;
            } else {
                unchanged += 1;
            }
        }

        let total = advancers + decliners;
        let vix = quotes
            .iter()
            .find(|quote| quote.symbol == "^VIX")
            .map(|quote| quote.price)
            .unwrap_or(15.0);
        let put_call_ratio = round((0.7 + (vix - 12.0) * 0.03).clamp(0.4, 1.8));

        MarketBreadth {
            advancers,
            decliners,
            unchanged,
            new_highs: advancers / 2,
            new_lows: decliners / 2,
            put_call_ratio,
            advance_decline_ratio: round(advancers as f64 / decliners.max(1) as f64),
            breadth_pct: if total > 0 {
                round((advancers as f64 / total as f64) * 100.0)
            } else {
                50.0
            },
        }
    }

    pub async fn sector_performance(&self) -> Vec<SectorPerformance> {
        let mut grouped: HashMap<&str, Vec<Quote>> = HashMap::new();
        for quote in self
            .quotes
            .read()
            .await
            .values()
            .cloned()
            .map(QuoteState::into_quote)
        {
            if let Some(instrument) = find_instrument(&quote.symbol) {
                if let Some(sector) = instrument.sector {
                    grouped.entry(sector).or_default().push(quote);
                }
            }
        }

        let mut results = grouped
            .into_iter()
            .map(|(sector, quotes)| {
                let change_pct =
                    quotes.iter().map(|quote| quote.change_pct).sum::<f64>() / quotes.len() as f64;
                let market_cap = quotes
                    .iter()
                    .filter_map(|quote| quote.market_cap)
                    .sum::<f64>();
                let volume = quotes.iter().map(|quote| quote.volume).sum::<i64>();
                let top_gainer = quotes
                    .iter()
                    .max_by(|left, right| {
                        left.change_pct
                            .partial_cmp(&right.change_pct)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .cloned()
                    .unwrap_or_else(|| quotes[0].clone());
                let top_loser = quotes
                    .iter()
                    .min_by(|left, right| {
                        left.change_pct
                            .partial_cmp(&right.change_pct)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .cloned()
                    .unwrap_or_else(|| quotes[0].clone());

                SectorPerformance {
                    sector: sector.to_string(),
                    change_pct: round(change_pct),
                    market_cap: round(market_cap),
                    volume,
                    top_gainer: SectorMover {
                        symbol: top_gainer.symbol,
                        change_pct: top_gainer.change_pct,
                    },
                    top_loser: SectorMover {
                        symbol: top_loser.symbol,
                        change_pct: top_loser.change_pct,
                    },
                }
            })
            .collect::<Vec<_>>();

        results.sort_by(|left, right| {
            right
                .market_cap
                .partial_cmp(&left.market_cap)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        results
    }

    pub async fn heatmap(&self) -> Vec<HeatmapNode> {
        self.quotes
            .read()
            .await
            .values()
            .cloned()
            .filter_map(|state| {
                let instrument = state.instrument;
                let sector = instrument.sector?;
                let industry = instrument.industry?;
                let quote = state.into_quote();
                Some(HeatmapNode {
                    symbol: quote.symbol,
                    name: quote.name,
                    sector: sector.to_string(),
                    industry: industry.to_string(),
                    market_cap: quote.market_cap.unwrap_or(0.0),
                    change_pct: quote.change_pct,
                })
            })
            .collect()
    }

    pub fn spawn(self: Arc<Self>) {
        let ticker_service = self.clone();
        tokio::spawn(async move {
            let mut interval = time::interval(Duration::from_secs(1));
            loop {
                interval.tick().await;
                ticker_service.tick_once().await;
            }
        });

        if self.twelve_data.is_some() {
            let refresh_service = self.clone();
            tokio::spawn(async move {
                let mut interval = time::interval(Duration::from_secs(15));
                loop {
                    interval.tick().await;
                    refresh_service.refresh_provider_quotes().await;
                }
            });
        }
    }

    async fn tick_once(&self) {
        let mut guard = self.quotes.write().await;
        let mut rng = rand::rng();

        for state in guard.values_mut() {
            let volatility = match state.instrument.asset_class {
                AssetClass::Crypto => 0.0045,
                AssetClass::Forex => 0.0007,
                AssetClass::Commodity => 0.0020,
                AssetClass::Index => 0.0015,
                AssetClass::Equity => 0.0025,
            };

            let delta = rng.random_range(-volatility..volatility);
            state.price = (state.price * (1.0 + delta)).max(0.01);
            state.high = state.high.max(state.price);
            state.low = state.low.min(state.price);
            state.volume += (state.instrument.base_volume as f64 * 0.002).round() as i64;
            state.timestamp = Utc::now().timestamp_millis();

            let _ = self.broadcaster.send(state.to_tick());
        }
    }

    async fn refresh_provider_quotes(&self) {
        let Some(client) = &self.twelve_data else {
            return;
        };

        let symbols = {
            let tracked = self.tracked_symbols.read().await;
            if tracked.is_empty() {
                catalog()
                    .iter()
                    .filter_map(|instrument| {
                        instrument
                            .provider_symbol
                            .map(|_| instrument.symbol.to_string())
                    })
                    .take(12)
                    .collect::<Vec<_>>()
            } else {
                tracked.keys().cloned().collect::<Vec<_>>()
            }
        };

        for symbol in symbols {
            let Some(instrument) = find_instrument(&symbol) else {
                continue;
            };
            let Some(provider_symbol) = instrument.provider_symbol else {
                continue;
            };
            match client.fetch_quote(provider_symbol).await {
                Ok(provider_quote) => {
                    let mut guard = self.quotes.write().await;
                    if let Some(state) = guard.get_mut(&symbol) {
                        state.previous_close = provider_quote
                            .previous_close
                            .unwrap_or(state.previous_close);
                        state.open = provider_quote.open.unwrap_or(state.open);
                        state.high = provider_quote
                            .high
                            .unwrap_or(provider_quote.price.max(state.high));
                        state.low = provider_quote
                            .low
                            .unwrap_or(provider_quote.price.min(state.low));
                        state.price = provider_quote.price;
                        state.volume = provider_quote.volume.unwrap_or(state.volume);
                        state.timestamp = Utc::now().timestamp_millis();

                        let tick = state.to_tick();
                        let _ = self.broadcaster.send(tick);
                        self.persist_quote(state).await;
                    }
                }
                Err(error) => debug!("provider refresh skipped for {symbol}: {error}"),
            }
        }
    }

    async fn generate_ohlc(
        &self,
        symbol: &str,
        interval: Interval,
        limit: usize,
    ) -> AppResult<Vec<OhlcBar>> {
        let quote = self.get_quote(symbol).await?;
        let seconds = interval.seconds();
        let now = Utc::now().timestamp();
        let mut rng = rand::rng();
        let mut price = quote.previous_close.max(0.01);
        let mut bars = Vec::with_capacity(limit);

        for offset in (0..limit).rev() {
            let time = now - (offset as i64 * seconds);
            let drift = match quote.asset_class {
                AssetClass::Crypto => 0.012,
                AssetClass::Forex => 0.002,
                AssetClass::Commodity => 0.006,
                AssetClass::Index => 0.004,
                AssetClass::Equity => 0.005,
            };
            let open = price;
            let close = (open * (1.0 + rng.random_range(-drift..drift))).max(0.01);
            let high = open.max(close) * (1.0 + rng.random_range(0.0..drift));
            let low = open.min(close) * (1.0 - rng.random_range(0.0..drift));
            let volume = (quote.volume as f64 * rng.random_range(0.7..1.3) / limit as f64) as i64;
            price = close;

            bars.push(OhlcBar {
                time,
                open: round(open),
                high: round(high),
                low: round(low),
                close: round(close),
                volume: volume.max(1),
            });
        }

        Ok(bars)
    }

    async fn persist_quote(&self, state: &QuoteState) {
        let Some(pool) = &self.db_pool else {
            return;
        };

        if let Err(error) = sqlx::query(
            r#"
            INSERT INTO quote_snapshots (
                symbol,
                price,
                previous_close,
                open,
                high,
                low,
                change,
                change_pct,
                volume,
                market_cap,
                updated_at
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, NOW())
            ON CONFLICT (symbol) DO UPDATE SET
                price = EXCLUDED.price,
                previous_close = EXCLUDED.previous_close,
                open = EXCLUDED.open,
                high = EXCLUDED.high,
                low = EXCLUDED.low,
                change = EXCLUDED.change,
                change_pct = EXCLUDED.change_pct,
                volume = EXCLUDED.volume,
                market_cap = EXCLUDED.market_cap,
                updated_at = NOW()
            "#,
        )
        .bind(state.instrument.symbol)
        .bind(state.price)
        .bind(state.previous_close)
        .bind(state.open)
        .bind(state.high)
        .bind(state.low)
        .bind(state.price - state.previous_close)
        .bind(percentage_change(state.price, state.previous_close))
        .bind(state.volume)
        .bind(
            (state.instrument.asset_class == AssetClass::Equity)
                .then_some(state.price * state.instrument.base_volume as f64 * 50.0),
        )
        .execute(pool)
        .await
        {
            warn!(
                "failed to persist quote snapshot for {}: {error}",
                state.instrument.symbol
            );
        }
    }

    async fn persist_bars(&self, symbol: &str, interval: Interval, bars: &[OhlcBar]) {
        let Some(pool) = &self.db_pool else {
            return;
        };

        for bar in bars {
            let Some(bucket) = Utc.timestamp_opt(bar.time, 0).single() else {
                continue;
            };
            if let Err(error) = sqlx::query(
                r#"
                INSERT INTO ohlc_bars (symbol, interval, bucket, open, high, low, close, volume)
                VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                ON CONFLICT (symbol, interval, bucket) DO UPDATE SET
                    open = EXCLUDED.open,
                    high = EXCLUDED.high,
                    low = EXCLUDED.low,
                    close = EXCLUDED.close,
                    volume = EXCLUDED.volume
                "#,
            )
            .bind(symbol)
            .bind(interval.twelve_data_value())
            .bind(bucket)
            .bind(bar.open)
            .bind(bar.high)
            .bind(bar.low)
            .bind(bar.close)
            .bind(bar.volume)
            .execute(pool)
            .await
            {
                warn!("failed to persist ohlc bar for {symbol}: {error}");
                break;
            }
        }
    }
}

#[derive(Clone)]
pub struct ContentService {
    news: Arc<RwLock<Vec<NewsItem>>>,
    economic_events: Arc<RwLock<Vec<EconomicEvent>>>,
    macro_indicators: Arc<RwLock<Vec<MacroIndicator>>>,
    trading_economics: Option<TradingEconomicsClient>,
}

impl ContentService {
    pub fn new(config: &Config) -> Self {
        Self {
            news: Arc::new(RwLock::new(seed_news())),
            economic_events: Arc::new(RwLock::new(seed_events())),
            macro_indicators: Arc::new(RwLock::new(seed_indicators())),
            trading_economics: config
                .trading_economics_api_key
                .as_ref()
                .map(|api_key| TradingEconomicsClient::new(api_key.clone())),
        }
    }

    pub fn mode(&self) -> &'static str {
        if self.trading_economics.is_some() {
            "hybrid"
        } else {
            "seeded"
        }
    }

    pub fn spawn(self: Arc<Self>) {
        if self.trading_economics.is_none() {
            return;
        }

        tokio::spawn(async move {
            let mut interval = time::interval(Duration::from_secs(300));
            loop {
                interval.tick().await;
                self.refresh().await;
            }
        });
    }

    pub async fn news(
        &self,
        page: u32,
        page_size: u32,
        category: Option<NewsCategory>,
    ) -> Vec<NewsItem> {
        let page = page.max(1);
        let page_size = page_size.max(1);
        let filtered = self
            .news
            .read()
            .await
            .iter()
            .filter(|item| {
                category
                    .map(|category| item.category == category)
                    .unwrap_or(true)
            })
            .cloned()
            .collect::<Vec<_>>();
        let start = ((page - 1) * page_size) as usize;
        filtered
            .into_iter()
            .skip(start)
            .take(page_size as usize)
            .collect()
    }

    pub async fn news_for_symbol(&self, symbol: &str) -> Vec<NewsItem> {
        self.news
            .read()
            .await
            .iter()
            .filter(|item| item.symbols.iter().any(|candidate| candidate == symbol))
            .cloned()
            .collect()
    }

    pub async fn economic_calendar(
        &self,
        importance: Option<EventImportance>,
    ) -> Vec<EconomicEvent> {
        self.economic_events
            .read()
            .await
            .iter()
            .filter(|event| {
                importance
                    .map(|importance| event.importance.rank() >= importance.rank())
                    .unwrap_or(true)
            })
            .cloned()
            .collect()
    }

    pub async fn macro_indicators(&self) -> Vec<MacroIndicator> {
        self.macro_indicators.read().await.clone()
    }

    async fn refresh(&self) {
        let Some(client) = &self.trading_economics else {
            return;
        };

        if let Ok(news) = client.fetch_news().await {
            if !news.is_empty() {
                *self.news.write().await = news;
            }
        }

        if let Ok(events) = client.fetch_calendar().await {
            if !events.is_empty() {
                *self.economic_events.write().await = events;
            }
        }
    }
}

#[derive(Clone, Default)]
pub struct AnalysisService;

impl AnalysisService {
    pub fn new() -> Self {
        Self
    }

    pub async fn analyze_symbol(
        &self,
        market: &MarketService,
        content: &ContentService,
        symbol: &str,
        interval: Interval,
        limit: usize,
    ) -> AppResult<SymbolAnalysis> {
        let analysis_limit = limit.max(60);
        let quote = market.get_quote(symbol).await?;
        let bars = market.get_ohlc(symbol, interval, analysis_limit).await?;
        let news = content.news_for_symbol(symbol).await;
        Ok(analyze_symbol_context(&quote, interval, &bars, &news))
    }
}

#[derive(Clone)]
struct TwelveDataClient {
    http: Client,
    api_key: String,
    base_url: String,
}

impl TwelveDataClient {
    fn new(api_key: String) -> Self {
        Self {
            http: Client::new(),
            api_key,
            base_url: "https://api.twelvedata.com".to_string(),
        }
    }

    async fn fetch_quote(&self, symbol: &str) -> AppResult<ProviderQuote> {
        let response = self
            .http
            .get(format!("{}/quote", self.base_url))
            .query(&[("symbol", symbol), ("apikey", self.api_key.as_str())])
            .send()
            .await?
            .error_for_status()?;

        let body = response.json::<TwelveQuoteResponse>().await?;
        Ok(ProviderQuote {
            price: parse_number(&body.price).unwrap_or_default(),
            previous_close: body.previous_close.as_deref().and_then(parse_number),
            open: body.open.as_deref().and_then(parse_number),
            high: body.high.as_deref().and_then(parse_number),
            low: body.low.as_deref().and_then(parse_number),
            volume: body.volume.as_deref().and_then(parse_integer),
        })
    }

    async fn fetch_ohlc(
        &self,
        symbol: &str,
        interval: Interval,
        limit: usize,
    ) -> AppResult<Vec<OhlcBar>> {
        let response = self
            .http
            .get(format!("{}/time_series", self.base_url))
            .query(&[
                ("symbol", symbol),
                ("interval", interval.twelve_data_value()),
                ("outputsize", &limit.to_string()),
                ("apikey", self.api_key.as_str()),
            ])
            .send()
            .await?
            .error_for_status()?;

        let body = response.json::<TwelveTimeSeriesResponse>().await?;
        let mut bars = Vec::new();
        for value in body.values.unwrap_or_default().into_iter().rev() {
            let timestamp =
                parse_datetime_seconds(&value.datetime).unwrap_or_else(|| Utc::now().timestamp());
            bars.push(OhlcBar {
                time: timestamp,
                open: parse_number(&value.open).unwrap_or_default(),
                high: parse_number(&value.high).unwrap_or_default(),
                low: parse_number(&value.low).unwrap_or_default(),
                close: parse_number(&value.close).unwrap_or_default(),
                volume: parse_integer(&value.volume).unwrap_or(0),
            });
        }
        Ok(bars)
    }
}

#[derive(Clone)]
struct TradingEconomicsClient {
    http: Client,
    api_key: String,
    base_url: String,
}

impl TradingEconomicsClient {
    fn new(api_key: String) -> Self {
        Self {
            http: Client::new(),
            api_key,
            base_url: "https://api.tradingeconomics.com".to_string(),
        }
    }

    async fn fetch_news(&self) -> AppResult<Vec<NewsItem>> {
        let response = self
            .http
            .get(format!("{}/news", self.base_url))
            .query(&[("c", self.api_key.as_str()), ("f", "json")])
            .send()
            .await?
            .error_for_status()?;

        let items = response.json::<Vec<TradingEconomicsNewsResponse>>().await?;
        Ok(items
            .into_iter()
            .take(20)
            .map(|item| NewsItem {
                id: item.id.unwrap_or_else(|| Uuid::new_v4().to_string()),
                headline: item.title,
                summary: item
                    .description
                    .unwrap_or_else(|| "Market update".to_string()),
                source: item
                    .source
                    .unwrap_or_else(|| "Trading Economics".to_string()),
                url: item
                    .url
                    .unwrap_or_else(|| "https://tradingeconomics.com".to_string()),
                symbols: item
                    .symbol
                    .into_iter()
                    .filter(|symbol| find_instrument(symbol).is_some())
                    .collect(),
                category: NewsCategory::Macro,
                sentiment: NewsSentiment::Neutral,
                published_at: item
                    .date
                    .and_then(|value| parse_datetime_millis(&value))
                    .unwrap_or_else(|| Utc::now().timestamp_millis()),
            })
            .collect())
    }

    async fn fetch_calendar(&self) -> AppResult<Vec<EconomicEvent>> {
        let response = self
            .http
            .get(format!("{}/calendar", self.base_url))
            .query(&[("c", self.api_key.as_str()), ("f", "json")])
            .send()
            .await?
            .error_for_status()?;

        let items = response
            .json::<Vec<TradingEconomicsCalendarResponse>>()
            .await?;
        Ok(items
            .into_iter()
            .take(25)
            .map(|item| EconomicEvent {
                id: item
                    .calendar_id
                    .unwrap_or_else(|| Uuid::new_v4().to_string()),
                name: item.event,
                country: country_to_iso(&item.country),
                importance: importance_from_level(item.importance.unwrap_or(2)),
                scheduled_at: item
                    .date
                    .and_then(|value| parse_datetime_millis(&value))
                    .unwrap_or_else(|| Utc::now().timestamp_millis()),
                actual: item.actual.as_deref().and_then(parse_number),
                forecast: item.forecast.as_deref().and_then(parse_number),
                previous: item.previous.as_deref().and_then(parse_number),
                unit: item.unit.unwrap_or_default(),
            })
            .collect())
    }
}

#[derive(Debug)]
struct ProviderQuote {
    price: f64,
    previous_close: Option<f64>,
    open: Option<f64>,
    high: Option<f64>,
    low: Option<f64>,
    volume: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct TwelveQuoteResponse {
    price: String,
    previous_close: Option<String>,
    open: Option<String>,
    high: Option<String>,
    low: Option<String>,
    volume: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TwelveTimeSeriesResponse {
    values: Option<Vec<TwelveBarResponse>>,
}

#[derive(Debug, Deserialize)]
struct TwelveBarResponse {
    datetime: String,
    open: String,
    high: String,
    low: String,
    close: String,
    volume: String,
}

#[derive(Debug, Deserialize)]
struct TradingEconomicsNewsResponse {
    #[serde(rename = "id")]
    id: Option<String>,
    #[serde(rename = "title")]
    title: String,
    #[serde(rename = "description")]
    description: Option<String>,
    #[serde(rename = "source")]
    source: Option<String>,
    #[serde(rename = "date")]
    date: Option<String>,
    #[serde(rename = "url")]
    url: Option<String>,
    #[serde(rename = "symbol")]
    symbol: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct TradingEconomicsCalendarResponse {
    event: String,
    country: String,
    importance: Option<u8>,
    date: Option<String>,
    actual: Option<String>,
    forecast: Option<String>,
    previous: Option<String>,
    unit: Option<String>,
    #[serde(rename = "calendarId")]
    calendar_id: Option<String>,
}

// ---------- Economy Service ----------

struct IndicatorTemplate {
    id: &'static str,
    name: &'static str,
    country: &'static str,
    category: &'static str,
    base_value: f64,
    variance: f64,
    unit: &'static str,
    frequency: &'static str,
}

const INDICATOR_TEMPLATES: &[IndicatorTemplate] = &[
    // US primary (~18 indicators)
    IndicatorTemplate {
        id: "us-fed-funds-rate",
        name: "Fed Funds Rate",
        country: "US",
        category: "rates",
        base_value: 5.25,
        variance: 0.25,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "us-10y-yield",
        name: "US 10Y Yield",
        country: "US",
        category: "rates",
        base_value: 4.35,
        variance: 0.4,
        unit: "%",
        frequency: "daily",
    },
    IndicatorTemplate {
        id: "us-nfp",
        name: "Non-Farm Payrolls",
        country: "US",
        category: "jobs",
        base_value: 200.0,
        variance: 80.0,
        unit: "K",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-unemployment",
        name: "Unemployment Rate",
        country: "US",
        category: "jobs",
        base_value: 3.8,
        variance: 0.3,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-initial-claims",
        name: "Initial Jobless Claims",
        country: "US",
        category: "jobs",
        base_value: 220.0,
        variance: 20.0,
        unit: "K",
        frequency: "weekly",
    },
    IndicatorTemplate {
        id: "us-cpi-yoy",
        name: "CPI YoY",
        country: "US",
        category: "inflation",
        base_value: 3.2,
        variance: 0.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-core-cpi-mom",
        name: "Core CPI MoM",
        country: "US",
        category: "inflation",
        base_value: 0.3,
        variance: 0.1,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-pce-yoy",
        name: "PCE YoY",
        country: "US",
        category: "inflation",
        base_value: 2.8,
        variance: 0.4,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-gdp-qoq",
        name: "GDP QoQ",
        country: "US",
        category: "growth",
        base_value: 2.5,
        variance: 1.0,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "us-industrial-prod",
        name: "Industrial Production",
        country: "US",
        category: "growth",
        base_value: 0.2,
        variance: 0.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-housing-starts",
        name: "Housing Starts",
        country: "US",
        category: "housing",
        base_value: 1.4,
        variance: 0.15,
        unit: "M",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-building-permits",
        name: "Building Permits",
        country: "US",
        category: "housing",
        base_value: 1.45,
        variance: 0.12,
        unit: "M",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-existing-home-sales",
        name: "Existing Home Sales",
        country: "US",
        category: "housing",
        base_value: 4.1,
        variance: 0.3,
        unit: "M",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-ism-mfg-pmi",
        name: "ISM Manufacturing PMI",
        country: "US",
        category: "manufacturing",
        base_value: 49.5,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-ism-svc-pmi",
        name: "ISM Services PMI",
        country: "US",
        category: "manufacturing",
        base_value: 53.0,
        variance: 2.5,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-consumer-confidence",
        name: "Consumer Confidence",
        country: "US",
        category: "consumer",
        base_value: 102.0,
        variance: 8.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-retail-sales-mom",
        name: "Retail Sales MoM",
        country: "US",
        category: "consumer",
        base_value: 0.4,
        variance: 0.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "us-trade-balance",
        name: "Trade Balance",
        country: "US",
        category: "trade",
        base_value: -65.0,
        variance: 8.0,
        unit: "B",
        frequency: "monthly",
    },
    // GB secondary
    IndicatorTemplate {
        id: "gb-central-rate",
        name: "BOE Rate",
        country: "GB",
        category: "rates",
        base_value: 5.0,
        variance: 0.25,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "gb-gdp-qoq",
        name: "GDP QoQ",
        country: "GB",
        category: "growth",
        base_value: 0.3,
        variance: 0.6,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "gb-cpi-yoy",
        name: "CPI YoY",
        country: "GB",
        category: "inflation",
        base_value: 3.5,
        variance: 0.6,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "gb-unemployment",
        name: "Unemployment Rate",
        country: "GB",
        category: "jobs",
        base_value: 4.2,
        variance: 0.8,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "gb-mfg-pmi",
        name: "Manufacturing PMI",
        country: "GB",
        category: "manufacturing",
        base_value: 48.5,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "gb-trade-balance",
        name: "Trade Balance",
        country: "GB",
        category: "trade",
        base_value: -18.0,
        variance: 4.0,
        unit: "B",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "gb-industrial-prod",
        name: "Industrial Production",
        country: "GB",
        category: "growth",
        base_value: 0.1,
        variance: 0.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "gb-retail-sales",
        name: "Retail Sales MoM",
        country: "GB",
        category: "consumer",
        base_value: 0.3,
        variance: 0.4,
        unit: "%",
        frequency: "monthly",
    },
    // JP secondary
    IndicatorTemplate {
        id: "jp-central-rate",
        name: "BOJ Rate",
        country: "JP",
        category: "rates",
        base_value: 0.1,
        variance: 0.05,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "jp-gdp-qoq",
        name: "GDP QoQ",
        country: "JP",
        category: "growth",
        base_value: 0.3,
        variance: 0.6,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "jp-cpi-yoy",
        name: "CPI YoY",
        country: "JP",
        category: "inflation",
        base_value: 2.8,
        variance: 0.6,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "jp-unemployment",
        name: "Unemployment Rate",
        country: "JP",
        category: "jobs",
        base_value: 2.6,
        variance: 0.3,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "jp-mfg-pmi",
        name: "Manufacturing PMI",
        country: "JP",
        category: "manufacturing",
        base_value: 48.5,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "jp-trade-balance",
        name: "Trade Balance",
        country: "JP",
        category: "trade",
        base_value: -3.5,
        variance: 4.0,
        unit: "B",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "jp-industrial-prod",
        name: "Industrial Production",
        country: "JP",
        category: "growth",
        base_value: 0.1,
        variance: 0.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "jp-retail-sales",
        name: "Retail Sales MoM",
        country: "JP",
        category: "consumer",
        base_value: 0.3,
        variance: 0.4,
        unit: "%",
        frequency: "monthly",
    },
    // DE secondary
    IndicatorTemplate {
        id: "de-central-rate",
        name: "ECB Rate",
        country: "DE",
        category: "rates",
        base_value: 3.75,
        variance: 0.25,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "de-gdp-qoq",
        name: "GDP QoQ",
        country: "DE",
        category: "growth",
        base_value: 0.1,
        variance: 0.6,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "de-cpi-yoy",
        name: "CPI YoY",
        country: "DE",
        category: "inflation",
        base_value: 2.5,
        variance: 0.6,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "de-unemployment",
        name: "Unemployment Rate",
        country: "DE",
        category: "jobs",
        base_value: 5.8,
        variance: 0.8,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "de-mfg-pmi",
        name: "Manufacturing PMI",
        country: "DE",
        category: "manufacturing",
        base_value: 48.5,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "de-trade-balance",
        name: "Trade Balance",
        country: "DE",
        category: "trade",
        base_value: 16.0,
        variance: 5.0,
        unit: "B",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "de-industrial-prod",
        name: "Industrial Production",
        country: "DE",
        category: "growth",
        base_value: 0.1,
        variance: 0.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "de-retail-sales",
        name: "Retail Sales MoM",
        country: "DE",
        category: "consumer",
        base_value: 0.3,
        variance: 0.4,
        unit: "%",
        frequency: "monthly",
    },
    // CA secondary
    IndicatorTemplate {
        id: "ca-central-rate",
        name: "BOC Rate",
        country: "CA",
        category: "rates",
        base_value: 4.5,
        variance: 0.25,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "ca-gdp-qoq",
        name: "GDP QoQ",
        country: "CA",
        category: "growth",
        base_value: 0.3,
        variance: 0.6,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "ca-cpi-yoy",
        name: "CPI YoY",
        country: "CA",
        category: "inflation",
        base_value: 2.5,
        variance: 0.6,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "ca-unemployment",
        name: "Unemployment Rate",
        country: "CA",
        category: "jobs",
        base_value: 5.5,
        variance: 0.8,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "ca-mfg-pmi",
        name: "Manufacturing PMI",
        country: "CA",
        category: "manufacturing",
        base_value: 48.5,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "ca-trade-balance",
        name: "Trade Balance",
        country: "CA",
        category: "trade",
        base_value: -2.5,
        variance: 4.0,
        unit: "B",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "ca-industrial-prod",
        name: "Industrial Production",
        country: "CA",
        category: "growth",
        base_value: 0.1,
        variance: 0.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "ca-retail-sales",
        name: "Retail Sales MoM",
        country: "CA",
        category: "consumer",
        base_value: 0.3,
        variance: 0.4,
        unit: "%",
        frequency: "monthly",
    },
    // FR secondary
    IndicatorTemplate {
        id: "fr-central-rate",
        name: "ECB Rate",
        country: "FR",
        category: "rates",
        base_value: 3.75,
        variance: 0.25,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "fr-gdp-qoq",
        name: "GDP QoQ",
        country: "FR",
        category: "growth",
        base_value: 0.3,
        variance: 0.6,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "fr-cpi-yoy",
        name: "CPI YoY",
        country: "FR",
        category: "inflation",
        base_value: 2.5,
        variance: 0.6,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "fr-unemployment",
        name: "Unemployment Rate",
        country: "FR",
        category: "jobs",
        base_value: 7.3,
        variance: 0.8,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "fr-mfg-pmi",
        name: "Manufacturing PMI",
        country: "FR",
        category: "manufacturing",
        base_value: 48.5,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "fr-trade-balance",
        name: "Trade Balance",
        country: "FR",
        category: "trade",
        base_value: -8.0,
        variance: 4.0,
        unit: "B",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "fr-industrial-prod",
        name: "Industrial Production",
        country: "FR",
        category: "growth",
        base_value: 0.1,
        variance: 0.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "fr-retail-sales",
        name: "Retail Sales MoM",
        country: "FR",
        category: "consumer",
        base_value: 0.3,
        variance: 0.4,
        unit: "%",
        frequency: "monthly",
    },
    // IT secondary
    IndicatorTemplate {
        id: "it-central-rate",
        name: "ECB Rate",
        country: "IT",
        category: "rates",
        base_value: 3.75,
        variance: 0.25,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "it-gdp-qoq",
        name: "GDP QoQ",
        country: "IT",
        category: "growth",
        base_value: 0.3,
        variance: 0.6,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "it-cpi-yoy",
        name: "CPI YoY",
        country: "IT",
        category: "inflation",
        base_value: 1.8,
        variance: 0.6,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "it-unemployment",
        name: "Unemployment Rate",
        country: "IT",
        category: "jobs",
        base_value: 7.8,
        variance: 0.8,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "it-mfg-pmi",
        name: "Manufacturing PMI",
        country: "IT",
        category: "manufacturing",
        base_value: 48.5,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "it-trade-balance",
        name: "Trade Balance",
        country: "IT",
        category: "trade",
        base_value: 4.5,
        variance: 4.0,
        unit: "B",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "it-industrial-prod",
        name: "Industrial Production",
        country: "IT",
        category: "growth",
        base_value: 0.1,
        variance: 0.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "it-retail-sales",
        name: "Retail Sales MoM",
        country: "IT",
        category: "consumer",
        base_value: 0.3,
        variance: 0.4,
        unit: "%",
        frequency: "monthly",
    },
    // CN tertiary
    IndicatorTemplate {
        id: "cn-central-rate",
        name: "PBOC LPR",
        country: "CN",
        category: "rates",
        base_value: 3.45,
        variance: 0.5,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "cn-gdp-qoq",
        name: "GDP QoQ",
        country: "CN",
        category: "growth",
        base_value: 5.2,
        variance: 1.0,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "cn-cpi-yoy",
        name: "CPI YoY",
        country: "CN",
        category: "inflation",
        base_value: 0.5,
        variance: 0.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "cn-unemployment",
        name: "Unemployment Rate",
        country: "CN",
        category: "jobs",
        base_value: 5.2,
        variance: 1.2,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "cn-mfg-pmi",
        name: "Manufacturing PMI",
        country: "CN",
        category: "manufacturing",
        base_value: 50.0,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "cn-trade-balance",
        name: "Trade Balance",
        country: "CN",
        category: "trade",
        base_value: 75.0,
        variance: 15.0,
        unit: "B",
        frequency: "monthly",
    },
    // IN tertiary
    IndicatorTemplate {
        id: "in-central-rate",
        name: "RBI Repo Rate",
        country: "IN",
        category: "rates",
        base_value: 6.5,
        variance: 0.5,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "in-gdp-qoq",
        name: "GDP QoQ",
        country: "IN",
        category: "growth",
        base_value: 7.8,
        variance: 1.0,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "in-cpi-yoy",
        name: "CPI YoY",
        country: "IN",
        category: "inflation",
        base_value: 5.1,
        variance: 1.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "in-unemployment",
        name: "Unemployment Rate",
        country: "IN",
        category: "jobs",
        base_value: 5.5,
        variance: 1.2,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "in-mfg-pmi",
        name: "Manufacturing PMI",
        country: "IN",
        category: "manufacturing",
        base_value: 50.0,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "in-trade-balance",
        name: "Trade Balance",
        country: "IN",
        category: "trade",
        base_value: -22.0,
        variance: 8.0,
        unit: "B",
        frequency: "monthly",
    },
    // BR tertiary
    IndicatorTemplate {
        id: "br-central-rate",
        name: "SELIC Rate",
        country: "BR",
        category: "rates",
        base_value: 10.5,
        variance: 0.5,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "br-gdp-qoq",
        name: "GDP QoQ",
        country: "BR",
        category: "growth",
        base_value: 2.9,
        variance: 1.0,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "br-cpi-yoy",
        name: "CPI YoY",
        country: "BR",
        category: "inflation",
        base_value: 4.6,
        variance: 1.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "br-unemployment",
        name: "Unemployment Rate",
        country: "BR",
        category: "jobs",
        base_value: 7.9,
        variance: 1.2,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "br-mfg-pmi",
        name: "Manufacturing PMI",
        country: "BR",
        category: "manufacturing",
        base_value: 50.0,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "br-trade-balance",
        name: "Trade Balance",
        country: "BR",
        category: "trade",
        base_value: 8.5,
        variance: 8.0,
        unit: "B",
        frequency: "monthly",
    },
    // AU tertiary
    IndicatorTemplate {
        id: "au-central-rate",
        name: "RBA Cash Rate",
        country: "AU",
        category: "rates",
        base_value: 4.1,
        variance: 0.5,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "au-gdp-qoq",
        name: "GDP QoQ",
        country: "AU",
        category: "growth",
        base_value: 1.2,
        variance: 1.0,
        unit: "%",
        frequency: "quarterly",
    },
    IndicatorTemplate {
        id: "au-cpi-yoy",
        name: "CPI YoY",
        country: "AU",
        category: "inflation",
        base_value: 3.4,
        variance: 1.5,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "au-unemployment",
        name: "Unemployment Rate",
        country: "AU",
        category: "jobs",
        base_value: 3.9,
        variance: 1.2,
        unit: "%",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "au-mfg-pmi",
        name: "Manufacturing PMI",
        country: "AU",
        category: "manufacturing",
        base_value: 50.0,
        variance: 3.0,
        unit: "idx",
        frequency: "monthly",
    },
    IndicatorTemplate {
        id: "au-trade-balance",
        name: "Trade Balance",
        country: "AU",
        category: "trade",
        base_value: 10.0,
        variance: 4.0,
        unit: "B",
        frequency: "monthly",
    },
];

fn seed_country_profiles() -> Vec<CountryProfile> {
    vec![
        CountryProfile {
            code: "US".into(),
            name: "United States".into(),
            flag: "\u{1F1FA}\u{1F1F8}".into(),
            tier: CountryTier::Primary,
            currency: "USD".into(),
        },
        CountryProfile {
            code: "GB".into(),
            name: "United Kingdom".into(),
            flag: "\u{1F1EC}\u{1F1E7}".into(),
            tier: CountryTier::Secondary,
            currency: "GBP".into(),
        },
        CountryProfile {
            code: "JP".into(),
            name: "Japan".into(),
            flag: "\u{1F1EF}\u{1F1F5}".into(),
            tier: CountryTier::Secondary,
            currency: "JPY".into(),
        },
        CountryProfile {
            code: "DE".into(),
            name: "Germany".into(),
            flag: "\u{1F1E9}\u{1F1EA}".into(),
            tier: CountryTier::Secondary,
            currency: "EUR".into(),
        },
        CountryProfile {
            code: "CA".into(),
            name: "Canada".into(),
            flag: "\u{1F1E8}\u{1F1E6}".into(),
            tier: CountryTier::Secondary,
            currency: "CAD".into(),
        },
        CountryProfile {
            code: "FR".into(),
            name: "France".into(),
            flag: "\u{1F1EB}\u{1F1F7}".into(),
            tier: CountryTier::Secondary,
            currency: "EUR".into(),
        },
        CountryProfile {
            code: "IT".into(),
            name: "Italy".into(),
            flag: "\u{1F1EE}\u{1F1F9}".into(),
            tier: CountryTier::Secondary,
            currency: "EUR".into(),
        },
        CountryProfile {
            code: "CN".into(),
            name: "China".into(),
            flag: "\u{1F1E8}\u{1F1F3}".into(),
            tier: CountryTier::Tertiary,
            currency: "CNY".into(),
        },
        CountryProfile {
            code: "IN".into(),
            name: "India".into(),
            flag: "\u{1F1EE}\u{1F1F3}".into(),
            tier: CountryTier::Tertiary,
            currency: "INR".into(),
        },
        CountryProfile {
            code: "BR".into(),
            name: "Brazil".into(),
            flag: "\u{1F1E7}\u{1F1F7}".into(),
            tier: CountryTier::Tertiary,
            currency: "BRL".into(),
        },
        CountryProfile {
            code: "AU".into(),
            name: "Australia".into(),
            flag: "\u{1F1E6}\u{1F1FA}".into(),
            tier: CountryTier::Tertiary,
            currency: "AUD".into(),
        },
    ]
}

fn seed_country_indicators() -> HashMap<String, Vec<CountryIndicator>> {
    let now = Utc::now().timestamp_millis();
    let day: i64 = 86_400_000;
    let mut rng = rand::rng();
    let mut map: HashMap<String, Vec<CountryIndicator>> = HashMap::new();

    for t in INDICATOR_TEMPLATES {
        let value = round(t.base_value + (rng.random::<f64>() - 0.5) * 2.0 * t.variance);
        let previous_value = round(t.base_value + (rng.random::<f64>() - 0.5) * 2.0 * t.variance);
        let change = round(value - previous_value);

        let updated_ago = match t.frequency {
            "daily" => rng.random_range(0..2) * day,
            "weekly" => rng.random_range(0..7) * day,
            "quarterly" => rng.random_range(10..40) * day,
            _ => rng.random_range(3..17) * day,
        };

        let indicator = CountryIndicator {
            id: t.id.to_string(),
            country: t.country.to_string(),
            category: t.category.to_string(),
            name: t.name.to_string(),
            value,
            previous_value,
            change,
            unit: t.unit.to_string(),
            frequency: t.frequency.to_string(),
            updated_at: now - updated_ago,
        };

        map.entry(t.country.to_string())
            .or_default()
            .push(indicator);
    }

    map
}

#[derive(Clone)]
pub struct EconomyService {
    profiles: Vec<CountryProfile>,
    indicators: Arc<RwLock<HashMap<String, Vec<CountryIndicator>>>>,
    history_cache: Arc<RwLock<HashMap<String, IndicatorHistory>>>,
}

impl EconomyService {
    pub fn new() -> Self {
        Self {
            profiles: seed_country_profiles(),
            indicators: Arc::new(RwLock::new(seed_country_indicators())),
            history_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn countries(&self) -> Vec<CountryProfile> {
        self.profiles.clone()
    }

    pub async fn country_indicators(&self, country: &str) -> Option<Vec<CountryIndicator>> {
        let upper = country.to_uppercase();
        if !self.profiles.iter().any(|p| p.code == upper) {
            return None;
        }
        let lock = self.indicators.read().await;
        Some(lock.get(&upper).cloned().unwrap_or_default())
    }

    pub async fn indicator_history(
        &self,
        country: &str,
        indicator_id: &str,
    ) -> Option<IndicatorHistory> {
        let upper = country.to_uppercase();
        let cache_key = format!("{}:{}", upper, indicator_id);

        // Check cache first
        {
            let cache = self.history_cache.read().await;
            if let Some(cached) = cache.get(&cache_key) {
                return Some(cached.clone());
            }
        }

        // Find the indicator's current value and template
        let (ind_value, variance, base_value) = {
            let indicators = self.indicators.read().await;
            let ind = indicators
                .get(&upper)?
                .iter()
                .find(|i| i.id == indicator_id)?;
            let template = INDICATOR_TEMPLATES.iter().find(|t| t.id == indicator_id)?;
            (ind.value, template.variance, template.base_value)
        };

        // Generate history without holding any locks across awaits
        let history = {
            let now = Utc::now().timestamp();
            let month: i64 = 30 * 86_400;
            let mut rng = rand::rng();
            let mut points = Vec::with_capacity(60);

            let mut val = ind_value;
            for i in 0..60_i64 {
                points.push(HistoryPoint {
                    time: now - i * month,
                    value: round(val),
                });
                val -= (rng.random::<f64>() - 0.48) * variance * 0.3;
                val = val.clamp(base_value - variance * 3.0, base_value + variance * 3.0);
            }
            points.reverse();

            IndicatorHistory {
                indicator_id: indicator_id.to_string(),
                country: upper.clone(),
                points,
            }
        };

        // Cache it
        self.history_cache
            .write()
            .await
            .insert(cache_key, history.clone());
        Some(history)
    }
}

fn seed_news() -> Vec<NewsItem> {
    let now = Utc::now().timestamp_millis();
    vec![
        NewsItem {
            id: "news-1".to_string(),
            headline: "Mega-cap tech leads the open as yields ease".to_string(),
            summary: "Large-cap technology outperformed early after a softer rates backdrop supported growth exposure.".to_string(),
            source: "Middling Wire".to_string(),
            url: "https://example.com/news/mega-cap-tech".to_string(),
            symbols: vec!["AAPL".to_string(), "MSFT".to_string(), "NVDA".to_string()],
            category: NewsCategory::General,
            sentiment: NewsSentiment::Positive,
            published_at: now - 3_600_000,
        },
        NewsItem {
            id: "news-2".to_string(),
            headline: "Bitcoin steadies while traders watch ETF flows".to_string(),
            summary: "Crypto markets consolidated after a volatile week, with BTC and ETH volumes staying elevated.".to_string(),
            source: "Middling Wire".to_string(),
            url: "https://example.com/news/bitcoin-etf-flows".to_string(),
            symbols: vec!["BTC-USD".to_string(), "ETH-USD".to_string()],
            category: NewsCategory::Crypto,
            sentiment: NewsSentiment::Neutral,
            published_at: now - 7_200_000,
        },
        NewsItem {
            id: "news-3".to_string(),
            headline: "Dollar mixed ahead of next inflation print".to_string(),
            summary: "FX markets were range-bound as traders waited for the next macro inflation data release.".to_string(),
            source: "Middling Wire".to_string(),
            url: "https://example.com/news/dollar-inflation".to_string(),
            symbols: vec!["EUR-USD".to_string(), "USD-JPY".to_string()],
            category: NewsCategory::Forex,
            sentiment: NewsSentiment::Neutral,
            published_at: now - 10_800_000,
        },
        NewsItem {
            id: "news-4".to_string(),
            headline: "Fed-sensitive sectors rally as volatility cools".to_string(),
            summary: "Financials and rate-sensitive growth names gained while the VIX traded lower on the session.".to_string(),
            source: "Middling Wire".to_string(),
            url: "https://example.com/news/fed-sensitive-sectors".to_string(),
            symbols: vec!["^VIX".to_string(), "JPM".to_string(), "MSFT".to_string()],
            category: NewsCategory::Macro,
            sentiment: NewsSentiment::Positive,
            published_at: now - 14_400_000,
        },
    ]
}

fn seed_events() -> Vec<EconomicEvent> {
    let now = Utc::now().timestamp_millis();
    vec![
        EconomicEvent {
            id: "event-1".to_string(),
            name: "US Core PCE Price Index".to_string(),
            country: "US".to_string(),
            importance: EventImportance::High,
            scheduled_at: now + 86_400_000,
            actual: None,
            forecast: Some(0.3),
            previous: Some(0.4),
            unit: "%".to_string(),
        },
        EconomicEvent {
            id: "event-2".to_string(),
            name: "Euro Area CPI YoY".to_string(),
            country: "EU".to_string(),
            importance: EventImportance::High,
            scheduled_at: now + 54_000_000,
            actual: None,
            forecast: Some(2.4),
            previous: Some(2.6),
            unit: "%".to_string(),
        },
        EconomicEvent {
            id: "event-3".to_string(),
            name: "US Initial Jobless Claims".to_string(),
            country: "US".to_string(),
            importance: EventImportance::Medium,
            scheduled_at: now + 32_400_000,
            actual: None,
            forecast: Some(218.0),
            previous: Some(214.0),
            unit: "K".to_string(),
        },
    ]
}

fn seed_indicators() -> Vec<MacroIndicator> {
    let now = Utc::now().timestamp_millis();
    vec![
        MacroIndicator {
            id: "us-cpi".to_string(),
            name: "US CPI YoY".to_string(),
            value: 3.1,
            previous_value: 3.3,
            change: -0.2,
            unit: "%".to_string(),
            updated_at: now,
        },
        MacroIndicator {
            id: "us-core-pce".to_string(),
            name: "US Core PCE YoY".to_string(),
            value: 2.8,
            previous_value: 2.9,
            change: -0.1,
            unit: "%".to_string(),
            updated_at: now,
        },
        MacroIndicator {
            id: "us-unemployment".to_string(),
            name: "US Unemployment".to_string(),
            value: 4.0,
            previous_value: 3.9,
            change: 0.1,
            unit: "%".to_string(),
            updated_at: now,
        },
        MacroIndicator {
            id: "fed-funds".to_string(),
            name: "Fed Funds".to_string(),
            value: 5.25,
            previous_value: 5.25,
            change: 0.0,
            unit: "%".to_string(),
            updated_at: now,
        },
    ]
}

fn analyze_symbol_context(
    quote: &Quote,
    interval: Interval,
    bars: &[OhlcBar],
    news: &[NewsItem],
) -> SymbolAnalysis {
    let closes = bars.iter().map(|bar| bar.close).collect::<Vec<_>>();
    let last_close = closes.last().copied().unwrap_or(quote.price);
    let sma20 = simple_moving_average(&closes, 20).unwrap_or(last_close);
    let sma50 = simple_moving_average(&closes, 50).unwrap_or(sma20);
    let rsi14 = compute_rsi(&closes, 14).unwrap_or(50.0);
    let (macd_line, signal_line, macd_histogram) = compute_macd(&closes).unwrap_or((0.0, 0.0, 0.0));
    let (_bb_middle, bb_upper, bb_lower) = compute_bollinger(&closes, 20, 2.0).unwrap_or((
        sma20,
        last_close * 1.02,
        last_close * 0.98,
    ));
    let band_position = if (bb_upper - bb_lower).abs() > f64::EPSILON {
        ((last_close - bb_lower) / (bb_upper - bb_lower)).clamp(-0.25, 1.25)
    } else {
        0.5
    };
    let (breakout_high, breakdown_low) = prior_range_levels(bars, 20);
    let (recent_support, recent_resistance) = recent_range_levels(bars, 10);
    let (news_bias, news_detail, headline_count, news_score) = summarize_news_bias(news);

    let (trend_state, trend_score, trend_detail) = classify_trend(last_close, sma20, sma50);
    let (rsi_state, rsi_score, rsi_detail) = classify_rsi(rsi14);
    let (macd_state, macd_score, macd_detail) =
        classify_macd(macd_line, signal_line, macd_histogram);
    let (band_state, band_score, band_detail) =
        classify_band_position(band_position, bb_upper, bb_lower);
    let (breakout_state, breakout_score, breakout_detail) =
        classify_breakout(last_close, breakout_high, breakdown_low);

    let technical_score =
        trend_score + rsi_score + macd_score + band_score + breakout_score + news_score;
    let bias = match technical_score {
        score if score >= 3 => AnalysisBias::Bullish,
        score if score <= -3 => AnalysisBias::Bearish,
        _ => AnalysisBias::Neutral,
    };

    let setup = determine_setup(
        bias,
        last_close,
        sma20,
        bb_upper,
        bb_lower,
        breakout_high,
        breakdown_low,
        macd_histogram,
    );
    let confidence = compute_confidence(technical_score);

    let support = Some(round(recent_support.unwrap_or(sma20.min(sma50))));
    let resistance = Some(round(
        recent_resistance
            .or(breakout_high)
            .unwrap_or(last_close.max(bb_upper)),
    ));
    let invalidation = match bias {
        AnalysisBias::Bullish => Some(round(recent_support.unwrap_or(sma50.min(sma20)))),
        AnalysisBias::Bearish => Some(round(recent_resistance.unwrap_or(sma20.max(sma50)))),
        AnalysisBias::Neutral => None,
    };

    let signals = vec![
        AnalysisSignal {
            key: "trend_stack".to_string(),
            label: "Trend stack".to_string(),
            state: trend_state,
            value_label: format!(
                "{} vs 20DMA {} / 50DMA {}",
                format_number(last_close),
                format_number(sma20),
                format_number(sma50)
            ),
            detail: trend_detail,
        },
        AnalysisSignal {
            key: "rsi_14".to_string(),
            label: "RSI (14)".to_string(),
            state: rsi_state,
            value_label: format!("{rsi14:.1}"),
            detail: rsi_detail,
        },
        AnalysisSignal {
            key: "macd".to_string(),
            label: "MACD".to_string(),
            state: macd_state,
            value_label: format!(
                "Line {} / Signal {} / Hist {}",
                format_number(macd_line),
                format_number(signal_line),
                format_number(macd_histogram)
            ),
            detail: macd_detail,
        },
        AnalysisSignal {
            key: "bollinger".to_string(),
            label: "Bollinger".to_string(),
            state: band_state,
            value_label: format!(
                "{}% band position",
                round((band_position * 100.0).clamp(0.0, 100.0))
            ),
            detail: band_detail,
        },
        AnalysisSignal {
            key: "range_levels".to_string(),
            label: "20-bar range".to_string(),
            state: breakout_state,
            value_label: format!(
                "H {} / L {}",
                breakout_high
                    .map(format_number)
                    .unwrap_or_else(|| "n/a".to_string()),
                breakdown_low
                    .map(format_number)
                    .unwrap_or_else(|| "n/a".to_string())
            ),
            detail: breakout_detail,
        },
        AnalysisSignal {
            key: "headlines".to_string(),
            label: "Headlines".to_string(),
            state: news_bias,
            value_label: format!("{headline_count} headlines"),
            detail: news_detail,
        },
    ];

    SymbolAnalysis {
        symbol: quote.symbol.clone(),
        interval,
        generated_at: Utc::now().timestamp_millis(),
        bias,
        news_bias,
        setup,
        confidence,
        summary: build_summary(bias, setup, interval, &signals),
        risk_summary: build_risk_summary(bias, support, resistance, invalidation),
        headline_count,
        signals,
        levels: AnalysisLevels {
            support,
            resistance,
            invalidation,
        },
    }
}

fn reference_close(bars: &[OhlcBar], periods_back: usize) -> f64 {
    let index = bars.len().saturating_sub(periods_back + 1);
    bars.get(index)
        .map(|bar| bar.close)
        .unwrap_or_else(|| bars[0].close)
}

fn ytd_close(bars: &[OhlcBar]) -> f64 {
    let jan_first = Utc
        .with_ymd_and_hms(Utc::now().year(), 1, 1, 0, 0, 0)
        .single()
        .map(|dt| dt.timestamp())
        .unwrap_or_default();
    bars.iter()
        .find(|bar| bar.time >= jan_first)
        .map(|bar| bar.close)
        .unwrap_or_else(|| bars.first().map(|bar| bar.close).unwrap_or(0.0))
}

fn percentage_change(current: f64, reference: f64) -> f64 {
    if reference.abs() <= f64::EPSILON {
        return 0.0;
    }
    round(((current - reference) / reference) * 100.0)
}

fn simple_moving_average(values: &[f64], period: usize) -> Option<f64> {
    if values.len() < period {
        return None;
    }

    let window = &values[values.len() - period..];
    Some(window.iter().sum::<f64>() / period as f64)
}

fn exponential_moving_average_series(values: &[f64], period: usize) -> Vec<f64> {
    let Some((&first, rest)) = values.split_first() else {
        return Vec::new();
    };

    let multiplier = 2.0 / (period as f64 + 1.0);
    let mut ema = first;
    let mut series = Vec::with_capacity(values.len());
    series.push(ema);

    for value in rest {
        ema = (*value * multiplier) + (ema * (1.0 - multiplier));
        series.push(ema);
    }

    series
}

fn compute_macd(values: &[f64]) -> Option<(f64, f64, f64)> {
    if values.len() < 26 {
        return None;
    }

    let ema12 = exponential_moving_average_series(values, 12);
    let ema26 = exponential_moving_average_series(values, 26);
    let macd_series = ema12
        .iter()
        .zip(ema26.iter())
        .map(|(fast, slow)| fast - slow)
        .collect::<Vec<_>>();
    let signal_series = exponential_moving_average_series(&macd_series, 9);
    let macd = *macd_series.last()?;
    let signal = *signal_series.last()?;
    Some((macd, signal, macd - signal))
}

fn compute_rsi(values: &[f64], period: usize) -> Option<f64> {
    if values.len() <= period {
        return None;
    }

    let window = &values[values.len() - (period + 1)..];
    let mut gains = 0.0;
    let mut losses = 0.0;

    for pair in window.windows(2) {
        let delta = pair[1] - pair[0];
        if delta >= 0.0 {
            gains += delta;
        } else {
            losses += delta.abs();
        }
    }

    if losses.abs() <= f64::EPSILON {
        return Some(100.0);
    }

    let average_gain = gains / period as f64;
    let average_loss = losses / period as f64;
    let rs = average_gain / average_loss;
    Some(100.0 - (100.0 / (1.0 + rs)))
}

fn compute_bollinger(values: &[f64], period: usize, deviations: f64) -> Option<(f64, f64, f64)> {
    if values.len() < period {
        return None;
    }

    let window = &values[values.len() - period..];
    let mean = window.iter().sum::<f64>() / period as f64;
    let variance = window
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / period as f64;
    let standard_deviation = variance.sqrt();
    Some((
        mean,
        mean + (standard_deviation * deviations),
        mean - (standard_deviation * deviations),
    ))
}

fn prior_range_levels(bars: &[OhlcBar], lookback: usize) -> (Option<f64>, Option<f64>) {
    if bars.len() < 2 {
        return (None, None);
    }

    let end = bars.len() - 1;
    let start = end.saturating_sub(lookback);
    let window = &bars[start..end];
    (
        window.iter().map(|bar| bar.high).reduce(f64::max),
        window.iter().map(|bar| bar.low).reduce(f64::min),
    )
}

fn recent_range_levels(bars: &[OhlcBar], lookback: usize) -> (Option<f64>, Option<f64>) {
    if bars.is_empty() {
        return (None, None);
    }

    let start = bars.len().saturating_sub(lookback);
    let window = &bars[start..];
    (
        window.iter().map(|bar| bar.low).reduce(f64::min),
        window.iter().map(|bar| bar.high).reduce(f64::max),
    )
}

fn classify_trend(last_close: f64, sma20: f64, sma50: f64) -> (AnalysisBias, i32, String) {
    if last_close > sma20 && sma20 > sma50 {
        (
            AnalysisBias::Bullish,
            2,
            "Price is trading above both moving averages with the short trend leading the long trend.".to_string(),
        )
    } else if last_close < sma20 && sma20 < sma50 {
        (
            AnalysisBias::Bearish,
            -2,
            "Price is below both moving averages and the short trend remains weaker than the long trend.".to_string(),
        )
    } else if last_close > sma20 {
        (
            AnalysisBias::Bullish,
            1,
            "Price reclaimed the 20-day average, but the longer trend stack is still incomplete."
                .to_string(),
        )
    } else if last_close < sma20 {
        (
            AnalysisBias::Bearish,
            -1,
            "Price is below the 20-day average, which keeps short-term pressure in control."
                .to_string(),
        )
    } else {
        (
            AnalysisBias::Neutral,
            0,
            "Trend signals are compressed around the moving averages.".to_string(),
        )
    }
}

fn classify_rsi(rsi: f64) -> (AnalysisBias, i32, String) {
    if (60.0..=75.0).contains(&rsi) {
        (
            AnalysisBias::Bullish,
            1,
            "Momentum is constructive without being fully stretched.".to_string(),
        )
    } else if rsi > 75.0 {
        (
            AnalysisBias::Bullish,
            0,
            "Momentum is strong, but the move is extended enough to watch for cooling.".to_string(),
        )
    } else if (25.0..=40.0).contains(&rsi) {
        (
            AnalysisBias::Bearish,
            -1,
            "Momentum remains weak and has not yet recovered into a healthier range.".to_string(),
        )
    } else if rsi < 25.0 {
        (
            AnalysisBias::Neutral,
            0,
            "RSI is washed out, which favors mean reversion more than fresh trend confirmation."
                .to_string(),
        )
    } else {
        (
            AnalysisBias::Neutral,
            0,
            "RSI is in a balanced range and does not add a strong directional edge.".to_string(),
        )
    }
}

fn classify_macd(macd: f64, signal: f64, histogram: f64) -> (AnalysisBias, i32, String) {
    if macd > signal && histogram > 0.0 {
        (
            AnalysisBias::Bullish,
            1,
            "MACD is above its signal line and momentum is still accelerating upward.".to_string(),
        )
    } else if macd < signal && histogram < 0.0 {
        (
            AnalysisBias::Bearish,
            -1,
            "MACD remains below its signal line, which keeps downside momentum active.".to_string(),
        )
    } else {
        (
            AnalysisBias::Neutral,
            0,
            "MACD is flattening and does not currently confirm the move.".to_string(),
        )
    }
}

fn classify_band_position(
    band_position: f64,
    upper_band: f64,
    lower_band: f64,
) -> (AnalysisBias, i32, String) {
    if band_position >= 1.0 {
        (
            AnalysisBias::Bullish,
            0,
            format!(
                "Price is pressing outside the upper band ({}) and may need consolidation before the next leg.",
                format_number(upper_band)
            ),
        )
    } else if band_position <= 0.0 {
        (
            AnalysisBias::Bearish,
            0,
            format!(
                "Price is pressing below the lower band ({}) and is stretched away from the mean.",
                format_number(lower_band)
            ),
        )
    } else if band_position >= 0.65 {
        (
            AnalysisBias::Bullish,
            1,
            "Price is holding the upper half of its Bollinger range, which supports trend persistence.".to_string(),
        )
    } else if band_position <= 0.35 {
        (
            AnalysisBias::Bearish,
            -1,
            "Price is stuck in the lower half of its Bollinger range, which keeps sellers in control.".to_string(),
        )
    } else {
        (
            AnalysisBias::Neutral,
            0,
            "Price is near the middle of its Bollinger envelope and does not show range expansion yet.".to_string(),
        )
    }
}

fn classify_breakout(
    last_close: f64,
    breakout_high: Option<f64>,
    breakdown_low: Option<f64>,
) -> (AnalysisBias, i32, String) {
    if let Some(level) = breakout_high
        && last_close >= level * 0.995
    {
        return (
            AnalysisBias::Bullish,
            1,
            format!(
                "Price is challenging the recent breakout level near {}.",
                format_number(level)
            ),
        );
    }

    if let Some(level) = breakdown_low
        && last_close <= level * 1.005
    {
        return (
            AnalysisBias::Bearish,
            -1,
            format!(
                "Price is testing the lower edge of the recent range near {}.",
                format_number(level)
            ),
        );
    }

    (
        AnalysisBias::Neutral,
        0,
        "Price is trading inside its recent range rather than at a decisive expansion point."
            .to_string(),
    )
}

fn summarize_news_bias(news: &[NewsItem]) -> (AnalysisBias, String, usize, i32) {
    let headline_count = news.len();
    let positives = news
        .iter()
        .filter(|item| item.sentiment == NewsSentiment::Positive)
        .count();
    let negatives = news
        .iter()
        .filter(|item| item.sentiment == NewsSentiment::Negative)
        .count();

    if headline_count == 0 {
        return (
            AnalysisBias::Neutral,
            "No related headlines are present in the current feed, so the read is purely technical.".to_string(),
            0,
            0,
        );
    }

    if positives > negatives {
        (
            AnalysisBias::Bullish,
            format!(
                "{positives} positive vs {negatives} negative headlines tilt the tape slightly constructive."
            ),
            headline_count,
            1,
        )
    } else if negatives > positives {
        (
            AnalysisBias::Bearish,
            format!(
                "{negatives} negative vs {positives} positive headlines keep sentiment cautious."
            ),
            headline_count,
            -1,
        )
    } else {
        (
            AnalysisBias::Neutral,
            "Headline sentiment is balanced and does not add a strong directional lean."
                .to_string(),
            headline_count,
            0,
        )
    }
}

fn determine_setup(
    bias: AnalysisBias,
    last_close: f64,
    sma20: f64,
    upper_band: f64,
    lower_band: f64,
    breakout_high: Option<f64>,
    breakdown_low: Option<f64>,
    macd_histogram: f64,
) -> AnalysisSetup {
    if matches!(bias, AnalysisBias::Bullish)
        && breakout_high.is_some_and(|level| last_close >= level * 0.995)
    {
        AnalysisSetup::Breakout
    } else if matches!(bias, AnalysisBias::Bearish)
        && breakdown_low.is_some_and(|level| last_close <= level * 1.005)
    {
        AnalysisSetup::Breakdown
    } else if matches!(bias, AnalysisBias::Bullish)
        && ((last_close - sma20).abs() / sma20.max(1.0)) <= 0.02
    {
        AnalysisSetup::Pullback
    } else if matches!(bias, AnalysisBias::Neutral)
        && (last_close >= upper_band || last_close <= lower_band)
    {
        AnalysisSetup::MeanReversion
    } else if !matches!(bias, AnalysisBias::Neutral) && macd_histogram.abs() > f64::EPSILON {
        AnalysisSetup::TrendContinuation
    } else if ((upper_band - lower_band) / sma20.max(1.0)) < 0.05 {
        AnalysisSetup::Range
    } else {
        AnalysisSetup::NoSetup
    }
}

fn compute_confidence(score: i32) -> u8 {
    if score == 0 {
        return 35;
    }

    let normalized = (score.abs() as f64 / 7.0).clamp(0.0, 1.0);
    (30.0 + (normalized * 65.0)).round() as u8
}

fn build_summary(
    bias: AnalysisBias,
    setup: AnalysisSetup,
    interval: Interval,
    signals: &[AnalysisSignal],
) -> String {
    let trend = signals
        .iter()
        .find(|signal| signal.key == "trend_stack")
        .map(|signal| signal.detail.as_str())
        .unwrap_or("Trend data is limited.");
    let macd = signals
        .iter()
        .find(|signal| signal.key == "macd")
        .map(|signal| signal.detail.as_str())
        .unwrap_or("Momentum confirmation is limited.");
    let headlines = signals
        .iter()
        .find(|signal| signal.key == "headlines")
        .map(|signal| signal.detail.as_str())
        .unwrap_or("Headline context is unavailable.");

    format!(
        "{} {} bias on the {} timeframe. {} {} {}",
        bias_label(bias),
        setup_label(setup),
        interval_label(interval),
        trend,
        macd,
        headlines
    )
}

fn build_risk_summary(
    bias: AnalysisBias,
    support: Option<f64>,
    resistance: Option<f64>,
    invalidation: Option<f64>,
) -> String {
    match bias {
        AnalysisBias::Bullish => format!(
            "Support is clustered near {}. Bullish invalidation sits below {}. The next obvious resistance is {}.",
            support
                .map(format_number)
                .unwrap_or_else(|| "n/a".to_string()),
            invalidation
                .map(format_number)
                .unwrap_or_else(|| "n/a".to_string()),
            resistance
                .map(format_number)
                .unwrap_or_else(|| "n/a".to_string())
        ),
        AnalysisBias::Bearish => format!(
            "Resistance is clustered near {}. Bearish invalidation sits above {}. The next downside level is {}.",
            resistance
                .map(format_number)
                .unwrap_or_else(|| "n/a".to_string()),
            invalidation
                .map(format_number)
                .unwrap_or_else(|| "n/a".to_string()),
            support
                .map(format_number)
                .unwrap_or_else(|| "n/a".to_string())
        ),
        AnalysisBias::Neutral => format!(
            "Signals are mixed. Watch support near {} and resistance near {} before leaning harder in either direction.",
            support
                .map(format_number)
                .unwrap_or_else(|| "n/a".to_string()),
            resistance
                .map(format_number)
                .unwrap_or_else(|| "n/a".to_string())
        ),
    }
}

fn bias_label(bias: AnalysisBias) -> &'static str {
    match bias {
        AnalysisBias::Bullish => "Bullish",
        AnalysisBias::Bearish => "Bearish",
        AnalysisBias::Neutral => "Neutral",
    }
}

fn setup_label(setup: AnalysisSetup) -> &'static str {
    match setup {
        AnalysisSetup::Breakout => "breakout",
        AnalysisSetup::Breakdown => "breakdown",
        AnalysisSetup::Pullback => "pullback",
        AnalysisSetup::MeanReversion => "mean-reversion",
        AnalysisSetup::TrendContinuation => "trend-continuation",
        AnalysisSetup::Range => "range",
        AnalysisSetup::NoSetup => "no-setup",
    }
}

fn interval_label(interval: Interval) -> &'static str {
    match interval {
        Interval::M1 => "1m",
        Interval::M5 => "5m",
        Interval::M15 => "15m",
        Interval::H1 => "1h",
        Interval::H4 => "4h",
        Interval::D1 => "1D",
        Interval::W1 => "1W",
        Interval::M1Calendar => "1M",
    }
}

fn format_number(value: f64) -> String {
    format!("{:.2}", round(value))
}

fn parse_number(value: &str) -> Option<f64> {
    let normalized = value.replace('%', "").replace(',', "").trim().to_string();
    normalized.parse::<f64>().ok()
}

fn parse_integer(value: &str) -> Option<i64> {
    let normalized = value.replace(',', "").trim().to_string();
    normalized.parse::<i64>().ok()
}

fn parse_datetime_seconds(value: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(value)
        .map(|dt| dt.timestamp())
        .or_else(|_| {
            chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S")
                .map(|dt| dt.and_utc().timestamp())
        })
        .or_else(|_| {
            chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S")
                .map(|dt| dt.and_utc().timestamp())
        })
        .ok()
}

fn parse_datetime_millis(value: &str) -> Option<i64> {
    parse_datetime_seconds(value).map(|timestamp| timestamp * 1000)
}

fn importance_from_level(level: u8) -> EventImportance {
    match level {
        3 => EventImportance::High,
        2 => EventImportance::Medium,
        _ => EventImportance::Low,
    }
}

fn country_to_iso(country: &str) -> String {
    match country {
        "United States" => "US".to_string(),
        "Euro Area" => "EU".to_string(),
        "United Kingdom" => "GB".to_string(),
        "Japan" => "JP".to_string(),
        _ => country.chars().take(2).collect::<String>().to_uppercase(),
    }
}

fn round(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_bars(start: f64, step: f64, count: usize) -> Vec<OhlcBar> {
        (0..count)
            .map(|index| {
                let open = start + (step * index as f64);
                let close = open + (step * 0.8);
                OhlcBar {
                    time: 1_700_000_000 + index as i64 * 86_400,
                    open,
                    high: open.max(close) + 0.6,
                    low: open.min(close) - 0.6,
                    close,
                    volume: 1_000_000 + index as i64 * 1_000,
                }
            })
            .collect()
    }

    fn build_quote(symbol: &str, price: f64) -> Quote {
        Quote {
            symbol: symbol.to_string(),
            name: format!("{symbol} Corp"),
            asset_class: AssetClass::Equity,
            price,
            previous_close: price - 1.0,
            open: price - 0.5,
            high: price + 1.0,
            low: price - 1.5,
            change: 1.0,
            change_pct: 1.0,
            volume: 1_500_000,
            market_cap: Some(10_000_000_000.0),
            timestamp: 1_700_000_000_000,
        }
    }

    fn build_news(symbol: &str, sentiment: NewsSentiment) -> Vec<NewsItem> {
        vec![NewsItem {
            id: "headline-1".to_string(),
            headline: "Synthetic headline".to_string(),
            summary: "Synthetic summary".to_string(),
            source: "Test Wire".to_string(),
            url: "https://example.com".to_string(),
            symbols: vec![symbol.to_string()],
            category: NewsCategory::Analysis,
            sentiment,
            published_at: 1_700_000_000_000,
        }]
    }

    #[test]
    fn bullish_trend_produces_bullish_analysis() {
        let bars = build_bars(100.0, 1.2, 90);
        let quote = build_quote("TEST", bars.last().map(|bar| bar.close).unwrap_or(100.0));
        let analysis = analyze_symbol_context(
            &quote,
            Interval::D1,
            &bars,
            &build_news("TEST", NewsSentiment::Positive),
        );

        assert_eq!(analysis.bias, AnalysisBias::Bullish);
        assert!(analysis.confidence >= 60);
        assert!(matches!(
            analysis.setup,
            AnalysisSetup::Breakout | AnalysisSetup::TrendContinuation | AnalysisSetup::Pullback
        ));
    }

    #[test]
    fn bearish_trend_produces_bearish_analysis() {
        let bars = build_bars(200.0, -1.1, 90);
        let quote = build_quote("TEST", bars.last().map(|bar| bar.close).unwrap_or(100.0));
        let analysis = analyze_symbol_context(
            &quote,
            Interval::D1,
            &bars,
            &build_news("TEST", NewsSentiment::Negative),
        );

        assert_eq!(analysis.bias, AnalysisBias::Bearish);
        assert!(analysis.confidence >= 60);
        assert!(
            analysis
                .signals
                .iter()
                .any(|signal| signal.key == "headlines" && signal.state == AnalysisBias::Bearish)
        );
    }
}
