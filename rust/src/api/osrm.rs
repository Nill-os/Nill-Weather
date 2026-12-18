use super::get_json;
use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Deserialize)]
struct Resp {
    routes: Vec<Route>,
}

#[derive(Deserialize)]
struct Route {
    geometry: Geometry,
    distance: f64,
    duration: f64,
    legs: Vec<Leg>,
}

#[derive(Deserialize)]
struct Geometry {
    coordinates: Vec<[f64; 2]>,
}

#[derive(Deserialize)]
struct Leg {
    summary: String,
}

pub struct RouteInfo {
    pub coords: Vec<(f64, f64)>,
    pub distance_mi: f64,
    pub duration_min: f64,
    pub road_name: String,
}

pub async fn route(
    c: &reqwest::Client,
    points: &[(f64, f64)],
) -> Result<RouteInfo> {
    let coords_str: Vec<String> = points.iter()
        .map(|(lat, lon)| format!("{},{}", lon, lat))
        .collect();
    let url = format!(
        "https://router.project-osrm.org/route/v1/driving/{}?overview=full&geometries=geojson&steps=true",
        coords_str.join(";")
    );
    let resp: Resp = get_json(c, &url).await.context("OSRM route request failed")?;
    let r = resp.routes.into_iter().next().context("no route found")?;
    let coords: Vec<(f64, f64)> = r.geometry.coordinates.iter().map(|c| (c[1], c[0])).collect();
    let summaries: Vec<&str> = r.legs.iter().map(|l| l.summary.as_str()).collect();
    let road_name = clean_road_name(&summaries.join(", "));
    Ok(RouteInfo {
        coords,
        distance_mi: r.distance / 1609.344,
        duration_min: r.duration / 60.0,
        road_name,
    })
}

pub fn sample_along(coords: &[(f64, f64)], n_stops: usize) -> Vec<(f64, f64)> {
    if coords.len() < 2 || n_stops < 2 {
        return coords.to_vec();
    }
    let mut dists = vec![0.0_f64];
    for i in 1..coords.len() {
        let d = haversine_mi(coords[i - 1].0, coords[i - 1].1, coords[i].0, coords[i].1);
        dists.push(dists[i - 1] + d);
    }
    let total = *dists.last().unwrap();
    if total < 0.01 {
        return vec![coords[0], *coords.last().unwrap()];
    }
    let mut pts = Vec::with_capacity(n_stops);
    for s in 0..n_stops {
        let target = total * s as f64 / (n_stops - 1) as f64;
        let idx = match dists.binary_search_by(|d| d.partial_cmp(&target).unwrap()) {
            Ok(i) => { pts.push(coords[i]); continue; }
            Err(i) => i.min(dists.len() - 1).max(1),
        };
        let seg_len = dists[idx] - dists[idx - 1];
        let t = if seg_len > 0.0 { (target - dists[idx - 1]) / seg_len } else { 0.0 };
        let lat = coords[idx - 1].0 + t * (coords[idx].0 - coords[idx - 1].0);
        let lon = coords[idx - 1].1 + t * (coords[idx].1 - coords[idx - 1].1);
        pts.push((lat, lon));
    }
    pts
}

fn clean_road_name(raw: &str) -> String {
    let mut seen = std::collections::HashSet::new();
    let parts: Vec<&str> = raw.split(|c: char| c == ',' || c == ';')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .filter(|s| {
            let key = s.split_whitespace().collect::<Vec<_>>().join(" ");
            seen.insert(key)
        })
        .collect();
    let formatted: Vec<String> = parts.iter().map(|p| {
        let w: Vec<&str> = p.split_whitespace().collect();
        if w.len() == 2 && w[0] == "I" {
            format!("I-{}", w[1])
        } else if w.len() == 2 && (w[0] == "US" || w[0] == "SR") {
            format!("{} {}", w[0], w[1])
        } else {
            p.to_string()
        }
    }).collect();
    formatted.join(", ")
}

fn haversine_mi(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let (r1, r2) = (lat1.to_radians(), lat2.to_radians());
    let dlat = (lat2 - lat1).to_radians();
    let dlon = (lon2 - lon1).to_radians();
    let a = (dlat / 2.0).sin().powi(2) + r1.cos() * r2.cos() * (dlon / 2.0).sin().powi(2);
    3958.8 * 2.0 * a.sqrt().asin()
}
