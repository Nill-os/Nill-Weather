use crate::models::*;
use chrono::NaiveDateTime;
use colored::{ColoredString, Colorize};

pub fn emoji(code: u32) -> (&'static str, &'static str) {
    match code {
        0 => ("☀️", "Clear"),
        1 => ("🌤️", "Mostly clear"),
        2 => ("⛅", "Partly cloudy"),
        3 => ("☁️", "Overcast"),
        45 | 48 => ("🌫️", "Fog"),
        51 | 53 | 55 => ("🌦️", "Drizzle"),
        56 | 57 => ("🌧️❄️", "Freezing drizzle"),
        61 => ("🌧️", "Light rain"),
        63 => ("🌧️", "Rain"),
        65 => ("🌧️", "Heavy rain"),
        66 | 67 => ("🌧️❄️", "Freezing rain"),
        71 | 73 | 75 => ("🌨️", "Snow"),
        77 => ("🌨️", "Snow grains"),
        80..=82 => ("🌧️", "Rain showers"),
        85 | 86 => ("🌨️", "Snow showers"),
        95 => ("⛈️", "Thunderstorm"),
        96 | 99 => ("⛈️", "Thunderstorm with hail"),
        _ => ("❔", "Unknown"),
    }
}

pub fn temp(t: f64) -> ColoredString {
    temp_w(t, 0)
}

pub fn temp_w(t: f64, w: usize) -> ColoredString {
    let s = format!("{:<w$}", format!("{:.0}°F", t), w = w);
    if t < 40.0 { s.blue() } else if t <= 80.0 { s.yellow() } else { s.red() }
}

pub fn header(s: &str) {
    println!("{}", s.white().bold());
}

pub fn compass(deg: f64) -> &'static str {
    const D: [&str; 16] = ["N","NNE","NE","ENE","E","ESE","SE","SSE","S","SSW","SW","WSW","W","WNW","NW","NNW"];
    D[(((deg % 360.0) / 22.5) + 0.5) as usize % 16]
}

pub fn aqi_info(a: f64) -> (&'static str, ColoredString) {
    let v = format!("{:.0}", a);
    match a as u32 {
        0..=50 => ("Good", v.green()),
        51..=100 => ("Moderate", v.yellow()),
        101..=150 => ("Unhealthy for sensitive groups", v.truecolor(255, 140, 0)),
        151..=200 => ("Unhealthy", v.red()),
        201..=300 => ("Very unhealthy", v.purple()),
        _ => ("Hazardous", v.truecolor(128, 0, 0)),
    }
}

pub fn clock(iso: &str) -> String {
    NaiveDateTime::parse_from_str(iso, "%Y-%m-%dT%H:%M")
        .map(|d| d.format("%-I:%M %p").to_string())
        .unwrap_or_else(|_| iso.to_string())
}

pub fn now(loc: &Location, c: &Current, today: Option<&Day>, aqi: Option<&Aqi>, obs: Option<&Observation>) {
    let (e, t) = emoji(c.code);
    header(&format!("Current conditions: {}", loc.name));
    println!("┌──────────────────────────────────────────┐");
    println!("  {} {}  {}", e, t, temp(c.temp));
    println!("  Feels like  {}", temp(c.feels));
    println!("  Humidity    {:.0}%", c.humidity);
    println!("  Cloud cover {:.0}%", c.cloud);
    println!("  Wind        {:.0} mph {}", c.wind, compass(c.wind_dir));
    println!("  Gusts       {:.0} mph", c.gusts);
    println!("  Dew point   {}", temp(c.dew));
    if let Some(v) = c.visibility_mi {
        println!("  Visibility  {:.1} mi", v);
    }
    println!("  Pressure    {:.2} inHg", c.pressure_hpa * 0.02953);
    println!("  Precip      {:.2} in", c.precip);
    if c.snowfall > 0.0 {
        println!("  Snow        {:.2} in", c.snowfall);
    }
    println!("  UV index    {:.1}", c.uv);
    if let Some(d) = today {
        println!("  Sunrise     {}", clock(&d.sunrise));
        println!("  Sunset      {}", clock(&d.sunset));
    }
    match aqi {
        Some(a) => {
            let (cat, v) = aqi_info(a.us_aqi);
            println!("  AQI         {} ({})", v, cat);
        }
        None => println!("  AQI         unavailable"),
    }
    if let Some(o) = obs {
        let tt = o.temp_f.map(|t| format!(" {:.0}°F", t)).unwrap_or_default();
        println!("  NWS {:<7} {}{}", o.station, o.text, tt);
    }
    println!("└──────────────────────────────────────────┘");
}

