use std::{fs, net::SocketAddr, path::Path};

use serde::Deserialize;

use crate::error::{MonitorError, Result};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub bind: SocketAddr,
    pub sample_seconds: u64,
    pub database: String,
    #[serde(rename = "service")]
    pub services: Vec<ServiceConfig>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ServiceConfig {
    pub name: String,
    pub label: String,
    pub kind: Kind,
    /// Where the service has to answer. A level is judged by its own reports instead.
    pub address: Option<SocketAddr>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Proxy,
    Level,
    Helper,
}

impl Config {
    pub fn read(path: &Path) -> Result<Self> {
        Self::parse(&fs::read_to_string(path)?)
    }

    pub fn parse(text: &str) -> Result<Self> {
        let config: Self = toml::from_str(text)?;
        if !config.bind.ip().is_loopback() {
            return Err(MonitorError::PublicAddress(config.bind));
        }
        if config.sample_seconds == 0 {
            return Err(MonitorError::NoInterval);
        }
        Ok(config)
    }
}
