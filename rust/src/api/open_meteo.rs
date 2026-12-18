use super::get_json;
use crate::models::*;
use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Deserialize)]
struct Cur {
    temperature_2m: Option<f64>,
    relative_humidity_2m: Option<f64>,
    apparent_temperature: Option<f64>,
    precipitation: Option<f64>,
    weather_code: Option<u32>,
    wind_speed_10m: Option<f64>,
    wind_direction_10m: Option<f64>,
    pressure_msl: Option<f64>,
    uv_index: Option<f64>,
    time: Option<String>,
    cloud_cover: Option<f64>,
    wind_gusts_10m: Option<f64>,
    dew_point_2m: Option<f64>,
    snowfall: Option<f64>,
}
#[derive(Deserialize)]
struct Hourly {
    time: Vec<String>,
    temperature_2m: Vec<Option<f64>>,
    precipitation_probability: Vec<Option<f64>>,
    weather_code: Vec<Option<u32>>,
    wind_speed_10m: Vec<Option<f64>>,
    visibility: Vec<Option<f64>>,
    wind_gusts_10m: Vec<Option<f64>>,
    dew_point_2m: Vec<Option<f64>>,
}
#[derive(Deserialize)]
struct Daily {
    time: Vec<String>,
    weather_code: Vec<Option<u32>>,
    temperature_2m_max: Vec<Option<f64>>,
    temperature_2m_min: Vec<Option<f64>>,
    sunrise: Vec<Option<String>>,
    sunset: Vec<Option<String>>,
    precipitation_sum: Vec<Option<f64>>,
    precipitation_probability_max: Vec<Option<f64>>,
    uv_index_max: Vec<Option<f64>>,
    wind_speed_10m_max: Vec<Option<f64>>,
    wind_gusts_10m_max: Vec<Option<f64>>,
    sunshine_duration: Vec<Option<f64>>,
    daylight_duration: Vec<Option<f64>>,
}
#[derive(Deserialize)]
struct Resp {
    current: Cur,
    hourly: Hourly,
    daily: Daily,
}

pub async fn forecast(c: &reqwest::Client, l: &Location) -> Result<Forecast> {
    fetch(c, l, "forecast_days=7").await
}

pub async fn with_yesterday(c: &reqwest::Client, l: &Location) -> Result<Forecast> {
    fetch(c, l, "past_days=1&forecast_days=1").await
}

