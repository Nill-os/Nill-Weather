use super::get_json;
use crate::models::Location;
use anyhow::{bail, Result};
use serde::Deserialize;

#[derive(Deserialize)]
struct Resp {
    results: Option<Vec<Item>>,
}
#[derive(Deserialize)]
struct Item {
    name: String,
    latitude: f64,
    longitude: f64,
    admin1: Option<String>,
    country_code: Option<String>,
}

pub fn parse_latlon(s: &str) -> Option<Location> {
    let (a, b) = s.split_once(',')?;
    let lat: f64 = a.trim().parse().ok()?;
    let lon: f64 = b.trim().parse().ok()?;
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return None;
    }
    Some(Location { name: format!("{lat:.4},{lon:.4}"), lat, lon })
}

fn enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

pub async fn search(c: &reqwest::Client, query: &str) -> Result<Vec<Location>> {
    search_n(c, query, 5).await
}

async fn search_n(c: &reqwest::Client, query: &str, count: u32) -> Result<Vec<Location>> {
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count={}&language=en&format=json",
        enc(query), count
    );
    let r: Resp = get_json(c, &url).await?;
    Ok(r.results
        .unwrap_or_default()
        .into_iter()
        .map(|i| {
            let mut n = i.name;
            if let Some(a) = i.admin1 {
                n = format!("{n}, {a}");
            }
            if let Some(cc) = i.country_code {
                n = format!("{n}, {cc}");
            }
            Location { name: n, lat: i.latitude, lon: i.longitude }
        })
        .collect())
}

pub async fn resolve(c: &reqwest::Client, q: &str) -> Result<Location> {
    if let Some(l) = parse_latlon(q) {
        return Ok(l);
    }
    let (city, hint) = if q.contains(',') {
        let c = q.split(',').next().unwrap_or(q).trim();
        let h = q.split(',').nth(1).map(|s| s.trim().to_lowercase());
        (c.to_string(), h)
    } else {
        let words: Vec<&str> = q.trim().split_whitespace().collect();
        if words.len() >= 2 {
            let last = words.last().unwrap();
            if last.len() == 2 && last.chars().all(|c| c.is_ascii_alphabetic()) {
                let city_part = words[..words.len()-1].join(" ");
                (city_part, Some(last.to_lowercase()))
            } else if let Some((city_part, state_hint)) = split_state_name(&words) {
                (city_part, Some(state_hint))
            } else {
                (q.trim().to_string(), None)
            }
        } else {
            (q.trim().to_string(), None)
        }
    };
    let mut res = search(c, &city).await?;
    if res.is_empty() {
        res = search(c, q.trim()).await?;
    }
    if res.is_empty() {
        bail!("no location found for \"{q}\"");
    }
    let hint_match = |results: &[Location], h: &str| -> Option<usize> {
        results.iter().position(|l| {
            let low = l.name.to_lowercase();
            low.split(", ").skip(1).any(|p| p == h || state_abbr(p) == h)
        })
    };
    if let Some(ref h) = hint {
        if let Some(i) = hint_match(&res, h) {
            return Ok(res.swap_remove(i));
        }
        let wide = search_n(c, &city, 20).await?;
        if let Some(i) = hint_match(&wide, h) {
            return Ok(wide.into_iter().nth(i).unwrap());
        }
        let abbr = STATE_NAMES.iter().find(|(f,_)| *f == h.as_str()).map(|(_,a)| *a).unwrap_or("");
        if !abbr.is_empty() {
            let combo = format!("{}, {}", city, abbr);
            let combo_res = search_n(c, &combo, 5).await?;
            if !combo_res.is_empty() {
                return Ok(combo_res.into_iter().next().unwrap());
            }
        }
    }
    Ok(res.swap_remove(0))
}

fn split_state_name(words: &[&str]) -> Option<(String, String)> {
    let low: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    for take in [2, 1] {
        if words.len() <= take { continue; }
        let tail: String = low[low.len()-take..].join(" ");
        if STATE_NAMES.iter().any(|(full, _)| *full == tail) {
            let city = words[..words.len()-take].join(" ");
            return Some((city, tail));
        }
    }
    None
}

const STATE_NAMES: &[(&str, &str)] = &[
    ("alabama","al"),("alaska","ak"),("arizona","az"),("arkansas","ar"),("california","ca"),
    ("colorado","co"),("connecticut","ct"),("delaware","de"),("florida","fl"),("georgia","ga"),
    ("hawaii","hi"),("idaho","id"),("illinois","il"),("indiana","in"),("iowa","ia"),
    ("kansas","ks"),("kentucky","ky"),("louisiana","la"),("maine","me"),("maryland","md"),
    ("massachusetts","ma"),("michigan","mi"),("minnesota","mn"),("mississippi","ms"),
    ("missouri","mo"),("montana","mt"),("nebraska","ne"),("nevada","nv"),("new hampshire","nh"),
    ("new jersey","nj"),("new mexico","nm"),("new york","ny"),("north carolina","nc"),
    ("north dakota","nd"),("ohio","oh"),("oklahoma","ok"),("oregon","or"),("pennsylvania","pa"),
    ("rhode island","ri"),("south carolina","sc"),("south dakota","sd"),("tennessee","tn"),
    ("texas","tx"),("utah","ut"),("vermont","vt"),("virginia","va"),("washington","wa"),
    ("west virginia","wv"),("wisconsin","wi"),("wyoming","wy"),
];

fn state_abbr(full: &str) -> String {
    STATE_NAMES.iter().find(|(f, _)| *f == full).map(|(_, a)| a.to_string()).unwrap_or_default()
}