pub fn forecast(loc: &Location, days: &[Day]) {
    header(&format!("7-day forecast: {}", loc.name));
    println!("┌─────┬────────────┬───────────────────────────┬─────────────┬─────────────────┬──────────────────────┐");
    println!("│ Day │ Hi/Lo      │ Conditions                │ Precip      │ Sun             │ Wind / Sunshine      │");
    println!("├─────┼────────────┼───────────────────────────┼─────────────┼─────────────────┼──────────────────────┤");
    for d in days {
        let dn = chrono::NaiveDate::parse_from_str(&d.date, "%Y-%m-%d")
            .map(|x| x.format("%a").to_string())
            .unwrap_or_else(|_| d.date.clone());
        let (e, t) = emoji(d.code);
        let pp = d.precip_prob.map(|p| format!("{:.0}%", p)).unwrap_or_else(|| "-".into());
        let uv_str = if d.uv_max >= 6.0 {
            format!(" UV {:.0}", d.uv_max)
        } else {
            String::new()
        };
        let cond = format!("{} {}{}", e, t, uv_str);
        let wnd = match (d.wind_max, d.gust_max) {
            (Some(w), Some(g)) => format!("{:.0} (g {:.0}) mph", w, g),
            (Some(w), None) => format!("{:.0} mph", w),
            _ => "-".into(),
        };
        let sun = match d.sunshine_h {
            Some(h) if h > 0.0 => format!(" {:.1}h", h),
            _ => String::new(),
        };
        let wcol = format!("{}{}", wnd, sun);
        println!(
            "│ {:<3} │ {}/{} │ {:<27} │ {:>4} {:.2}in │ {} - {} │ {:<20} │",
            dn,
            temp_w(d.high, 4),
            temp_w(d.low, 5),
            cond,
            pp,
            d.precip,
            clock(&d.sunrise).replace(' ', ""),
            clock(&d.sunset).replace(' ', ""),
            wcol
        );
    }
    println!("└─────┴────────────┴───────────────────────────┴─────────────┴─────────────────┴──────────────────────┘");
}

pub fn hourly(loc: &Location, hs: &[&Hour]) {
    header(&format!("Hourly forecast: {}", loc.name));
    println!("┌──────────┬───────┬────────────────────────┬────────┬──────────────┬──────┐");
    println!("│ Time     │ Temp  │ Conditions            │ Precip │ Wind         │ Dew  │");
    println!("├──────────┼───────┼────────────────────────┼────────┼──────────────┼──────┤");
    for h in hs {
        let (e, t) = emoji(h.code);
        let pp = h.precip_prob.map(|p| format!("{:.0}%", p)).unwrap_or_else(|| "-".into());
        let ws = match h.gust {
            Some(g) if g - h.wind > 10.0 => format!("{:.0} g {:.0}", h.wind, g),
            _ => format!("{:.0}", h.wind),
        };
        let dew = h.dew.map(|d| format!("{:.0}°", d)).unwrap_or_else(|| "-".into());
        println!(
            "│ {:<8} │ {} │ {} {:<19} │ {:>5}  │ {:>9} mph │ {:>4} │",
            clock(&h.time),
            temp_w(h.temp, 5),
            e,
            t,
            pp,
            ws,
            dew
        );
    }
    println!("└──────────┴───────┴────────────────────────┴────────┴──────────────┴──────┘");
}

pub fn alerts(loc: &Location, al: &[Alert]) {
    header(&format!("Weather alerts: {}", loc.name));
    if al.is_empty() {
        println!("{}", "No active alerts.".green());
        return;
    }
    for a in al {
        let tag = format!("[{}] {}", a.severity, a.event);
        let tag = if a.event.contains("Warning") {
            tag.red().bold()
        } else if a.event.contains("Watch") {
            tag.yellow().bold()
        } else {
            tag.cyan().bold()
        };
        println!("╭─ {}", tag);
        println!("│ {}", a.headline);
        let mut d: String = a.description.split_whitespace().collect::<Vec<_>>().join(" ");
        if d.chars().count() > 400 {
            d = d.chars().take(400).collect::<String>() + "...";
        }
        println!("│ {}", d);
        println!("│ Effective: {}", a.effective);
        println!("╰─ Expires:   {}", a.expires);
    }
}

pub fn aqi(loc: &Location, a: &Aqi) {
    header(&format!("Air quality: {}", loc.name));
    let (cat, v) = aqi_info(a.us_aqi);
    println!("┌──────────────────────────────────────┐");
    println!("  US AQI    {}  {}", v.bold(), cat);
    println!("  PM2.5     {:.1} µg/m³", a.pm2_5);
    println!("  PM10      {:.1} µg/m³", a.pm10);
    println!("  Ozone     {:.1} µg/m³", a.ozone);
    println!("  NO2       {:.1} µg/m³", a.no2);
    println!("  CO        {:.1} µg/m³", a.co);
    println!("  SO2       {:.1} µg/m³", a.so2);
    println!("  Dust      {:.1} µg/m³", a.dust);
    println!("  UV index  {:.1}", a.uv);
    println!("└──────────────────────────────────────┘");
}

