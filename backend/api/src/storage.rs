use std::{collections::HashMap, sync::Arc};

use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row, postgres::PgPoolOptions};
use tokio::sync::RwLock;
use tracing::{error, warn};
use uuid::Uuid;

use crate::{
    catalog::{DEFAULT_WATCHLIST_SYMBOLS, catalog},
    config::Config,
    error::{AppError, AppResult},
    models::{CreateWatchlistRequest, UpdateWatchlistRequest, Watchlist},
};

#[derive(Clone)]
pub enum Storage {
    Postgres {
        pool: PgPool,
    },
    Memory {
        watchlists: Arc<RwLock<HashMap<String, Watchlist>>>,
    },
}

impl Storage {
    pub async fn initialize(config: &Config) -> AppResult<Self> {
        if let Some(database_url) = &config.database_url {
            match PgPoolOptions::new()
                .max_connections(5)
                .connect(database_url)
                .await
            {
                Ok(pool) => {
                    sqlx::migrate!("./migrations").run(&pool).await?;
                    seed_catalog(&pool).await?;
                    return Ok(Self::Postgres { pool });
                }
                Err(error) => {
                    warn!("database connection failed, falling back to memory store: {error}");
                }
            }
        }

        let memory = Arc::new(RwLock::new(HashMap::new()));
        let default_watchlist = seed_default_watchlist();
        memory
            .write()
            .await
            .insert(default_watchlist.id.clone(), default_watchlist);
        Ok(Self::Memory { watchlists: memory })
    }

