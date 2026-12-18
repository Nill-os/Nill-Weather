package com.nill.weather;

import android.app.Activity;
import android.graphics.Color;
import android.os.Bundle;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.webkit.JavascriptInterface;
import android.util.Log;
import android.webkit.ConsoleMessage;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import android.Manifest;
import android.content.pm.PackageManager;
import android.location.Address;
import android.location.Geocoder;
import android.location.Location;
import android.location.LocationListener;
import android.location.LocationManager;
import android.content.Intent;
import android.content.SharedPreferences;
import android.net.Uri;
import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.concurrent.TimeUnit;
import org.json.JSONObject;

public class MainActivity extends Activity {
    private static final int BG = Color.parseColor("#0f0c29");
    private static final int LOC_REQ = 1;
    private static final int APP_VERSION = 4;
    private static final String UPDATE_URL = "https://raw.githubusercontent.com/Nill-os/Nill-Weather/main/version.json";
    private WebView weatherView;
    private WebView mapView;
    private FrameLayout container;
    private boolean showingMap = false;
    private String currentLocation = "New York, NY";
    private double currentLat = 40.7128;
    private double currentLon = -74.0060;

    @Override
    protected void onCreate(Bundle b) {
        super.onCreate(b);
        getWindow().setStatusBarColor(Color.TRANSPARENT);
        getWindow().setNavigationBarColor(BG);
        getWindow().getDecorView().setSystemUiVisibility(
            View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN);

        container = new FrameLayout(this);
        container.setBackgroundColor(BG);

        weatherView = createWebView();
        mapView = createWebView();

        container.addView(weatherView, new FrameLayout.LayoutParams(-1, -1));
        container.addView(mapView, new FrameLayout.LayoutParams(-1, -1));
        mapView.setVisibility(View.GONE);

        setContentView(container);

        weatherView.addJavascriptInterface(new WeatherBridge(), "Android");
        mapView.addJavascriptInterface(new MapBridge(), "Android");

        if (checkSelfPermission(Manifest.permission.ACCESS_FINE_LOCATION)
                == PackageManager.PERMISSION_GRANTED) {
            detectGpsLocation();
        } else {
            requestPermissions(
                new String[]{Manifest.permission.ACCESS_FINE_LOCATION}, LOC_REQ);
        }
        weatherView.loadUrl("file:///android_asset/weather.html");
        checkForUpdate();
    }

    @Override
    public void onRequestPermissionsResult(int code, String[] perms, int[] results) {
        if (code == LOC_REQ && results.length > 0
                && results[0] == PackageManager.PERMISSION_GRANTED) {
            detectGpsLocation();
        }
    }

    @SuppressWarnings("MissingPermission")
    private void detectGpsLocation() {
        try {
            LocationManager lm = (LocationManager) getSystemService(LOCATION_SERVICE);
            Location loc = lm.getLastKnownLocation(LocationManager.GPS_PROVIDER);
            if (loc == null) loc = lm.getLastKnownLocation(LocationManager.NETWORK_PROVIDER);
            if (loc != null) {
                currentLat = loc.getLatitude();
                currentLon = loc.getLongitude();
                reverseGeocode(currentLat, currentLon);
            }
            lm.requestLocationUpdates(LocationManager.GPS_PROVIDER, 60000, 500,
                new LocationListener() {
                    public void onLocationChanged(Location l) {
                        currentLat = l.getLatitude();
                        currentLon = l.getLongitude();
                    }
                    public void onStatusChanged(String p, int s, android.os.Bundle e) {}
                    public void onProviderEnabled(String p) {}
                    public void onProviderDisabled(String p) {}
                });
        } catch (Exception e) {
            Log.d("NillWeather", "GPS error: " + e.getMessage());
        }
    }

    private void saveLocation() {
        SharedPreferences prefs = getSharedPreferences("nill_weather", MODE_PRIVATE);
        prefs.edit()
            .putString("location", currentLocation)
            .putFloat("lat", (float) currentLat)
            .putFloat("lon", (float) currentLon)
            .apply();
        WeatherWidget.updateWidgets(this);
    }

    private void reverseGeocode(double lat, double lon) {
        try {
            Geocoder gc = new Geocoder(this, Locale.US);
            List<Address> addrs = gc.getFromLocation(lat, lon, 1);
            if (addrs != null && !addrs.isEmpty()) {
                Address a = addrs.get(0);
                String city = a.getLocality();
                String state = a.getAdminArea();
                if (city != null && state != null) {
                    currentLocation = city + ", " + state;
                } else if (city != null) {
                    currentLocation = city;
                }
            }
        } catch (Exception e) {
            currentLocation = String.format(Locale.US, "%.4f,%.4f", lat, lon);
        }
        saveLocation();
    }

