mod api;
mod config;
mod display;
mod json_out;
mod models;

use anyhow::{bail, Result};
use clap::{Parser, Subcommand};
use models::{Alert, Forecast, Location};

#[derive(Parser)]
#[command(name = "clime-rs", version, about = "Minimal weather CLI: NWS + Open-Meteo, no keys, no tracking")]
struct Cli {
    /// Output JSON instead of formatted text
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Current conditions
    Now { location: Option<String> },
    /// 7-day forecast
    Forecast { location: Option<String> },
    /// Hourly forecast
    Hourly {
        location: Option<String>,
        #[arg(long, default_value_t = 12)]
        hours: usize,
    },
    /// Active NWS alerts (US only)
    Alerts { location: Option<String> },
    /// Air quality
    Aqi { location: Option<String> },
    /// Sunrise, sunset, moon phase
    Astronomy { location: Option<String> },
    /// One-line summary
    Summary { location: Option<String> },
    /// Yesterday vs today
    Yesterday { location: Option<String> },
    /// Week at a glance
    Week { location: Option<String> },
    /// All home-screen data as JSON
    Home { location: Option<String> },
    /// Search locations (geocoding)
    Search { query: String },
    /// Weather along a drive route (A to B)
    Drive {
        from: String,
        to: String,
        #[arg(long, value_delimiter = '|')]
        via: Vec<String>,
    },
    /// Save default location (city name or lat,lon)
    SetLocation { name: String },
}

