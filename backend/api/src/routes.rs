use std::{collections::HashSet, sync::Arc};

use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post, put},
};
use futures::StreamExt;
use serde::Deserialize;
use serde_json::json;
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use utoipa::OpenApi;

use crate::{
    config::Config,
    error::AppResult,
    models::{
        AddSymbolRequest, AnalysisQuery, ApiMeta, BreadthResponse, CalendarQuery,
        CountriesResponse, CountryIndicatorsResponse, CreateWatchlistRequest,
        EconomicEventsResponse, ErrorEnvelope, HealthEnvelope, HealthResponse, HeatmapResponse,
        IndicatorHistoryResponse, MacroIndicatorsResponse, MoversQuery, MoversResponse, NewsQuery,
        NewsResponse, OhlcQuery, OhlcResponse, PerformanceQuery, PerformanceResponse,
        QuoteResponse, QuotesQuery, QuotesResponse, SearchQuery, SearchResponse,
        SectorPerformanceResponse, SymbolAnalysisResponse, WatchlistResponse, WatchlistsResponse,
    },
    services::{AnalysisService, ContentService, EconomyService, MarketService},
    storage::Storage,
};

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub storage: Storage,
    pub market: Arc<MarketService>,
    pub content: Arc<ContentService>,
    pub economy: Arc<EconomyService>,
    pub analysis: Arc<AnalysisService>,
}

pub fn router(state: AppState) -> Router {
    let allowed_origins = if state.config.cors_allowed_origins.is_empty() {
        Any
    } else {
        Any
    };

    Router::new()
        .route("/health", get(healthz))
        .route("/healthz", get(healthz))
        .route("/readyz", get(readyz))
        .route("/api/v1/openapi.json", get(openapi_json))
        .route("/api/v1/market/quote/{symbol}", get(get_quote))
        .route("/api/v1/market/quotes", get(get_quotes))
        .route("/api/v1/market/ohlc/{symbol}", get(get_ohlc))
        .route("/api/v1/market/search", get(search_symbols))
        .route("/api/v1/market/movers", get(get_movers))
        .route("/api/v1/market/performance", get(get_performance))
        .route("/api/v1/market/breadth", get(get_breadth))
        .route("/api/v1/analysis/symbol/{symbol}", get(get_symbol_analysis))
        .route("/api/v1/news", get(get_news))
        .route("/api/v1/news/{symbol}", get(get_news_for_symbol))
        .route(
            "/api/v1/watchlists",
            get(list_watchlists).post(create_watchlist),
        )
        .route(
            "/api/v1/watchlists/{id}",
            put(update_watchlist).delete(delete_watchlist),
        )
        .route("/api/v1/watchlists/{id}/symbols", post(add_symbol))
        .route(
            "/api/v1/watchlists/{id}/symbols/{symbol}",
            delete(remove_symbol),
        )
        .route("/api/v1/economic/calendar", get(get_calendar))
        .route("/api/v1/economic/indicators", get(get_indicators))
        .route("/api/v1/sectors/performance", get(get_sector_performance))
        .route("/api/v1/sectors/heatmap", get(get_heatmap))
        .route("/api/v1/economy/countries", get(get_economy_countries))
        .route(
            "/api/v1/economy/indicators/{country}",
            get(get_economy_indicators),
        )
        .route(
            "/api/v1/economy/indicators/{country}/{indicator_id}/history",
            get(get_economy_history),
        )
        .route("/ws/v1/prices", get(prices_ws))
        .layer(
            CorsLayer::new()
                .allow_origin(allowed_origins)
                .allow_methods(Any)
                .allow_headers(Any),
        )
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[derive(OpenApi)]
#[openapi(
    paths(
        healthz,
        readyz,
        openapi_json,
        get_quote,
        get_quotes,
        get_ohlc,
        search_symbols,
        get_movers,
        get_performance,
        get_breadth,
        get_symbol_analysis,
        get_news,
        get_news_for_symbol,
        list_watchlists,
        create_watchlist,
        update_watchlist,
        delete_watchlist,
        add_symbol,
        remove_symbol,
        get_calendar,
        get_indicators,
        get_sector_performance,
        get_heatmap,
        get_economy_countries,
        get_economy_indicators,
        get_economy_history
    ),
    components(
        schemas(
            crate::models::ApiMeta,
            crate::models::AssetClass,
            crate::models::Interval,
            crate::models::Quote,
            crate::models::OhlcBar,
            crate::models::SymbolInfo,
            crate::models::Mover,
            crate::models::ReturnPeriod,
            crate::models::SymbolPerformance,
            crate::models::MarketBreadth,
            crate::models::AnalysisBias,
            crate::models::AnalysisSetup,
            crate::models::AnalysisSignal,
            crate::models::AnalysisLevels,
            crate::models::SymbolAnalysis,
            crate::models::Watchlist,
            crate::models::CreateWatchlistRequest,
            crate::models::UpdateWatchlistRequest,
            crate::models::AddSymbolRequest,
            crate::models::NewsCategory,
            crate::models::NewsSentiment,
            crate::models::NewsItem,
            crate::models::EventImportance,
            crate::models::EconomicEvent,
            crate::models::MacroIndicator,
            crate::models::SectorMover,
            crate::models::SectorPerformance,
            crate::models::HeatmapNode,
            crate::models::HealthResponse,
            crate::models::ErrorEnvelope,
            crate::models::ErrorBody,
            crate::models::QuoteResponse,
            crate::models::QuotesResponse,
            crate::models::OhlcResponse,
            crate::models::SearchResponse,
            crate::models::MoversResponse,
            crate::models::PerformanceResponse,
            crate::models::BreadthResponse,
            crate::models::SymbolAnalysisResponse,
            crate::models::WatchlistsResponse,
            crate::models::WatchlistResponse,
            crate::models::NewsResponse,
            crate::models::EconomicEventsResponse,
            crate::models::MacroIndicatorsResponse,
            crate::models::SectorPerformanceResponse,
            crate::models::HeatmapResponse,
            crate::models::HealthEnvelope,
            crate::models::QuotesQuery,
            crate::models::OhlcQuery,
            crate::models::SearchQuery,
            crate::models::MoversQuery,
            crate::models::PerformanceQuery,
            crate::models::AnalysisQuery,
            crate::models::NewsQuery,
            crate::models::CalendarQuery,
            crate::models::CountryTier,
            crate::models::CountryProfile,
            crate::models::CountryIndicator,
            crate::models::HistoryPoint,
            crate::models::IndicatorHistory,
            crate::models::CountriesResponse,
            crate::models::CountryIndicatorsResponse,
            crate::models::IndicatorHistoryResponse
        )
    ),
    tags(
        (name = "health", description = "Service metadata"),
        (name = "market", description = "Market data endpoints"),
        (name = "analysis", description = "Deterministic market analysis endpoints"),
        (name = "watchlists", description = "Persistent watchlist endpoints"),
        (name = "content", description = "News and macro data"),
        (name = "sectors", description = "Sector and heatmap views"),
        (name = "economy", description = "Country economy statistics")
    )
)]
pub struct ApiDoc;