pub fn moon_phase(year: i32, month: u32, day: u32) -> (f64, &'static str, &'static str) {
    let r = year % 100;
    let r = (r % 19 * 11) % 30 + (day as i32) + (month as i32);
    let r = if month < 3 { r + 2 } else { r - 2 };
    let r = ((r % 30) + 30) % 30;
    let age = r as f64;
    let (name, emoji) = match r {
        0 => ("New Moon", "🌑"),
        1..=6 => ("Waxing Crescent", "🌒"),
        7 => ("First Quarter", "🌓"),
        8..=14 => ("Waxing Gibbous", "🌔"),
        15 => ("Full Moon", "🌕"),
        16..=21 => ("Waning Gibbous", "🌖"),
        22 => ("Last Quarter", "🌗"),
        23..=29 => ("Waning Crescent", "🌘"),
        _ => ("Unknown", "🌑"),
    };
    (age, name, emoji)
}

pub fn parse_dt(iso: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(iso, "%Y-%m-%dT%H:%M").ok()
}

pub fn astronomy(loc: &Location, d: &Day) {
    use chrono::{Datelike, Duration};
    header(&format!("Astronomy: {}", loc.name));
    println!("┌──────────────────────────────────────────┐");
    println!("  Sunrise      {}", clock(&d.sunrise));
    println!("  Sunset       {}", clock(&d.sunset));
    if let Some(s) = d.daylight_s {
        println!("  Daylight     {}h {:02}m", (s / 3600.0) as u32, ((s % 3600.0) / 60.0) as u32);
    }
    if let (Some(sr), Some(ss)) = (parse_dt(&d.sunrise), parse_dt(&d.sunset)) {
        let f = |t: NaiveDateTime| t.format("%-I:%M").to_string();
        println!(
            "  Golden hour  {}-{} {} / {}-{} {}",
            f(sr),
            f(sr + Duration::hours(1)),
            (sr + Duration::hours(1)).format("%p"),
            f(ss - Duration::hours(1)),
            f(ss),
            ss.format("%p")
        );
    }
    if let Ok(date) = chrono::NaiveDate::parse_from_str(&d.date, "%Y-%m-%d") {
        let (age, name, e) = moon_phase(date.year(), date.month(), date.day());
        println!("  Moon         {} {} (day {:.0})", e, name, age);
    }
    println!("  UV peak      {:.1}", d.uv_max);
    println!("└──────────────────────────────────────────┘");
}

pub fn summary_text(c: &Current, today: &Day, hours: &[Hour], now: &str) -> String {
    let (_, cond) = emoji(c.code);
    let mut parts = vec![format!("{} and {:.0}°F", cond, c.temp)];
    if let Some(h) = hours.iter().filter(|h| h.time.as_str() >= now).take(24).find(|h| h.precip_prob.unwrap_or(0.0) > 50.0) {
        let kind = if h.temp <= 32.0 { "snow" } else { "rain" };
        parts.push(format!("chance of {} after {}", kind, clock(&h.time)));
    }
    if c.gusts > 30.0 {
        parts.push("windy".into());
    }
    if c.temp < 32.0 {
        parts.push("below freezing".into());
    }
    if c.uv > 6.0 || today.uv_max > 6.0 {
        parts.push("high UV".into());
    }
    parts.push(format!("high {:.0}°F, low {:.0}°F", today.high, today.low));
    parts.join(", ")
}

pub fn summary(c: &Current, today: &Day, hours: &[Hour], now: &str) {
    println!("{}", summary_text(c, today, hours, now));
}

pub fn yesterday(loc: &Location, y: &Day, t: &Day) {
    header(&format!("Yesterday: {}", loc.name));
    let (e, name) = emoji(y.code);
    println!("Yesterday: High {:.0}°F, Low {:.0}°F, Rain {:.2} in, {} {}", y.high, y.low, y.precip, e, name);
    println!("Today: {:+.0}°F high, {:+.0}°F low", t.high - y.high, t.low - y.low);
}

pub fn week(loc: &Location, days: &[Day]) {
    header(&format!("Week at a glance: {}", loc.name));
    for d in days {
        let dn = chrono::NaiveDate::parse_from_str(&d.date, "%Y-%m-%d")
            .map(|x| x.format("%a").to_string())
            .unwrap_or_else(|_| d.date.clone());
        let (e, _) = emoji(d.code);
        let p = d.precip_prob.unwrap_or(0.0);
        let n = ((p / 10.0).round() as usize).min(10);
        println!(
            "  {}  {:.0}/{:.0}  {} {}{}  {:.0}%",
            dn, d.high, d.low, e, "█".repeat(n), "░".repeat(10 - n), p
        );
    }
}

pub fn drive(stops: &[(Location, Forecast, Vec<Alert>, f64)]) {
    for (i, (loc, fc, al, _eta)) in stops.iter().enumerate() {
        let label = if i == 0 { "Start" } else if i == stops.len() - 1 { "End" } else { "Waypoint" };
        let (e, desc) = emoji(fc.current.code);
        println!("{} {} — {e} {desc} {:.0}°F, wind {:.0} mph", label.bold(), loc.name.bold(), fc.current.temp, fc.current.wind);
        if !al.is_empty() {
            for a in al {
                println!("  ⚠ {} ({})", a.event, a.severity);
            }
        }
    }
}
