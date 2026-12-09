use std::{env, net::SocketAddr};

use anyhow::Context;

pub struct Config {
    pub http_addr: SocketAddr,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let http_addr = env::var("HTTP_ADDR")
            .unwrap_or_else(|_| "0.0.0.0:8080".into())
            .parse::<SocketAddr>()
            .context("HTTP_ADDR invalid")?;

        Ok(Config { http_addr })
    }
}
