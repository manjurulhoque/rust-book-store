use sqlx::PgPool;
use crate::shared::config::Config;

#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub db: PgPool,
}

impl AppState {
    pub async fn new(config: Config) -> Self {
        let db = PgPool::connect(&config.database_url).await.unwrap();
        Self { config, db }
    }
}