<p align="center"><img src="docs/banner.svg" alt="Nill-Weather" width="100%"></p>

# Nill-Weather

A clean, ad-free Android weather app built from scratch. No tracking, no analytics, no API keys needed. All data comes from free public sources.

<p align="center">
  <img src="docs/screenshots/home.png" width="205" alt="Home">
  <img src="docs/screenshots/map.png" width="205" alt="Radar map">
  <img src="docs/screenshots/drive.png" width="205" alt="Drive weather">
  <img src="docs/screenshots/alerts.png" width="205" alt="Alerts">
</p>
<p align="center"><em>Home with current conditions, hourly and 7-day forecast; live radar map with RainViewer; drive route weather with per-town forecasts; and NWS alerts.</em></p>

## Features

- **Current conditions** from the nearest NWS station: temperature, feels like, humidity, wind, pressure, visibility, dew point.
- **Hourly forecast** with precipitation probability and weather icons.
- **7-day forecast** with high/low temperature bars.
- **Live radar map:** RainViewer precipitation overlay on OpenStreetMap tiles, with play/pause animation, timeline scrubber, and speed control.
- **Drive route weather:** enter origin and destination (or paste a Google Maps link) to see weather at each town along the route, with NWS alerts. Expandable alert details show headline, description, severity, and effective/expiry times.
- **Air quality index** with PM2.5, PM10, ozone, and NO2 breakdowns.
- **Sun and moon** rise/set times with moon phase.
- **GPS auto-location** on launch, with manual city search.
- **OTA updates:** checks for new versions on each launch, shows a banner when an update is available.
- **Zero cost:** every API is free and keyless. No account needed.

## Data sources

| Source | What it provides |
|---|---|
| [NWS](https://api.weather.gov) | Current observations, alerts, station data |
| [Open-Meteo](https://open-meteo.com) | Hourly + daily forecast, air quality, astronomy |
| [RainViewer](https://www.rainviewer.com/api.html) | Radar and satellite imagery |
| [OpenStreetMap](https://www.openstreetmap.org) | Map tiles |
| [OSRM](https://router.project-osrm.org) | Road routing for drive weather |

No API keys. No rate limits that matter for personal use. No cost.

## Install

1. Download **nill-weather.apk** from the [latest release](https://github.com/Nill-os/Nill-Weather/releases/latest).
2. Sideload on any Android 8+ device (arm64). Enable "Install from unknown sources" if prompted.
3. Grant location permission for GPS auto-detection (optional).

## Architecture

The app is a single-Activity Android app with a WebView UI. A Rust CLI binary (`libclime.so`) handles all API calls and data processing. The Activity calls the binary with subcommands (`home`, `search`, `drive`, `now`, `alerts`, `aqi`, `astro`) and feeds the JSON output to the HTML/JS frontend.

```
MainActivity.java          WebView UI (weather.html, map.html)
       │                              │
       ├─ WeatherBridge ──────────────┤  JS ↔ Java bridge
       ├─ MapBridge ──────────────────┤
       │                              │
       └─ execArgs("libclime.so", …)  │  Rust binary
              │                       │
              ├─ NWS API ─────────────┘
              ├─ Open-Meteo API
              ├─ RainViewer API
              └─ OSRM API
```

## Build from source

Requires Android SDK (build-tools 34, platform 34), JDK 8+, and a Rust cross-compilation toolchain for `aarch64-linux-android`.

```bash
# Build the Rust binary (from the rust/ directory)
cross build --release --target aarch64-linux-android
cp target/aarch64-linux-android/release/clime lib/arm64-v8a/libclime.so

# Build the APK
bash build.sh
```

The build script uses `aapt2`, `javac`, `d8`, `zipalign`, and `apksigner` directly. No Gradle.

## License

MIT
