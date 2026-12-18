use crate::display;
use crate::models::*;
use chrono::{Datelike, Duration};
use serde_json::{json, Value};

fn emit(v: Value) {
    println!("{}", serde_json::to_string(&v).unwrap());
}

pub fn now(loc: &Location, c: &Current, aqi: Option<&Aqi>, obs: Option<&Observation>) {
    emit(json!({"type":"now","location":loc,"current":c,"aqi":aqi,"observation":obs}));
}

pub fn forecast(loc: &Location, days: &[Day]) {
    emit(json!({"type":"forecast","location":loc,"days":days}));
}

pub fn hourly(loc: &Location, hs: &[&Hour]) {
    emit(json!({"type":"hourly","location":loc,"hours":hs}));
}

pub fn alerts(loc: &Location, al: &[Alert]) {
    emit(json!({"type":"alerts","location":loc,"alerts":al}));
}

pub fn aqi(loc: &Location, a: &Aqi) {
    emit(json!({"type":"aqi","location":loc,"aqi":a}));
}

pub fn astro(d: &Day) -> Value {
    let mut v = json!({
        "date": d.date, "sunrise": d.sunrise, "sunset": d.sunset,
        "daylight_s": d.daylight_s, "uv_max": d.uv_max
    });
    if let (Some(sr), Some(ss)) = (display::parse_dt(&d.sunrise), display::parse_dt(&d.sunset)) {
        let f = |t: chrono::NaiveDateTime| t.format("%Y-%m-%dT%H:%M").to_string();
        v["golden_hour_morning"] = json!({"start": f(sr), "end": f(sr + Duration::hours(1))});
        v["golden_hour_evening"] = json!({"start": f(ss - Duration::hours(1)), "end": f(ss)});
    }
    if let Ok(date) = chrono::NaiveDate::parse_from_str(&d.date, "%Y-%m-%d") {
        let (age, name, e) = display::moon_phase(date.year(), date.month(), date.day());
        v["moon"] = json!({"age_days": age, "phase": name, "emoji": e});
    }
    v
}

pub fn astronomy(loc: &Location, d: &Day) {
    emit(json!({"type":"astronomy","location":loc,"astronomy":astro(d)}));
}

pub fn summary(c: &Current, today: &Day, hours: &[Hour], now: &str) {
    emit(json!({"type":"summary","text":display::summary_text(c, today, hours, now),"current":c,"today":today}));
}

pub fn yesterday(loc: &Location, y: &Day, t: &Day) {
    emit(json!({
        "type":"yesterday","location":loc,"yesterday":y,"today":t,
        "delta_high": t.high - y.high, "delta_low": t.low - y.low
    }));
}

pub fn week(loc: &Location, days: &[Day]) {
    emit(json!({"type":"week","location":loc,"days":days}));
}

pub fn search(results: &[Location]) {
    emit(json!({"type":"search","results":results}));
}

pub fn drive(from: &Location, to: &Location, stops: &[(Location, Forecast, Vec<Alert>, f64)]) {
    drive_route(from, to, stops, 0.0, 0.0, "");
}

pub fn drive_route(from: &Location, to: &Location, stops: &[(Location, Forecast, Vec<Alert>, f64)], distance_mi: f64, duration_min: f64, road: &str) {
    let waypoints: Vec<Value> = stops.iter().map(|(loc, fc, alerts, eta)| {
        let eta_mins = eta.round() as u32;
        let eh = eta_mins / 60;
        let em = eta_mins % 60;
        let eta_str = if eh > 0 { format!("{}h {}m", eh, em) } else { format!("{}m", em) };
        json!({
            "location": loc,
            "current": fc.current,
            "today": fc.days.first(),
            "alerts": alerts,
            "eta_min": eta_mins,
            "eta": eta_str
        })
    }).collect();
    let total_mins = duration_min.round() as u32;
    let hours = total_mins / 60;
    let mins = total_mins % 60;
    let dur_str = if hours > 0 { format!("{}h {}m", hours, mins) } else { format!("{}m", mins) };
    emit(json!({
        "type":"drive","from":from,"to":to,"waypoints":waypoints,
        "distance_mi": (distance_mi * 10.0).round() / 10.0,
        "duration": dur_str,
        "duration_min": duration_min.round(),
        "road": road
    }));
}

pub fn home(loc: &Location, fc: &Forecast, aqi: Option<&Aqi>, obs: Option<&Observation>, yesterday: Option<&(f64, f64, f64, u32)>, now: &str) {
    let hours: Vec<&Hour> = fc.hours.iter().filter(|h| h.time.as_str() >= now).take(12).collect();
    let today = fc.days.first();
    emit(json!({
        "type":"home","location":loc,"current":fc.current,"aqi":aqi,"observation":obs,
        "hours":hours,"days":fc.days,
        "summary": today.map(|t| display::summary_text(&fc.current, t, &fc.hours, now)),
        "astronomy": today.map(astro),
        "yesterday": yesterday.map(|(h,l,p,c)| json!({"high":h,"low":l,"precip":p,"code":c}))
    }));
}