#[utoipa::path(
    get,
    path = "/healthz",
    responses(
        (status = 200, description = "Liveness check", body = HealthEnvelope),
        (status = 500, body = ErrorEnvelope)
    ),
    tag = "health"
)]
pub async fn healthz(State(state): State<AppState>) -> Json<HealthEnvelope> {
    Json(HealthEnvelope {
        data: HealthResponse {
            status: "ok".to_string(),
            storage: state.storage.mode().to_string(),
            market_data: state.market.mode().to_string(),
            content: state.content.mode().to_string(),
        },
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/readyz",
    responses(
        (status = 200, description = "Readiness check", body = HealthEnvelope),
        (status = 500, body = ErrorEnvelope)
    ),
    tag = "health"
)]
pub async fn readyz(State(state): State<AppState>) -> (StatusCode, Json<HealthEnvelope>) {
    let storage_mode = state.storage.mode().to_string();
    let status = HealthResponse {
        status: "ready".to_string(),
        storage: storage_mode.clone(),
        market_data: state.market.mode().to_string(),
        content: state.content.mode().to_string(),
    };

    let code = if storage_mode == "memory" && state.config.database_url.is_some() {
        StatusCode::OK
    } else {
        StatusCode::OK
    };

    (
        code,
        Json(HealthEnvelope {
            data: status,
            meta: ApiMeta::now(),
        }),
    )
}

#[utoipa::path(
    get,
    path = "/api/v1/openapi.json",
    responses((status = 200, description = "OpenAPI document")),
    tag = "health"
)]
pub async fn openapi_json() -> Json<serde_json::Value> {
    Json(json!(ApiDoc::openapi()))
}