    pub fn mode(&self) -> &'static str {
        match self {
            Self::Postgres { .. } => "postgres",
            Self::Memory { .. } => "memory",
        }
    }

    pub fn pool(&self) -> Option<PgPool> {
        match self {
            Self::Postgres { pool } => Some(pool.clone()),
            Self::Memory { .. } => None,
        }
    }

    pub async fn list_watchlists(&self) -> AppResult<Vec<Watchlist>> {
        match self {
            Self::Postgres { pool } => {
                let rows = sqlx::query(
                    r#"
                    SELECT id, name, created_at, updated_at
                    FROM watchlists
                    WHERE owner_namespace = 'local'
                    ORDER BY created_at ASC
                    "#,
                )
                .fetch_all(pool)
                .await?;

                if rows.is_empty() {
                    return Ok(vec![
                        self.create_watchlist(CreateWatchlistRequest {
                            name: "My Watchlist".to_string(),
                            symbols: DEFAULT_WATCHLIST_SYMBOLS
                                .iter()
                                .map(|symbol| symbol.to_string())
                                .collect(),
                        })
                        .await?,
                    ]);
                }

                let mut results = Vec::with_capacity(rows.len());
                for row in rows {
                    let id: Uuid = row.try_get("id")?;
                    let symbols = self.watchlist_symbols(id).await?;
                    results.push(Watchlist {
                        id: id.to_string(),
                        name: row.try_get::<String, _>("name")?,
                        symbols,
                        created_at: to_millis(row.try_get::<DateTime<Utc>, _>("created_at")?),
                        updated_at: to_millis(row.try_get::<DateTime<Utc>, _>("updated_at")?),
                    });
                }
                Ok(results)
            }
            Self::Memory { watchlists } => {
                let mut values = watchlists
                    .read()
                    .await
                    .values()
                    .cloned()
                    .collect::<Vec<_>>();
                values.sort_by_key(|watchlist| watchlist.created_at);
                Ok(values)
            }
        }
    }

    pub async fn create_watchlist(&self, request: CreateWatchlistRequest) -> AppResult<Watchlist> {
        if request.name.trim().is_empty() {
            return Err(AppError::Validation(
                "Watchlist name is required".to_string(),
            ));
        }

        match self {
            Self::Postgres { pool } => {
                let id = Uuid::new_v4();
                let now = Utc::now();
                sqlx::query(
                    r#"
                    INSERT INTO watchlists (id, owner_namespace, name, created_at, updated_at)
                    VALUES ($1, 'local', $2, $3, $3)
                    "#,
                )
                .bind(id)
                .bind(request.name.trim())
                .bind(now)
                .execute(pool)
                .await?;

                for symbol in request.symbols {
                    sqlx::query(
                        r#"
                        INSERT INTO watchlist_items (watchlist_id, symbol)
                        VALUES ($1, $2)
                        ON CONFLICT DO NOTHING
                        "#,
                    )
                    .bind(id)
                    .bind(symbol)
                    .execute(pool)
                    .await?;
                }

                self.get_watchlist(&id.to_string()).await
            }
            Self::Memory { watchlists } => {
                let now = Utc::now().timestamp_millis();
                let watchlist = Watchlist {
                    id: Uuid::new_v4().to_string(),
                    name: request.name.trim().to_string(),
                    symbols: request.symbols,
                    created_at: now,
                    updated_at: now,
                };
                watchlists
                    .write()
                    .await
                    .insert(watchlist.id.clone(), watchlist.clone());
                Ok(watchlist)
            }
        }
    }

    pub async fn update_watchlist(
        &self,
        id: &str,
        request: UpdateWatchlistRequest,
    ) -> AppResult<Watchlist> {
        match self {
            Self::Postgres { pool } => {
                let uuid = parse_uuid(id)?;
                let exists = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM watchlists WHERE id = $1 AND owner_namespace = 'local'",
                )
                .bind(uuid)
                .fetch_one(pool)
                .await?;

                if exists == 0 {
                    return Err(AppError::NotFound("Watchlist not found".to_string()));
                }

                if let Some(name) = request.name.as_deref() {
                    sqlx::query(
                        "UPDATE watchlists SET name = $2, updated_at = NOW() WHERE id = $1",
                    )
                    .bind(uuid)
                    .bind(name.trim())
                    .execute(pool)
                    .await?;
                }

                if let Some(symbols) = request.symbols {
                    sqlx::query("DELETE FROM watchlist_items WHERE watchlist_id = $1")
                        .bind(uuid)
                        .execute(pool)
                        .await?;

                    for symbol in symbols {
                        sqlx::query(
                            "INSERT INTO watchlist_items (watchlist_id, symbol) VALUES ($1, $2)",
                        )
                        .bind(uuid)
                        .bind(symbol)
                        .execute(pool)
                        .await?;
                    }

                    sqlx::query("UPDATE watchlists SET updated_at = NOW() WHERE id = $1")
                        .bind(uuid)
                        .execute(pool)
                        .await?;
                }

                self.get_watchlist(id).await
            }
            Self::Memory { watchlists } => {
                let mut guard = watchlists.write().await;
                let watchlist = guard
                    .get_mut(id)
                    .ok_or_else(|| AppError::NotFound("Watchlist not found".to_string()))?;
                if let Some(name) = request.name {
                    watchlist.name = name;
                }
                if let Some(symbols) = request.symbols {
                    watchlist.symbols = symbols;
                }
                watchlist.updated_at = Utc::now().timestamp_millis();
                Ok(watchlist.clone())
            }
        }
    }

    pub async fn delete_watchlist(&self, id: &str) -> AppResult<()> {
        match self {
            Self::Postgres { pool } => {
                let uuid = parse_uuid(id)?;
                let result = sqlx::query(
                    "DELETE FROM watchlists WHERE id = $1 AND owner_namespace = 'local'",
                )
                .bind(uuid)
                .execute(pool)
                .await?;
                if result.rows_affected() == 0 {
                    return Err(AppError::NotFound("Watchlist not found".to_string()));
                }
                Ok(())
            }
            Self::Memory { watchlists } => {
                let removed = watchlists.write().await.remove(id);
                if removed.is_none() {
                    return Err(AppError::NotFound("Watchlist not found".to_string()));
                }
                Ok(())
            }
        }
    }

    pub async fn add_symbol(&self, id: &str, symbol: &str) -> AppResult<Watchlist> {
        match self {
            Self::Postgres { pool } => {
                let uuid = parse_uuid(id)?;
                let exists = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM watchlists WHERE id = $1 AND owner_namespace = 'local'",
                )
                .bind(uuid)
                .fetch_one(pool)
                .await?;
                if exists == 0 {
                    return Err(AppError::NotFound("Watchlist not found".to_string()));
                }

                sqlx::query(
                    r#"
                    INSERT INTO watchlist_items (watchlist_id, symbol)
                    VALUES ($1, $2)
                    ON CONFLICT DO NOTHING
                    "#,
                )
                .bind(uuid)
                .bind(symbol)
                .execute(pool)
                .await?;

                sqlx::query("UPDATE watchlists SET updated_at = NOW() WHERE id = $1")
                    .bind(uuid)
                    .execute(pool)
                    .await?;

                self.get_watchlist(id).await
            }
            Self::Memory { watchlists } => {
                let mut guard = watchlists.write().await;
                let watchlist = guard
                    .get_mut(id)
                    .ok_or_else(|| AppError::NotFound("Watchlist not found".to_string()))?;
                if !watchlist.symbols.iter().any(|item| item == symbol) {
                    watchlist.symbols.push(symbol.to_string());
                    watchlist.updated_at = Utc::now().timestamp_millis();
                }
                Ok(watchlist.clone())
            }
        }
    }

    pub async fn remove_symbol(&self, id: &str, symbol: &str) -> AppResult<Watchlist> {
        match self {
            Self::Postgres { pool } => {
                let uuid = parse_uuid(id)?;
                let exists = sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM watchlists WHERE id = $1 AND owner_namespace = 'local'",
                )
                .bind(uuid)
                .fetch_one(pool)
                .await?;
                if exists == 0 {
                    return Err(AppError::NotFound("Watchlist not found".to_string()));
                }

                sqlx::query("DELETE FROM watchlist_items WHERE watchlist_id = $1 AND symbol = $2")
                    .bind(uuid)
                    .bind(symbol)
                    .execute(pool)
                    .await?;

                sqlx::query("UPDATE watchlists SET updated_at = NOW() WHERE id = $1")
                    .bind(uuid)
                    .execute(pool)
                    .await?;

                self.get_watchlist(id).await
            }
            Self::Memory { watchlists } => {
                let mut guard = watchlists.write().await;
                let watchlist = guard
                    .get_mut(id)
                    .ok_or_else(|| AppError::NotFound("Watchlist not found".to_string()))?;
                watchlist.symbols.retain(|item| item != symbol);
                watchlist.updated_at = Utc::now().timestamp_millis();
                Ok(watchlist.clone())
            }
        }
    }

    async fn get_watchlist(&self, id: &str) -> AppResult<Watchlist> {
        match self {
            Self::Postgres { pool } => {
                let uuid = parse_uuid(id)?;
                let row = sqlx::query(
                    r#"
                    SELECT id, name, created_at, updated_at
                    FROM watchlists
                    WHERE id = $1 AND owner_namespace = 'local'
                    "#,
                )
                .bind(uuid)
                .fetch_optional(pool)
                .await?;

                let row =
                    row.ok_or_else(|| AppError::NotFound("Watchlist not found".to_string()))?;
                Ok(Watchlist {
                    id: row.try_get::<Uuid, _>("id")?.to_string(),
                    name: row.try_get::<String, _>("name")?,
                    symbols: self.watchlist_symbols(uuid).await?,
                    created_at: to_millis(row.try_get::<DateTime<Utc>, _>("created_at")?),
                    updated_at: to_millis(row.try_get::<DateTime<Utc>, _>("updated_at")?),
                })
            }
            Self::Memory { watchlists } => watchlists
                .read()
                .await
                .get(id)
                .cloned()
                .ok_or_else(|| AppError::NotFound("Watchlist not found".to_string())),
        }
    }

    async fn watchlist_symbols(&self, id: Uuid) -> AppResult<Vec<String>> {
        match self {
            Self::Postgres { pool } => {
                let rows = sqlx::query(
                    r#"
                    SELECT symbol
                    FROM watchlist_items
                    WHERE watchlist_id = $1
                    ORDER BY symbol ASC
                    "#,
                )
                .bind(id)
                .fetch_all(pool)
                .await?;

                Ok(rows
                    .into_iter()
                    .filter_map(|row| row.try_get::<String, _>("symbol").ok())
                    .collect())
            }
            Self::Memory { .. } => Ok(Vec::new()),
        }
    }
}

