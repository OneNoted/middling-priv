CREATE TABLE IF NOT EXISTS instruments (
    symbol TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    asset_class TEXT NOT NULL,
    exchange TEXT NOT NULL,
    sector TEXT NULL,
    industry TEXT NULL,
    provider_symbol TEXT NULL,
    base_price DOUBLE PRECISION NOT NULL,
    base_volume BIGINT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS watchlists (
    id UUID PRIMARY KEY,
    owner_namespace TEXT NOT NULL DEFAULT 'local',
    name TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS watchlist_items (
    watchlist_id UUID NOT NULL REFERENCES watchlists(id) ON DELETE CASCADE,
    symbol TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (watchlist_id, symbol)
);

CREATE TABLE IF NOT EXISTS quote_snapshots (
    symbol TEXT PRIMARY KEY,
    price DOUBLE PRECISION NOT NULL,
    previous_close DOUBLE PRECISION NOT NULL,
    open DOUBLE PRECISION NOT NULL,
    high DOUBLE PRECISION NOT NULL,
    low DOUBLE PRECISION NOT NULL,
    change DOUBLE PRECISION NOT NULL,
    change_pct DOUBLE PRECISION NOT NULL,
    volume BIGINT NOT NULL,
    market_cap DOUBLE PRECISION NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS ohlc_bars (
    symbol TEXT NOT NULL,
    interval TEXT NOT NULL,
    bucket TIMESTAMPTZ NOT NULL,
    open DOUBLE PRECISION NOT NULL,
    high DOUBLE PRECISION NOT NULL,
    low DOUBLE PRECISION NOT NULL,
    close DOUBLE PRECISION NOT NULL,
    volume BIGINT NOT NULL,
    PRIMARY KEY (symbol, interval, bucket)
);

CREATE TABLE IF NOT EXISTS news_items (
    id TEXT PRIMARY KEY,
    headline TEXT NOT NULL,
    summary TEXT NOT NULL,
    source TEXT NOT NULL,
    url TEXT NOT NULL,
    category TEXT NOT NULL,
    sentiment TEXT NOT NULL,
    published_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE IF NOT EXISTS news_links (
    news_id TEXT NOT NULL REFERENCES news_items(id) ON DELETE CASCADE,
    symbol TEXT NOT NULL,
    PRIMARY KEY (news_id, symbol)
);

CREATE TABLE IF NOT EXISTS economic_events (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    country TEXT NOT NULL,
    importance TEXT NOT NULL,
    scheduled_at TIMESTAMPTZ NOT NULL,
    actual DOUBLE PRECISION NULL,
    forecast DOUBLE PRECISION NULL,
    previous DOUBLE PRECISION NULL,
    unit TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS macro_indicators (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    value DOUBLE PRECISION NOT NULL,
    previous_value DOUBLE PRECISION NOT NULL,
    change DOUBLE PRECISION NOT NULL,
    unit TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
