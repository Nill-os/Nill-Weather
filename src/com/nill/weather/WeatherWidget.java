package com.nill.weather;

import android.appwidget.AppWidgetManager;
import android.appwidget.AppWidgetProvider;
import android.content.Context;
import android.content.SharedPreferences;
import android.widget.RemoteViews;
import android.app.PendingIntent;
import android.content.Intent;
import android.util.Log;
import java.io.BufferedReader;
import java.io.File;
import java.io.InputStreamReader;
import java.util.ArrayList;
import java.util.concurrent.TimeUnit;
import org.json.JSONObject;
import org.json.JSONArray;

public class WeatherWidget extends AppWidgetProvider {

    private static final String[] EMOJI = new String[100];
    static {
        EMOJI[0]="☀️";EMOJI[1]="🌤️";EMOJI[2]="⛅";EMOJI[3]="☁️";
        EMOJI[45]="🌫️";EMOJI[48]="🌫️";
        EMOJI[51]="🌦️";EMOJI[53]="🌦️";EMOJI[55]="🌧️";
        EMOJI[56]="🌨️";EMOJI[57]="🌨️";
        EMOJI[61]="🌧️";EMOJI[63]="🌧️";EMOJI[65]="🌧️";
        EMOJI[66]="🌨️";EMOJI[67]="🌨️";
        EMOJI[71]="🌨️";EMOJI[73]="🌨️";EMOJI[75]="❄️";EMOJI[77]="❄️";
        EMOJI[80]="🌦️";EMOJI[81]="🌧️";EMOJI[82]="⛈️";
        EMOJI[85]="🌨️";EMOJI[86]="❄️";
        EMOJI[95]="⛈️";EMOJI[96]="⛈️";EMOJI[99]="⛈️";
    }

    private static String emoji(int code) {
        if (code >= 0 && code < EMOJI.length && EMOJI[code] != null) return EMOJI[code];
        return "🌡️";
    }

    @Override
    public void onUpdate(Context context, AppWidgetManager mgr, int[] ids) {
        for (int id : ids) {
            updateWidget(context, mgr, id);
        }
    }

    static void updateWidgets(Context ctx) {
        AppWidgetManager mgr = AppWidgetManager.getInstance(ctx);
        int[] ids = mgr.getAppWidgetIds(
            new android.content.ComponentName(ctx, WeatherWidget.class));
        for (int id : ids) {
            updateWidget(ctx, mgr, id);
        }
    }

