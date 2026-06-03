use std::env;

use crate::error::ConfigError;

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub rust_log: String,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        dotenvy::dotenv().ok();

        let host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("APP_PORT").unwrap_or_else(|_| "3000".to_string());
        let rust_log = env::var("RUST_LOG").unwrap_or_else(|_| "debug".to_string());

        let port = port
            .parse::<u16>()
            .map_err(|source| ConfigError::InvalidPort {
                value: port,
                source,
            })?;

        Ok(Self {
            host,
            port,
            rust_log,
        })
    }

    pub fn address(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}
