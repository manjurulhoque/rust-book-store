#[derive(Clone)]
pub struct Config {
    pub database_url: String,
    pub port: u16,
    pub jwt_secret: String,
    pub jwt_access_exp_secs: i64,
    pub jwt_refresh_exp_secs: i64,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL")
                .expect("DATABASE_URL is required"),
            port: std::env::var("PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()
                .expect("Invalid PORT"),
            jwt_secret: std::env::var("JWT_SECRET")
                .expect("JWT_SECRET is required"),
            jwt_access_exp_secs: std::env::var("JWT_ACCESS_EXP_SECS")
                .unwrap_or_else(|_| "900".into())
                .parse()
                .expect("Invalid JWT_ACCESS_EXP_SECS"),
            jwt_refresh_exp_secs: std::env::var("JWT_REFRESH_EXP_SECS")
                .unwrap_or_else(|_| "604800".into())
                .parse()
                .expect("Invalid JWT_REFRESH_EXP_SECS"),
        }
    }
}