    private static void updateWidget(final Context ctx, final AppWidgetManager mgr, final int id) {
        final RemoteViews loading = new RemoteViews(ctx.getPackageName(), R.layout.widget_weather);
        Intent intent = new Intent(ctx, MainActivity.class);
        PendingIntent pi = PendingIntent.getActivity(ctx, 0, intent,
            PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE);
        loading.setOnClickPendingIntent(R.id.widget_root, pi);
        mgr.updateAppWidget(id, loading);

        new Thread(new Runnable() {
            public void run() {
                try {
                    SharedPreferences prefs = ctx.getSharedPreferences(
                        "nill_weather", Context.MODE_PRIVATE);
                    String location = prefs.getString("location", "New York, NY");

                    String json = exec(ctx, location);
                    if (json == null || json.isEmpty()) return;

                    JSONObject d = new JSONObject(json);
                    if (d.has("error")) return;

                    boolean metric = false;
                    boolean use24h = false;
                    try {
                        String sJson = prefs.getString("settings_json", "");
                        if (!sJson.isEmpty()) {
                            JSONObject s = new JSONObject(sJson);
                            metric = "metric".equals(s.optString("units", "imperial"));
                            use24h = "24h".equals(s.optString("time", "12h"));
                        }
                    } catch (Exception e) {}

                    RemoteViews views = new RemoteViews(
                        ctx.getPackageName(), R.layout.widget_weather);

                    views.setOnClickPendingIntent(R.id.widget_root, pi);

                    JSONObject current = d.optJSONObject("current");
                    if (current != null) {
                        int code = current.optInt("code", 3);
                        views.setTextViewText(R.id.widget_icon, emoji(code));
                        double temp = current.optDouble("temp", 0);
                        views.setTextViewText(R.id.widget_temp,
                            convTemp(temp, metric) + "°");
                        views.setTextViewText(R.id.widget_condition,
                            current.optString("condition", ""));
                    }

                    views.setTextViewText(R.id.widget_location, location);

                    JSONArray days = d.optJSONArray("days");
                    if (days != null && days.length() > 0) {
                        JSONObject today = days.getJSONObject(0);
                        views.setTextViewText(R.id.widget_highlow,
                            "H:" + convTemp(today.optDouble("high", 0), metric)
                            + "° L:" + convTemp(today.optDouble("low", 0), metric) + "°");
                    }

                    JSONArray hours = d.optJSONArray("hours");
                    if (hours != null) {
                        int[] timeIds = {R.id.hr1_time, R.id.hr2_time, R.id.hr3_time,
                            R.id.hr4_time, R.id.hr5_time};
                        int[] iconIds = {R.id.hr1_icon, R.id.hr2_icon, R.id.hr3_icon,
                            R.id.hr4_icon, R.id.hr5_icon};
                        int[] tempIds = {R.id.hr1_temp, R.id.hr2_temp, R.id.hr3_temp,
                            R.id.hr4_temp, R.id.hr5_temp};
                        for (int i = 0; i < 5 && i < hours.length(); i++) {
                            JSONObject hr = hours.getJSONObject(i);
                            views.setTextViewText(timeIds[i], fmtHour(hr.optString("time", ""), i == 0, use24h));
                            views.setTextViewText(iconIds[i], emoji(hr.optInt("code", 3)));
                            views.setTextViewText(tempIds[i],
                                convTemp(hr.optDouble("temp", 0), metric) + "°");
                        }
                    }

                    mgr.updateAppWidget(id, views);
                } catch (Exception e) {
                    Log.d("NillWidget", "Update: " + e.getMessage());
                }
            }
        }).start();
    }

    private static long convTemp(double f, boolean metric) {
        if (metric) return Math.round((f - 32) * 5.0 / 9.0);
        return Math.round(f);
    }

    private static String fmtHour(String iso, boolean first, boolean use24h) {
        if (first) return "Now";
        try {
            int t = iso.indexOf('T');
            if (t < 0) return "";
            int h = Integer.parseInt(iso.substring(t + 1, t + 3));
            if (use24h) {
                int m = Integer.parseInt(iso.substring(t + 4, t + 6));
                return (h < 10 ? "0" : "") + h + ":" + (m < 10 ? "0" : "") + m;
            }
            int h12 = h % 12;
            if (h12 == 0) h12 = 12;
            return h12 + (h < 12 ? "AM" : "PM");
        } catch (Exception e) {
            return "";
        }
    }

    private static String exec(Context ctx, String location) {
        try {
            File bin = new File(ctx.getApplicationInfo().nativeLibraryDir, "libclime.so");
            if (!bin.exists()) return null;
            ArrayList<String> cmd = new ArrayList<String>();
            cmd.add(bin.getAbsolutePath());
            cmd.add("--json");
            cmd.add("home");
            cmd.add(location);
            ProcessBuilder pb = new ProcessBuilder(cmd);
            pb.redirectErrorStream(true);
            pb.directory(ctx.getFilesDir());
            pb.environment().put("HOME", ctx.getFilesDir().getAbsolutePath());
            pb.environment().put("XDG_CONFIG_HOME", ctx.getFilesDir().getAbsolutePath());
            pb.environment().put("XDG_CACHE_HOME", ctx.getCacheDir().getAbsolutePath());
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
            if (!pr.waitFor(30, TimeUnit.SECONDS)) {
                pr.destroyForcibly();
                rd.join(1000);
                return null;
            }
            rd.join(2000);
            String s = sb.toString().trim();
            if (s.isEmpty() || s.charAt(0) != '{') return null;
            return s;
        } catch (Exception e) {
            Log.d("NillWidget", "Exec: " + e.getMessage());
            return null;
        }
    }
}
