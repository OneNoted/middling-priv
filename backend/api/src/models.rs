use std::collections::BTreeMap;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Clone, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ApiMeta {
    pub timestamp: i64,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub total_count: Option<u32>,
}

impl ApiMeta {
    pub fn now() -> Self {
        Self {
            timestamp: Utc::now().timestamp_millis(),
            page: None,
            page_size: None,
            total_count: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ErrorEnvelope {
    pub error: ErrorBody,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
}

#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq, Hash, PartialOrd, Ord,
)]
#[serde(rename_all = "lowercase")]
pub enum AssetClass {
    Equity,
    Crypto,
    Forex,
    Commodity,
    Index,
}

impl AssetClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Equity => "equity",
            Self::Crypto => "crypto",
            Self::Forex => "forex",
            Self::Commodity => "commodity",
            Self::Index => "index",
        }
    }

    pub fn matches_query(self, query: &str) -> bool {
        self.as_str().eq_ignore_ascii_case(query)
    }
}

#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq, Hash, PartialOrd, Ord,
)]
pub enum Interval {
    #[serde(rename = "1m")]
    M1,
    #[serde(rename = "5m")]
    M5,
    #[serde(rename = "15m")]
    M15,
    #[serde(rename = "1h")]
    H1,
    #[serde(rename = "4h")]
    H4,
    #[serde(rename = "1D")]
    D1,
    #[serde(rename = "1W")]
    W1,
    #[serde(rename = "1M")]
    M1Calendar,
}

impl Default for Interval {
    fn default() -> Self {
        Self::D1
    }
}

impl Interval {
    pub fn seconds(self) -> i64 {
        match self {
            Self::M1 => 60,
            Self::M5 => 300,
            Self::M15 => 900,
            Self::H1 => 3_600,
            Self::H4 => 14_400,
            Self::D1 => 86_400,
            Self::W1 => 604_800,
            Self::M1Calendar => 2_592_000,
        }
    }