#[utoipa::path(
    get,
    path = "/api/v1/market/quote/{symbol}",
    params(("symbol" = String, Path, description = "Instrument symbol")),
    responses(
        (status = 200, body = QuoteResponse),
        (status = 404, body = ErrorEnvelope)
    ),
    tag = "market"
)]
pub async fn get_quote(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> AppResult<Json<QuoteResponse>> {
    Ok(Json(QuoteResponse {
        data: state.market.get_quote(&symbol).await?,
        meta: ApiMeta::now(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/market/quotes",
    params(QuotesQuery),
    responses((status = 200, body = QuotesResponse)),
    tag = "market"
)]
pub async fn get_quotes(
    State(state): State<AppState>,
    Query(query): Query<QuotesQuery>,
) -> Json<QuotesResponse> {
    let symbols = query
        .symbols
        .split(',')
        .filter(|symbol| !symbol.is_empty())
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    Json(QuotesResponse {
        data: state.market.get_quotes(&symbols).await,
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/market/ohlc/{symbol}",
    params(("symbol" = String, Path, description = "Instrument symbol"), OhlcQuery),
    responses(
        (status = 200, body = OhlcResponse),
        (status = 404, body = ErrorEnvelope)
    ),
    tag = "market"
)]
pub async fn get_ohlc(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
    Query(query): Query<OhlcQuery>,
) -> AppResult<Json<OhlcResponse>> {
    Ok(Json(OhlcResponse {
        data: state
            .market
            .get_ohlc(&symbol, query.interval, query.limit)
            .await?,
        meta: ApiMeta::now(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/market/search",
    params(SearchQuery),
    responses((status = 200, body = SearchResponse)),
    tag = "market"
)]
pub async fn search_symbols(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Json<SearchResponse> {
    Json(SearchResponse {
        data: state
            .market
            .search(&query.q, query.asset_type.as_deref())
            .await,
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/market/movers",
    params(MoversQuery),
    responses((status = 200, body = MoversResponse)),
    tag = "market"
)]
pub async fn get_movers(
    State(state): State<AppState>,
    Query(query): Query<MoversQuery>,
) -> Json<MoversResponse> {
    Json(MoversResponse {
        data: state.market.movers(&query.r#type, query.count).await,
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/market/performance",
    params(PerformanceQuery),
    responses((status = 200, body = PerformanceResponse)),
    tag = "market"
)]
pub async fn get_performance(
    State(state): State<AppState>,
    Query(query): Query<PerformanceQuery>,
) -> Json<PerformanceResponse> {
    let symbols = query
        .symbols
        .as_deref()
        .unwrap_or_default()
        .split(',')
        .filter(|symbol| !symbol.is_empty())
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    Json(PerformanceResponse {
        data: state.market.performance(&symbols).await,
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/market/breadth",
    responses((status = 200, body = BreadthResponse)),
    tag = "market"
)]
pub async fn get_breadth(State(state): State<AppState>) -> Json<BreadthResponse> {
    Json(BreadthResponse {
        data: state.market.breadth().await,
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/analysis/symbol/{symbol}",
    params(("symbol" = String, Path, description = "Instrument symbol"), AnalysisQuery),
    responses(
        (status = 200, body = SymbolAnalysisResponse),
        (status = 404, body = ErrorEnvelope)
    ),
    tag = "analysis"
)]
pub async fn get_symbol_analysis(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
    Query(query): Query<AnalysisQuery>,
) -> AppResult<Json<SymbolAnalysisResponse>> {
    Ok(Json(SymbolAnalysisResponse {
        data: state
            .analysis
            .analyze_symbol(
                &state.market,
                &state.content,
                &symbol,
                query.interval,
                query.limit,
            )
            .await?,
        meta: ApiMeta::now(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/news",
    params(NewsQuery),
    responses((status = 200, body = NewsResponse)),
    tag = "content"
)]
pub async fn get_news(
    State(state): State<AppState>,
    Query(query): Query<NewsQuery>,
) -> Json<NewsResponse> {
    let mut meta = ApiMeta::now();
    meta.page = Some(query.page);
    meta.page_size = Some(query.page_size);
    Json(NewsResponse {
        data: state
            .content
            .news(query.page, query.page_size, query.category)
            .await,
        meta,
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/news/{symbol}",
    params(("symbol" = String, Path, description = "Instrument symbol")),
    responses((status = 200, body = NewsResponse)),
    tag = "content"
)]
pub async fn get_news_for_symbol(
    State(state): State<AppState>,
    Path(symbol): Path<String>,
) -> Json<NewsResponse> {
    Json(NewsResponse {
        data: state.content.news_for_symbol(&symbol).await,
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/watchlists",
    responses((status = 200, body = WatchlistsResponse)),
    tag = "watchlists"
)]
pub async fn list_watchlists(State(state): State<AppState>) -> AppResult<Json<WatchlistsResponse>> {
    Ok(Json(WatchlistsResponse {
        data: state.storage.list_watchlists().await?,
        meta: ApiMeta::now(),
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/watchlists",
    request_body = CreateWatchlistRequest,
    responses(
        (status = 201, body = WatchlistResponse),
        (status = 400, body = ErrorEnvelope)
    ),
    tag = "watchlists"
)]
pub async fn create_watchlist(
    State(state): State<AppState>,
    Json(body): Json<CreateWatchlistRequest>,
) -> AppResult<(StatusCode, Json<WatchlistResponse>)> {
    Ok((
        StatusCode::CREATED,
        Json(WatchlistResponse {
            data: state.storage.create_watchlist(body).await?,
            meta: ApiMeta::now(),
        }),
    ))
}

#[utoipa::path(
    put,
    path = "/api/v1/watchlists/{id}",
    params(("id" = String, Path, description = "Watchlist id")),
    request_body = crate::models::UpdateWatchlistRequest,
    responses(
        (status = 200, body = WatchlistResponse),
        (status = 404, body = ErrorEnvelope)
    ),
    tag = "watchlists"
)]
pub async fn update_watchlist(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<crate::models::UpdateWatchlistRequest>,
) -> AppResult<Json<WatchlistResponse>> {
    Ok(Json(WatchlistResponse {
        data: state.storage.update_watchlist(&id, body).await?,
        meta: ApiMeta::now(),
    }))
}

#[utoipa::path(
    delete,
    path = "/api/v1/watchlists/{id}",
    params(("id" = String, Path, description = "Watchlist id")),
    responses(
        (status = 204, description = "Watchlist deleted"),
        (status = 404, body = ErrorEnvelope)
    ),
    tag = "watchlists"
)]
pub async fn delete_watchlist(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<StatusCode> {
    state.storage.delete_watchlist(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    post,
    path = "/api/v1/watchlists/{id}/symbols",
    params(("id" = String, Path, description = "Watchlist id")),
    request_body = AddSymbolRequest,
    responses((status = 200, body = WatchlistResponse)),
    tag = "watchlists"
)]
pub async fn add_symbol(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<AddSymbolRequest>,
) -> AppResult<Json<WatchlistResponse>> {
    Ok(Json(WatchlistResponse {
        data: state.storage.add_symbol(&id, &body.symbol).await?,
        meta: ApiMeta::now(),
    }))
}

#[utoipa::path(
    delete,
    path = "/api/v1/watchlists/{id}/symbols/{symbol}",
    params(
        ("id" = String, Path, description = "Watchlist id"),
        ("symbol" = String, Path, description = "Instrument symbol")
    ),
    responses((status = 200, body = WatchlistResponse)),
    tag = "watchlists"
)]
pub async fn remove_symbol(
    State(state): State<AppState>,
    Path((id, symbol)): Path<(String, String)>,
) -> AppResult<Json<WatchlistResponse>> {
    Ok(Json(WatchlistResponse {
        data: state.storage.remove_symbol(&id, &symbol).await?,
        meta: ApiMeta::now(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/economic/calendar",
    params(CalendarQuery),
    responses((status = 200, body = EconomicEventsResponse)),
    tag = "content"
)]
pub async fn get_calendar(
    State(state): State<AppState>,
    Query(query): Query<CalendarQuery>,
) -> Json<EconomicEventsResponse> {
    Json(EconomicEventsResponse {
        data: state.content.economic_calendar(query.importance).await,
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/economic/indicators",
    responses((status = 200, body = MacroIndicatorsResponse)),
    tag = "content"
)]
pub async fn get_indicators(State(state): State<AppState>) -> Json<MacroIndicatorsResponse> {
    Json(MacroIndicatorsResponse {
        data: state.content.macro_indicators().await,
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/sectors/performance",
    responses((status = 200, body = SectorPerformanceResponse)),
    tag = "sectors"
)]
pub async fn get_sector_performance(
    State(state): State<AppState>,
) -> Json<SectorPerformanceResponse> {
    Json(SectorPerformanceResponse {
        data: state.market.sector_performance().await,
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/sectors/heatmap",
    responses((status = 200, body = HeatmapResponse)),
    tag = "sectors"
)]
pub async fn get_heatmap(State(state): State<AppState>) -> Json<HeatmapResponse> {
    Json(HeatmapResponse {
        data: state.market.heatmap().await,
        meta: ApiMeta::now(),
    })
}

// ---------- Economy handlers ----------

#[utoipa::path(
    get,
    path = "/api/v1/economy/countries",
    responses((status = 200, body = CountriesResponse)),
    tag = "economy"
)]
pub async fn get_economy_countries(State(state): State<AppState>) -> Json<CountriesResponse> {
    Json(CountriesResponse {
        data: state.economy.countries(),
        meta: ApiMeta::now(),
    })
}

#[utoipa::path(
    get,
    path = "/api/v1/economy/indicators/{country}",
    params(("country" = String, Path, description = "ISO 3166 alpha-2 country code")),
    responses(
        (status = 200, body = CountryIndicatorsResponse),
        (status = 404, body = ErrorEnvelope)
    ),
    tag = "economy"
)]
pub async fn get_economy_indicators(
    State(state): State<AppState>,
    Path(country): Path<String>,
) -> AppResult<Json<CountryIndicatorsResponse>> {
    let indicators = state
        .economy
        .country_indicators(&country)
        .await
        .ok_or_else(|| {
            crate::error::AppError::NotFound(format!("Country {} not found", country))
        })?;
    Ok(Json(CountryIndicatorsResponse {
        data: indicators,
        meta: ApiMeta::now(),
    }))
}

#[utoipa::path(
    get,
    path = "/api/v1/economy/indicators/{country}/{indicator_id}/history",
    params(
        ("country" = String, Path, description = "ISO 3166 alpha-2 country code"),
        ("indicator_id" = String, Path, description = "Indicator identifier")
    ),
    responses(
        (status = 200, body = IndicatorHistoryResponse),
        (status = 404, body = ErrorEnvelope)
    ),
    tag = "economy"
)]
pub async fn get_economy_history(
    State(state): State<AppState>,
    Path((country, indicator_id)): Path<(String, String)>,
) -> AppResult<Json<IndicatorHistoryResponse>> {
    let history = state
        .economy
        .indicator_history(&country, &indicator_id)
        .await
        .ok_or_else(|| {
            crate::error::AppError::NotFound(format!(
                "Indicator {} not found for {}",
                indicator_id, country
            ))
        })?;
    Ok(Json(IndicatorHistoryResponse {
        data: history,
        meta: ApiMeta::now(),
    }))
}

pub async fn prices_ws(ws: WebSocketUpgrade, State(state): State<AppState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_prices_ws(socket, state.market))
}

async fn handle_prices_ws(mut socket: WebSocket, market: Arc<MarketService>) {
    let mut receiver = market.subscribe();
    let mut subscriptions = HashSet::<String>::new();

    loop {
        tokio::select! {
            maybe_message = socket.next() => {
                match maybe_message {
                    Some(Ok(Message::Text(text))) => {
                        if let Ok(payload) = serde_json::from_str::<WsCommand>(&text) {
                            match payload.action.as_str() {
                                "subscribe" => {
                                    market.track_symbols(&payload.symbols).await;
                                    for symbol in payload.symbols {
                                        subscriptions.insert(symbol.clone());
                                        if let Some(tick) = market.current_tick(&symbol).await {
                                            if let Ok(body) = serde_json::to_string(&tick) {
                                                if socket.send(Message::Text(body.into())).await.is_err() {
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                                "unsubscribe" => {
                                    market.untrack_symbols(&payload.symbols).await;
                                    for symbol in payload.symbols {
                                        subscriptions.remove(&symbol);
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }
            result = receiver.recv() => {
                let Ok(tick) = result else {
                    continue;
                };
                if subscriptions.contains(&tick.symbol) {
                    let Ok(body) = serde_json::to_string(&tick) else {
                        continue;
                    };
                    if socket.send(Message::Text(body.into())).await.is_err() {
                        break;
                    }
                }
            }
        }
    }

    let remaining = subscriptions.into_iter().collect::<Vec<_>>();
    market.untrack_symbols(&remaining).await;
}

#[derive(Debug, Deserialize)]
struct WsCommand {
    action: String,
    symbols: Vec<String>,
}
