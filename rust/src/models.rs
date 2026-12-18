use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub name: String,
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Current {
    pub temp: f64,
    pub feels: f64,
    pub humidity: f64,
    pub precip: f64,
    pub code: u32,
    pub wind: f64,
    pub wind_dir: f64,
    pub pressure_hpa: f64,
    pub uv: f64,
    pub cloud: f64,
    pub gusts: f64,
    pub dew: f64,
    pub snowfall: f64,
    pub visibility_mi: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Day {
    pub date: String,
    pub code: u32,
    pub high: f64,
    pub low: f64,
    pub sunrise: String,
    pub sunset: String,
    pub precip: f64,
    pub precip_prob: Option<f64>,
    pub uv_max: f64,
    pub wind_max: Option<f64>,
    pub gust_max: Option<f64>,
    pub sunshine_h: Option<f64>,
    pub daylight_s: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Hour {
    pub time: String,
    pub temp: f64,
    pub code: u32,
    pub precip_prob: Option<f64>,
    pub wind: f64,
    pub gust: Option<f64>,
    pub dew: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Aqi {
    pub us_aqi: f64,
    pub pm10: f64,
    pub pm2_5: f64,
    pub ozone: f64,
    pub no2: f64,
    pub co: f64,
    pub so2: f64,
    pub dust: f64,
    pub uv: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Alert {
    pub event: String,
    pub severity: String,
    pub headline: String,
    pub description: String,
    pub effective: String,
    pub expires: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Observation {
    pub station: String,
    pub text: String,
    pub temp_f: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Forecast {
    pub current: Current,
    pub days: Vec<Day>,
    pub hours: Vec<Hour>,
}
