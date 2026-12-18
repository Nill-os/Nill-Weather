use super::get_json;
use crate::models::*;
use anyhow::{Context, Result};
use serde_json::Value;

pub async fn alerts(c: &reqwest::Client, l: &Location) -> Result<Vec<Alert>> {
    let url = format!("https://api.weather.gov/alerts/active?point={:.4},{:.4}", l.lat, l.lon);
    let v: Value = get_json(c, &url).await.context("NWS alerts failed (NWS covers US locations only)")?;
    let s = |p: &Value, k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    Ok(v["features"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|f| {
                    let p = &f["properties"];
                    Alert {
                        event: s(p, "event"),
                        severity: s(p, "severity"),
                        headline: s(p, "headline"),
                        description: s(p, "description"),
                        effective: s(p, "effective"),
                        expires: if s(p, "ends").is_empty() { s(p, "expires") } else { s(p, "ends") },
                    }
                })
                .collect()
        })
        .unwrap_or_default())
}

pub async fn reverse_geocode(c: &reqwest::Client, lat: f64, lon: f64) -> Result<String> {
    let url = format!("https://api.weather.gov/points/{:.4},{:.4}", lat, lon);
    let v: Value = get_json(c, &url).await.context("NWS points lookup failed")?;
    let rl = &v["properties"]["relativeLocation"]["properties"];
    let city = rl["city"].as_str().unwrap_or("");
    let state = rl["state"].as_str().unwrap_or("");
    if city.is_empty() {
        Ok(format!("{:.2}, {:.2}", lat, lon))
    } else if state.is_empty() {
        Ok(city.to_string())
    } else {
        Ok(format!("{}, {}", city, state))
    }
}

pub async fn observation(c: &reqwest::Client, l: &Location) -> Result<Observation> {
    let pts: Value = get_json(c, &format!("https://api.weather.gov/points/{:.4},{:.4}", l.lat, l.lon)).await?;
    let stations_url = pts["properties"]["observationStations"].as_str().context("no stations link")?;
    let st: Value = get_json(c, &format!("{stations_url}?limit=3")).await?;
    let first = st["features"][0]["properties"]["stationIdentifier"].as_str().context("no station")?.to_string();
    let o: Value = get_json(c, &format!("https://api.weather.gov/stations/{first}/observations/latest")).await?;
    let p = &o["properties"];
    let temp_f = p["temperature"]["value"].as_f64().map(|c| c * 9.0 / 5.0 + 32.0);
    Ok(Observation {
        station: first,
        text: p["textDescription"].as_str().unwrap_or("").to_string(),
        temp_f,
    })
}
