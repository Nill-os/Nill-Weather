pub mod geocode;
pub mod nws;
pub mod open_meteo;
pub mod osrm;

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use std::time::Duration;

pub fn client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("clime-rs/0.1.0 (weather CLI; github.com/user/clime-rs)")
        .build()
        .context("could not create HTTP client")
}

pub async fn get_json<T: DeserializeOwned>(c: &reqwest::Client, url: &str) -> Result<T> {
    let r = c.get(url).send().await.map_err(|e| {
        if e.is_timeout() {
            anyhow::anyhow!("request timed out (10 s): {url}")
        } else if e.is_connect() {
            anyhow::anyhow!("could not connect; check your network")
        } else {
            anyhow::anyhow!("request failed: {e}")
        }
    })?;
    let st = r.status();
    if !st.is_success() {
        anyhow::bail!("server returned {st} for {url}");
    }
    r.json::<T>().await.context("could not parse server response")
}