    private WebView createWebView() {
        WebView wv = new WebView(this);
        wv.setBackgroundColor(Color.TRANSPARENT);
        WebSettings ws = wv.getSettings();
        ws.setJavaScriptEnabled(true);
        ws.setDomStorageEnabled(true);
        ws.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);
        ws.setAllowFileAccess(true);
        wv.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onConsoleMessage(ConsoleMessage cm) {
                Log.d("NillWeather", cm.message() + " [" + cm.sourceId() + ":" + cm.lineNumber() + "]");
                return true;
            }
        });
        wv.setWebViewClient(new WebViewClient());
        wv.setOverScrollMode(View.OVER_SCROLL_NEVER);
        return wv;
    }

    private void showMap() {
        if (!showingMap) {
            showingMap = true;
            mapView.setAlpha(0f);
            mapView.setVisibility(View.VISIBLE);
            mapView.animate().alpha(1f).setDuration(250).start();
            mapView.loadUrl("file:///android_asset/map.html");
        }
    }

    private void hideMap() {
        if (showingMap) {
            showingMap = false;
            mapView.animate().alpha(0f).setDuration(200).withEndAction(new Runnable() {
                public void run() {
                    mapView.setVisibility(View.GONE);
                    mapView.evaluateJavascript("typeof cleanup==='function'&&cleanup()", null);
                }
            }).start();
        }
    }

    private String exec(String sub) {
        return execArgs(sub, currentLocation);
    }

    private String execArgs(String... args) {
        try {
            File bin = new File(getApplicationInfo().nativeLibraryDir, "libclime.so");
            if (!bin.exists()) return "{\"error\":\"Weather engine missing\"}";
            List<String> cmd = new ArrayList<String>();
            cmd.add(bin.getAbsolutePath());
            cmd.add("--json");
            for (String a : args) cmd.add(a);
            ProcessBuilder pb = new ProcessBuilder(cmd);
            pb.redirectErrorStream(true);
            pb.directory(getFilesDir());
            pb.environment().put("HOME", getFilesDir().getAbsolutePath());
            pb.environment().put("XDG_CONFIG_HOME", getFilesDir().getAbsolutePath());
            pb.environment().put("XDG_CACHE_HOME", getCacheDir().getAbsolutePath());
            pb.environment().put("TERM", "dumb");
            pb.environment().put("NO_COLOR", "1");
            final Process pr = pb.start();
            final StringBuilder sb = new StringBuilder();
            Thread rd = new Thread(new Runnable() {
                public void run() {
                    try {
                        BufferedReader r = new BufferedReader(
                            new InputStreamReader(pr.getInputStream(), "UTF-8"));
                        String line;
                        while ((line = r.readLine()) != null) sb.append(line).append('\n');
                    } catch (Exception e) {}
                }
            });
            rd.start();
            if (!pr.waitFor(45, TimeUnit.SECONDS)) {
                pr.destroyForcibly();
                rd.join(1000);
                return "{\"error\":\"Timed out\"}";
            }
            rd.join(2000);
            String s = sb.toString().trim();
            if (s.isEmpty()) return "{\"error\":\"No data\"}";
            if (s.charAt(0) != '{' && s.charAt(0) != '[')
                return "{\"error\":\"" + s.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", " ") + "\"}";
            return s;
        } catch (Exception e) {
            return "{\"error\":\"" + e.getMessage().replace("\"", "'") + "\"}";
        }
    }

    private static String jsStringLiteral(String s) {
        StringBuilder sb = new StringBuilder(s.length() + 16);
        sb.append('"');
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            switch (c) {
                case '\\': sb.append("\\\\"); break;
                case '"':  sb.append("\\\""); break;
                case '\n': sb.append("\\n");  break;
                case '\r': sb.append("\\r");  break;
                case '\t': sb.append("\\t");  break;
                default:   sb.append(c);
            }
        }
        sb.append('"');
        return sb.toString();
    }

    private void loadHome() {
        new Thread(new Runnable() {
            public void run() {
                final String json = exec("home");
                runOnUiThread(new Runnable() {
                    public void run() {
                        weatherView.evaluateJavascript(
                            "updateWeather(JSON.parse(" + jsStringLiteral(json) + "))", null);
                    }
                });
            }
        }).start();
    }

    private void loadSection(final String section) {
        new Thread(new Runnable() {
            public void run() {
                final String json = exec(section);
                runOnUiThread(new Runnable() {
                    public void run() {
                        weatherView.evaluateJavascript(
                            "updateSection(JSON.parse(" + jsStringLiteral(json) + "))", null);
                    }
                });
            }
        }).start();
    }

    @Override
    public void onBackPressed() {
        if (showingMap) { hideMap(); return; }
        weatherView.evaluateJavascript(
            "(function(){var o=document.getElementById('search-overlay');" +
            "if(o&&o.classList.contains('open')){o.classList.remove('open');return 'closed'}" +
            "return 'none'})()",
            new android.webkit.ValueCallback<String>() {
                public void onReceiveValue(String v) {
                    if (v != null && v.contains("closed")) return;
                    MainActivity.super.onBackPressed();
                }
            });
    }

    class WeatherBridge {
        @JavascriptInterface
        public void onReady() {
            loadHome();
        }

        @JavascriptInterface
        public void loadSection(String section) {
            if ("map".equals(section)) {
                runOnUiThread(new Runnable() {
                    public void run() { showMap(); }
                });
            } else {
                runOnUiThread(new Runnable() {
                    public void run() { hideMap(); }
                });
                if ("home".equals(section)) {
                    loadHome();
                } else if ("drive".equals(section) || "settings".equals(section)) {
                    // shown by JS, no data load
                } else {
                    MainActivity.this.loadSection(section);
                }
            }
        }

        @JavascriptInterface
        public double getLat() { return currentLat; }

        @JavascriptInterface
        public double getLon() { return currentLon; }

        @JavascriptInterface
        public void searchLocation(final String query) {
            new Thread(new Runnable() {
                public void run() {
                    final String json = execArgs("search", query);
                    runOnUiThread(new Runnable() {
                        public void run() {
                            weatherView.evaluateJavascript(
                                "updateSearch(JSON.parse(" + jsStringLiteral(json) + "))", null);
                        }
                    });
                }
            }).start();
        }

        @JavascriptInterface
        public void searchDriveInput(final String query, final String field) {
            new Thread(new Runnable() {
                public void run() {
                    final String json = execArgs("search", query);
                    runOnUiThread(new Runnable() {
                        public void run() {
                            weatherView.evaluateJavascript(
                                "updateDriveDropdown(" + jsStringLiteral(field) + ",JSON.parse(" + jsStringLiteral(json) + "))", null);
                        }
                    });
                }
            }).start();
        }

        @JavascriptInterface
        public void setLocation(final String name, final double lat, final double lon) {
            currentLocation = name;
            currentLat = lat;
            currentLon = lon;
            saveLocation();
            loadHome();
        }

        @JavascriptInterface
        public void useMyLocation() {
            if (checkSelfPermission(Manifest.permission.ACCESS_FINE_LOCATION)
                    != PackageManager.PERMISSION_GRANTED) {
                requestPermissions(
                    new String[]{Manifest.permission.ACCESS_FINE_LOCATION}, LOC_REQ);
                return;
            }
            new Thread(new Runnable() {
                public void run() {
                    detectGpsLocation();
                    loadHome();
                }
            }).start();
        }

        @JavascriptInterface
        public String getClipboard() {
            try {
                android.content.ClipboardManager cm = (android.content.ClipboardManager)
                    getSystemService(CLIPBOARD_SERVICE);
                if (cm != null && cm.hasPrimaryClip()) {
                    android.content.ClipData clip = cm.getPrimaryClip();
                    if (clip != null && clip.getItemCount() > 0) {
                        CharSequence t = clip.getItemAt(0).getText();
                        return t != null ? t.toString() : "";
                    }
                }
            } catch (Exception e) {}
            return "";
        }

        @JavascriptInterface
        public void saveSettings(String json) {
            try {
                SharedPreferences prefs = getSharedPreferences("nill_weather", MODE_PRIVATE);
                prefs.edit().putString("settings_json", json).apply();
                WeatherWidget.updateWidgets(MainActivity.this);
            } catch (Exception e) {}
        }

        @JavascriptInterface
        public String resolveShortUrl(String url) {
            try {
                java.net.HttpURLConnection con = (java.net.HttpURLConnection)
                    new java.net.URL(url).openConnection();
                con.setInstanceFollowRedirects(false);
                con.setConnectTimeout(5000);
                con.setReadTimeout(5000);
                con.setRequestMethod("HEAD");
                con.connect();
                String loc = con.getHeaderField("Location");
                con.disconnect();
                if (loc != null && !loc.isEmpty()) {
                    if (loc.contains("goo.gl") || loc.contains("maps.app")) {
                        return resolveShortUrl(loc);
                    }
                    return loc;
                }
            } catch (Exception e) {}
            return url;
        }

        @JavascriptInterface
        public void openUrl(String url) {
            Intent i = new Intent(Intent.ACTION_VIEW, Uri.parse(url));
            startActivity(i);
        }

        @JavascriptInterface
        public void loadDrive(final String from, final String to) {
            loadDriveVia(from, to, "");
        }

        @JavascriptInterface
        public void loadDriveVia(final String from, final String to, final String via) {
            new Thread(new Runnable() {
                public void run() {
                    String origin = (from == null || from.isEmpty()) ? currentLocation : from;
                    ArrayList<String> args = new ArrayList<>();
                    args.add("drive");
                    args.add(origin);
                    args.add(to);
                    if (via != null && !via.isEmpty()) {
                        args.add("--via");
                        args.add(via);
                    }
                    final String json = execArgs(args.toArray(new String[0]));
                    runOnUiThread(new Runnable() {
                        public void run() {
                            weatherView.evaluateJavascript(
                                "updateSection(JSON.parse(" + jsStringLiteral(json) + "))", null);
                        }
                    });
                }
            }).start();
        }
    }

    class MapBridge {
        @JavascriptInterface
        public void goBack() {
            runOnUiThread(new Runnable() {
                public void run() { hideMap(); }
            });
        }

        @JavascriptInterface
        public void onMapReady() {
            runOnUiThread(new Runnable() {
                public void run() {
                    mapView.evaluateJavascript(
                        "setLocation(" + currentLat + ", " + currentLon + ")", null);
                }
            });
            new Thread(new Runnable() {
                public void run() {
                    try {
                        final String json = exec("now");
                        org.json.JSONObject root = new org.json.JSONObject(json);
                        org.json.JSONObject c = root.optJSONObject("current");
                        if (c == null) return;
                        org.json.JSONObject wx = new org.json.JSONObject();
                        wx.put("temp", c.optDouble("temp", Double.NaN));
                        wx.put("wind_speed", c.optDouble("wind", Double.NaN));
                        double wd = c.optDouble("wind_dir", 0);
                        wx.put("wind_dir", wd);
                        String[] dirs = {"N","NNE","NE","ENE","E","ESE","SE","SSE","S","SSW","SW","WSW","W","WNW","NW","NNW"};
                        wx.put("wind_cardinal", dirs[(int)Math.round(wd / 22.5) % 16]);
                        wx.put("snow", c.optDouble("snowfall", 0));
                        final String wxJson = wx.toString();
                        runOnUiThread(new Runnable() {
                            public void run() {
                                mapView.evaluateJavascript(
                                    "setWeatherData(" + jsStringLiteral(wxJson) + ")", null);
                            }
                        });
                    } catch (Exception e) {
                        Log.d("NillWeather", "Map wx data: " + e.getMessage());
                    }
                }
            }).start();
        }
    }

    private void checkForUpdate() {
        new Thread(new Runnable() {
            public void run() {
                try {
                    java.net.URL url = new java.net.URL(UPDATE_URL);
                    java.net.HttpURLConnection c = (java.net.HttpURLConnection) url.openConnection();
                    c.setConnectTimeout(3000);
                    c.setReadTimeout(3000);
                    c.setRequestMethod("GET");
                    int code = c.getResponseCode();
                    if (code != 200) { c.disconnect(); return; }
                    BufferedReader r = new BufferedReader(new InputStreamReader(c.getInputStream()));
                    StringBuilder sb = new StringBuilder();
                    String line;
                    while ((line = r.readLine()) != null) sb.append(line);
                    r.close();
                    c.disconnect();
                    JSONObject j = new JSONObject(sb.toString());
                    int remote = j.optInt("version", 0);
                    final String apkUrl = j.optString("url", "");
                    final String notes = j.optString("notes", "New update available");
                    if (remote > APP_VERSION && apkUrl.length() > 0) {
                        runOnUiThread(new Runnable() {
                            public void run() {
                                String js = "showUpdateBanner(" + jsStringLiteral(notes) + ","
                                    + jsStringLiteral(apkUrl) + ")";
                                weatherView.evaluateJavascript(js, null);
                            }
                        });
                    }
                } catch (Exception e) {
                    Log.d("NillWeather", "Update check: " + e.getMessage());
                }
            }
        }).start();
    }
}