async fn seed_catalog(pool: &PgPool) -> AppResult<()> {
    for instrument in catalog() {
        if let Err(error) = sqlx::query(
            r#"
            INSERT INTO instruments (
                symbol,
                name,
                asset_class,
                exchange,
                sector,
                industry,
                provider_symbol,
                base_price,
                base_volume
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (symbol) DO UPDATE SET
                name = EXCLUDED.name,
                asset_class = EXCLUDED.asset_class,
                exchange = EXCLUDED.exchange,
                sector = EXCLUDED.sector,
                industry = EXCLUDED.industry,
                provider_symbol = EXCLUDED.provider_symbol,
                base_price = EXCLUDED.base_price,
                base_volume = EXCLUDED.base_volume,
                updated_at = NOW()
            "#,
        )
        .bind(instrument.symbol)
        .bind(instrument.name)
        .bind(instrument.asset_class.as_str())
        .bind(instrument.exchange)
        .bind(instrument.sector)
        .bind(instrument.industry)
        .bind(instrument.provider_symbol)
        .bind(instrument.base_price)
        .bind(instrument.base_volume)
        .execute(pool)
        .await
        {
            error!("failed to seed instrument {}: {error}", instrument.symbol);
        }
    }
    Ok(())
}

fn seed_default_watchlist() -> Watchlist {
    let now = Utc::now().timestamp_millis();
    Watchlist {
        id: "default".to_string(),
        name: "My Watchlist".to_string(),
        symbols: DEFAULT_WATCHLIST_SYMBOLS
            .iter()
            .map(|symbol| symbol.to_string())
            .collect(),
        created_at: now,
        updated_at: now,
    }
}

fn parse_uuid(value: &str) -> AppResult<Uuid> {
    Uuid::parse_str(value).map_err(|_| AppError::Validation("Invalid watchlist id".to_string()))
}

fn to_millis(value: DateTime<Utc>) -> i64 {
    value.timestamp_millis()
}
