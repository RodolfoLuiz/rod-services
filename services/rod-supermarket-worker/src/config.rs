use std::{env, net::SocketAddr};

use anyhow::Context;

pub struct Config {
    pub database_url: String,
    pub http_addr: SocketAddr,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let db = env::var("DATABASE_URL").context("DATABASE_URL not defined")?;
        let http = env::var("HTTP_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:8080".into())
            .parse::<SocketAddr>()
            .context("HTTP_ADDR invalid")?;

        Ok(Config {
            database_url: db,
            http_addr: http,
        })
    }
}