async fn fetch(c: &reqwest::Client, l: &Location, range: &str) -> Result<Forecast> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}\
&current=temperature_2m,relative_humidity_2m,apparent_temperature,precipitation,weather_code,wind_speed_10m,wind_direction_10m,pressure_msl,uv_index,cloud_cover,wind_gusts_10m,dew_point_2m,snowfall\
&hourly=temperature_2m,precipitation_probability,weather_code,wind_speed_10m,visibility,wind_gusts_10m,dew_point_2m\
&daily=weather_code,temperature_2m_max,temperature_2m_min,sunrise,sunset,precipitation_sum,precipitation_probability_max,uv_index_max,wind_speed_10m_max,wind_gusts_10m_max,sunshine_duration,daylight_duration\
&temperature_unit=fahrenheit&wind_speed_unit=mph&precipitation_unit=inch&timezone=auto&{}",
        l.lat, l.lon, range
    );
    let r: Resp = get_json(c, &url).await.context("Open-Meteo forecast failed")?;
    let cu = r.current;
    let h = r.hourly;
    let vis_idx = cu.time.as_deref().and_then(|t| h.time.iter().position(|x| x.get(..13) == t.get(..13))).unwrap_or(0);
    let visibility_mi = h.visibility.get(vis_idx).copied().flatten().map(|m| m / 1609.34);
    let current = Current {
        temp: cu.temperature_2m.unwrap_or_default(),
        feels: cu.apparent_temperature.unwrap_or_default(),
        humidity: cu.relative_humidity_2m.unwrap_or_default(),
        precip: cu.precipitation.unwrap_or_default(),
        code: cu.weather_code.unwrap_or_default(),
        wind: cu.wind_speed_10m.unwrap_or_default(),
        wind_dir: cu.wind_direction_10m.unwrap_or_default(),
        pressure_hpa: cu.pressure_msl.unwrap_or_default(),
        uv: cu.uv_index.unwrap_or_default(),
        cloud: cu.cloud_cover.unwrap_or_default(),
        gusts: cu.wind_gusts_10m.unwrap_or_default(),
        dew: cu.dew_point_2m.unwrap_or_default(),
        snowfall: cu.snowfall.unwrap_or_default(),
        visibility_mi,
    };
    let d = r.daily;
    let days = (0..d.time.len())
        .map(|i| Day {
            date: d.time[i].clone(),
            code: d.weather_code.get(i).copied().flatten().unwrap_or_default(),
            high: d.temperature_2m_max.get(i).copied().flatten().unwrap_or_default(),
            low: d.temperature_2m_min.get(i).copied().flatten().unwrap_or_default(),
            sunrise: d.sunrise.get(i).cloned().flatten().unwrap_or_default(),
            sunset: d.sunset.get(i).cloned().flatten().unwrap_or_default(),
            precip: d.precipitation_sum.get(i).copied().flatten().unwrap_or_default(),
            precip_prob: d.precipitation_probability_max.get(i).copied().flatten(),
            uv_max: d.uv_index_max.get(i).copied().flatten().unwrap_or_default(),
            wind_max: d.wind_speed_10m_max.get(i).copied().flatten(),
            gust_max: d.wind_gusts_10m_max.get(i).copied().flatten(),
            sunshine_h: d.sunshine_duration.get(i).copied().flatten().map(|s| s / 3600.0),
            daylight_s: d.daylight_duration.get(i).copied().flatten(),
        })
        .collect();
    let hours = (0..h.time.len())
        .map(|i| Hour {
            time: h.time[i].clone(),
            temp: h.temperature_2m.get(i).copied().flatten().unwrap_or_default(),
            code: h.weather_code.get(i).copied().flatten().unwrap_or_default(),
            precip_prob: h.precipitation_probability.get(i).copied().flatten(),
            wind: h.wind_speed_10m.get(i).copied().flatten().unwrap_or_default(),
            gust: h.wind_gusts_10m.get(i).copied().flatten(),
            dew: h.dew_point_2m.get(i).copied().flatten(),
        })
        .collect();
    Ok(Forecast { current, days, hours })
}

#[derive(Deserialize)]
struct AqCur {
    us_aqi: Option<f64>,
    pm10: Option<f64>,
    pm2_5: Option<f64>,
    ozone: Option<f64>,
    nitrogen_dioxide: Option<f64>,
    carbon_monoxide: Option<f64>,
    sulphur_dioxide: Option<f64>,
    dust: Option<f64>,
    uv_index: Option<f64>,
}
#[derive(Deserialize)]
struct AqResp {
    current: AqCur,
}

pub async fn air_quality(c: &reqwest::Client, l: &Location) -> Result<Aqi> {
    let url = format!(
        "https://air-quality-api.open-meteo.com/v1/air-quality?latitude={}&longitude={}&current=us_aqi,pm10,pm2_5,ozone,nitrogen_dioxide,carbon_monoxide,sulphur_dioxide,dust,uv_index",
        l.lat, l.lon
    );
    let r: AqResp = get_json(c, &url).await.context("air quality request failed")?;
    let c = r.current;
    Ok(Aqi {
        us_aqi: c.us_aqi.unwrap_or_default(),
        pm10: c.pm10.unwrap_or_default(),
        pm2_5: c.pm2_5.unwrap_or_default(),
        ozone: c.ozone.unwrap_or_default(),
        no2: c.nitrogen_dioxide.unwrap_or_default(),
        co: c.carbon_monoxide.unwrap_or_default(),
        so2: c.sulphur_dioxide.unwrap_or_default(),
        dust: c.dust.unwrap_or_default(),
        uv: c.uv_index.unwrap_or_default(),
    })
}