async fn locate(c: &reqwest::Client, arg: Option<String>) -> Result<Location> {
    match arg {
        Some(q) => api::geocode::resolve(c, &q).await,
        None => match config::load().default_location {
            Some(l) => Ok(l),
            None => bail!("no location given and no default saved. Try: clime-rs set-location \"Tacoma, WA\""),
        },
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();
    let c = api::client()?;
    match cli.cmd {
        Cmd::Now { location } => {
            let l = locate(&c, location).await?;
            let (f, a, o) = tokio::join!(
                api::open_meteo::forecast(&c, &l),
                api::open_meteo::air_quality(&c, &l),
                api::nws::observation(&c, &l)
            );
            let f = f?;
            let (a, o) = (a.ok(), o.ok());
            if cli.json { json_out::now(&l, &f.current, a.as_ref(), o.as_ref()); } else { display::now(&l, &f.current, f.days.first(), a.as_ref(), o.as_ref()); }
        }
        Cmd::Forecast { location } => {
            let l = locate(&c, location).await?;
            let f = api::open_meteo::forecast(&c, &l).await?;
            if cli.json { json_out::forecast(&l, &f.days); } else { display::forecast(&l, &f.days); }
        }
        Cmd::Hourly { location, hours } => {
            let l = locate(&c, location).await?;
            let f = api::open_meteo::forecast(&c, &l).await?;
            let now = chrono::Local::now().format("%Y-%m-%dT%H:00").to_string();
            let hs: Vec<_> = f.hours.iter().filter(|h| h.time >= now).take(hours).collect();
            if cli.json { json_out::hourly(&l, &hs); } else { display::hourly(&l, &hs); }
        }
        Cmd::Alerts { location } => {
            let l = locate(&c, location).await?;
            match api::nws::alerts(&c, &l).await {
                Ok(a) => if cli.json { json_out::alerts(&l, &a) } else { display::alerts(&l, &a) },
                Err(e) => bail!("{e:#}"),
            }
        }
        Cmd::Aqi { location } => {
            let l = locate(&c, location).await?;
            let a = api::open_meteo::air_quality(&c, &l).await?;
            if cli.json { json_out::aqi(&l, &a); } else { display::aqi(&l, &a); }
        }
        Cmd::Astronomy { location } => {
            let l = locate(&c, location).await?;
            let f = api::open_meteo::forecast(&c, &l).await?;
            if cli.json { json_out::astronomy(&l, &f.days[0]); } else { display::astronomy(&l, &f.days[0]); }
        }
        Cmd::Summary { location } => {
            let l = locate(&c, location).await?;
            let f = api::open_meteo::forecast(&c, &l).await?;
            let now = chrono::Local::now().format("%Y-%m-%dT%H:00").to_string();
            if cli.json { json_out::summary(&f.current, &f.days[0], &f.hours, &now); } else { display::summary(&f.current, &f.days[0], &f.hours, &now); }
        }
        Cmd::Yesterday { location } => {
            let l = locate(&c, location).await?;
            let f = api::open_meteo::with_yesterday(&c, &l).await?;
            if f.days.len() < 2 {
                bail!("no data for yesterday");
            }
            if cli.json { json_out::yesterday(&l, &f.days[0], &f.days[1]); } else { display::yesterday(&l, &f.days[0], &f.days[1]); }
        }
        Cmd::Week { location } => {
            let l = locate(&c, location).await?;
            let f = api::open_meteo::forecast(&c, &l).await?;
            if cli.json { json_out::week(&l, &f.days); } else { display::week(&l, &f.days); }
        }
        Cmd::Home { location } => {
            let l = locate(&c, location).await?;
            let (f, a, o, y) = tokio::join!(
                api::open_meteo::forecast(&c, &l),
                api::open_meteo::air_quality(&c, &l),
                api::nws::observation(&c, &l),
                api::open_meteo::with_yesterday(&c, &l)
            );
            let f = f?;
            let yd = y.ok().and_then(|y| if y.days.len() >= 2 { let d = &y.days[0]; Some((d.high, d.low, d.precip, d.code)) } else { None });
            let now = chrono::Local::now().format("%Y-%m-%dT%H:00").to_string();
            json_out::home(&l, &f, a.ok().as_ref(), o.ok().as_ref(), yd.as_ref(), &now);
        }
        Cmd::Search { query } => {
            let results = api::geocode::search(&c, &query).await?;
            if cli.json {
                json_out::search(&results);
            } else {
                if results.is_empty() {
                    println!("No results for \"{query}\"");
                } else {
                    for (i, l) in results.iter().enumerate() {
                        println!("{}. {} ({:.4}, {:.4})", i + 1, l.name, l.lat, l.lon);
                    }
                }
            }
        }
        Cmd::Drive { from, to, via } => {
            let mut from_loc = api::geocode::resolve(&c, &from).await?;
            let mut to_loc = api::geocode::resolve(&c, &to).await?;
            let is_coords = |n: &str| n.contains(',') && n.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-' || c == ',');
            if is_coords(&from_loc.name) {
                if let Ok(name) = api::nws::reverse_geocode(&c, from_loc.lat, from_loc.lon).await {
                    from_loc.name = name;
                }
            }
            if is_coords(&to_loc.name) {
                if let Ok(name) = api::nws::reverse_geocode(&c, to_loc.lat, to_loc.lon).await {
                    to_loc.name = name;
                }
            }
            let mut via_locs = Vec::new();
            for v in &via {
                let vl = api::geocode::resolve(&c, v).await?;
                via_locs.push(vl);
            }
            let mut route_pts: Vec<(f64, f64)> = vec![(from_loc.lat, from_loc.lon)];
            for vl in &via_locs {
                route_pts.push((vl.lat, vl.lon));
            }
            route_pts.push((to_loc.lat, to_loc.lon));

            let route_res = api::osrm::route(&c, &route_pts).await;

            let (sample_pts, distance_mi, duration_min, road_name) = match route_res {
                Ok(ri) => {
                    let drive_hours = ri.duration_min / 60.0;
                    let interval_min: f64 = if drive_hours > 5.0 { 60.0 } else { 30.0 };
                    let n_stops = (ri.duration_min / interval_min).ceil() as usize;
                    let n_stops = n_stops.max(2).min(20);
                    let pts = api::osrm::sample_along(&ri.coords, n_stops);
                    (pts, ri.distance_mi, ri.duration_min, ri.road_name)
                }
                Err(_) => {
                    let dlat = to_loc.lat - from_loc.lat;
                    let dlon = to_loc.lon - from_loc.lon;
                    let mid_lat = (from_loc.lat + to_loc.lat) / 2.0;
                    let lat_mi = dlat.abs() * 69.0;
                    let lon_mi = dlon.abs() * 69.0 * mid_lat.to_radians().cos();
                    let straight_mi = (lat_mi * lat_mi + lon_mi * lon_mi).sqrt();
                    let road_mi = straight_mi * 1.3;
                    let drive_hours = road_mi / 55.0;
                    let interval_min: f64 = if drive_hours > 5.0 { 60.0 } else { 30.0 };
                    let n_stops = (drive_hours * 60.0 / interval_min).ceil() as usize;
                    let n_stops = n_stops.max(2).min(20);
                    let mut pts = Vec::with_capacity(n_stops);
                    for i in 0..n_stops {
                        let t = i as f64 / (n_stops - 1) as f64;
                        pts.push((from_loc.lat + t * dlat, from_loc.lon + t * dlon));
                    }
                    (pts, road_mi, drive_hours * 60.0, String::new())
                }
            };

            let n = sample_pts.len();
            let mut waypoints: Vec<(Location, f64)> = Vec::with_capacity(n);
            for (i, &(lat, lon)) in sample_pts.iter().enumerate() {
                let eta = if n > 1 { duration_min * i as f64 / (n - 1) as f64 } else { 0.0 };
                if i == 0 {
                    waypoints.push((from_loc.clone(), eta));
                } else if i == n - 1 {
                    waypoints.push((to_loc.clone(), eta));
                } else {
                    let name = api::nws::reverse_geocode(&c, lat, lon).await
                        .unwrap_or_else(|_| format!("{:.2}, {:.2}", lat, lon));
                    waypoints.push((Location { name, lat, lon }, eta));
                }
            }

            let mut stops = Vec::new();
            for (wp, eta) in &waypoints {
                let (f, al) = tokio::join!(
                    api::open_meteo::forecast(&c, wp),
                    api::nws::alerts(&c, wp)
                );
                let f = f?;
                stops.push((wp.clone(), f, al.unwrap_or_default(), *eta));
            }
            let mut deduped: Vec<(Location, Forecast, Vec<Alert>, f64)> = Vec::new();
            for s in stops {
                if let Some(last) = deduped.last_mut() {
                    if last.0.name == s.0.name {
                        if s.2.len() > last.2.len() { *last = s; }
                        continue;
                    }
                }
                deduped.push(s);
            }
            if cli.json {
                json_out::drive_route(&from_loc, &to_loc, &deduped, distance_mi, duration_min, &road_name);
            } else {
                display::drive(&deduped);
            }
        }
        Cmd::SetLocation { name } => {
            let l = api::geocode::resolve(&c, &name).await?;
            let p = config::save(&config::Config { default_location: Some(l.clone()) })?;
            println!("Saved default location: {} ({:.4}, {:.4}) -> {}", l.name, l.lat, l.lon, p.display());
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}