    pub fn twelve_data_value(self) -> &'static str {
        match self {
            Self::M1 => "1min",
            Self::M5 => "5min",
            Self::M15 => "15min",
            Self::H1 => "1h",
            Self::H4 => "4h",
            Self::D1 => "1day",
            Self::W1 => "1week",
            Self::M1Calendar => "1month",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Quote {
    pub symbol: String,
    pub name: String,
    pub asset_class: AssetClass,
    pub price: f64,
    pub previous_close: f64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub change: f64,
    pub change_pct: f64,
    pub volume: i64,
    pub market_cap: Option<f64>,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct OhlcBar {
    pub time: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SymbolInfo {
    pub symbol: String,
    pub name: String,
    pub asset_class: AssetClass,
    pub exchange: String,
    pub sector: Option<String>,
    pub industry: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Mover {
    pub symbol: String,
    pub name: String,
    pub price: f64,
    pub change_pct: f64,
    pub volume: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Tick {
    #[schema(value_type = String, example = "tick")]
    pub r#type: String,
    pub symbol: String,
    pub price: f64,
    pub change: f64,
    pub change_pct: f64,
    pub volume: i64,
    pub timestamp: i64,
}

#[derive(
    Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq, Hash, PartialOrd, Ord,
)]
pub enum ReturnPeriod {
    #[serde(rename = "1D")]
    D1,
    #[serde(rename = "1W")]
    W1,
    #[serde(rename = "1M")]
    M1,
    #[serde(rename = "3M")]
    M3,
    #[serde(rename = "YTD")]
    Ytd,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SymbolPerformance {
    pub symbol: String,
    pub name: String,
    pub asset_class: AssetClass,
    pub price: f64,
    pub returns: BTreeMap<ReturnPeriod, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MarketBreadth {
    pub advancers: u32,
    pub decliners: u32,
    pub unchanged: u32,
    pub new_highs: u32,
    pub new_lows: u32,
    pub put_call_ratio: f64,
    pub advance_decline_ratio: f64,
    pub breadth_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Watchlist {
    pub id: String,
    pub name: String,
    pub symbols: Vec<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct CreateWatchlistRequest {
    pub name: String,
    #[serde(default)]
    pub symbols: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct UpdateWatchlistRequest {
    pub name: Option<String>,
    pub symbols: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, ToSchema)]
pub struct AddSymbolRequest {
    pub symbol: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum NewsCategory {
    Earnings,
    Macro,
    Crypto,
    Forex,
    General,
    Analysis,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum NewsSentiment {
    Positive,
    Negative,
    Neutral,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NewsItem {
    pub id: String,
    pub headline: String,
    pub summary: String,
    pub source: String,
    pub url: String,
    pub symbols: Vec<String>,
    pub category: NewsCategory,
    pub sentiment: NewsSentiment,
    pub published_at: i64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AnalysisBias {
    Bullish,
    Bearish,
    Neutral,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisSetup {
    Breakout,
    Breakdown,
    Pullback,
    MeanReversion,
    TrendContinuation,
    Range,
    NoSetup,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisSignal {
    pub key: String,
    pub label: String,
    pub state: AnalysisBias,
    pub value_label: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisLevels {
    pub support: Option<f64>,
    pub resistance: Option<f64>,
    pub invalidation: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SymbolAnalysis {
    pub symbol: String,
    pub interval: Interval,
    pub generated_at: i64,
    pub bias: AnalysisBias,
    pub news_bias: AnalysisBias,
    pub setup: AnalysisSetup,
    pub confidence: u8,
    pub summary: String,
    pub risk_summary: String,
    pub headline_count: usize,
    pub signals: Vec<AnalysisSignal>,
    pub levels: AnalysisLevels,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EventImportance {
    Low,
    Medium,
    High,
}

impl EventImportance {
    pub fn rank(self) -> u8 {
        match self {
            Self::Low => 1,
            Self::Medium => 2,
            Self::High => 3,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EconomicEvent {
    pub id: String,
    pub name: String,
    pub country: String,
    pub importance: EventImportance,
    pub scheduled_at: i64,
    pub actual: Option<f64>,
    pub forecast: Option<f64>,
    pub previous: Option<f64>,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct MacroIndicator {
    pub id: String,
    pub name: String,
    pub value: f64,
    pub previous_value: f64,
    pub change: f64,
    pub unit: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SectorPerformance {
    pub sector: String,
    pub change_pct: f64,
    pub market_cap: f64,
    pub volume: i64,
    pub top_gainer: SectorMover,
    pub top_loser: SectorMover,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SectorMover {
    pub symbol: String,
    pub change_pct: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapNode {
    pub symbol: String,
    pub name: String,
    pub sector: String,
    pub industry: String,
    pub market_cap: f64,
    pub change_pct: f64,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub storage: String,
    pub market_data: String,
    pub content: String,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct QuotesQuery {
    pub symbols: String,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct OhlcQuery {
    #[serde(default)]
    pub interval: Interval,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct SearchQuery {
    pub q: String,
    #[serde(rename = "type")]
    pub asset_type: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct MoversQuery {
    #[serde(default = "default_mover_type")]
    pub r#type: String,
    #[serde(default = "default_mover_count")]
    pub count: usize,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct PerformanceQuery {
    pub symbols: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct NewsQuery {
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    pub category: Option<NewsCategory>,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct CalendarQuery {
    pub importance: Option<EventImportance>,
}

#[derive(Debug, Deserialize, IntoParams, ToSchema)]
pub struct AnalysisQuery {
    #[serde(default)]
    pub interval: Interval,
    #[serde(default = "default_limit")]
    pub limit: usize,
}

fn default_limit() -> usize {
    200
}

fn default_mover_type() -> String {
    "gainers".to_string()
}

fn default_mover_count() -> usize {
    10
}

fn default_page() -> u32 {
    1
}

fn default_page_size() -> u32 {
    20
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct QuoteResponse {
    pub data: Quote,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct QuotesResponse {
    pub data: Vec<Quote>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct OhlcResponse {
    pub data: Vec<OhlcBar>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SearchResponse {
    pub data: Vec<SymbolInfo>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MoversResponse {
    pub data: Vec<Mover>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct PerformanceResponse {
    pub data: Vec<SymbolPerformance>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BreadthResponse {
    pub data: MarketBreadth,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct WatchlistsResponse {
    pub data: Vec<Watchlist>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct WatchlistResponse {
    pub data: Watchlist,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct NewsResponse {
    pub data: Vec<NewsItem>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SymbolAnalysisResponse {
    pub data: SymbolAnalysis,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct EconomicEventsResponse {
    pub data: Vec<EconomicEvent>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct MacroIndicatorsResponse {
    pub data: Vec<MacroIndicator>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct SectorPerformanceResponse {
    pub data: Vec<SectorPerformance>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct HeatmapResponse {
    pub data: Vec<HeatmapNode>,
    pub meta: ApiMeta,
}

// Country economy models

#[derive(Debug, Clone, Copy, Serialize, Deserialize, ToSchema, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum CountryTier {
    Primary,
    Secondary,
    Tertiary,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CountryProfile {
    pub code: String,
    pub name: String,
    pub flag: String,
    pub tier: CountryTier,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct CountryIndicator {
    pub id: String,
    pub country: String,
    pub category: String,
    pub name: String,
    pub value: f64,
    pub previous_value: f64,
    pub change: f64,
    pub unit: String,
    pub frequency: String,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct HistoryPoint {
    pub time: i64,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct IndicatorHistory {
    pub indicator_id: String,
    pub country: String,
    pub points: Vec<HistoryPoint>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CountriesResponse {
    pub data: Vec<CountryProfile>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct CountryIndicatorsResponse {
    pub data: Vec<CountryIndicator>,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct IndicatorHistoryResponse {
    pub data: IndicatorHistory,
    pub meta: ApiMeta,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct HealthEnvelope {
    pub data: HealthResponse,
    pub meta: ApiMeta,
}
