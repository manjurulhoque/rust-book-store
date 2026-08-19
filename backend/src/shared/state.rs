use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use crate::shared::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub db: PgPool,
}

impl AppState {
    pub async fn new(config: Config) -> Self {
        let pool = PgPoolOptions::new()
            .max_connections(100)
            .connect(&config.database_url)
            .await
            .expect("Failed to create database pool");
        Self { config, db: pool }
    }
}