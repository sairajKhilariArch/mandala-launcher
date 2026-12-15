package org.mandala.launcher;

import android.content.Context;
import android.util.Log;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.URLEncoder;
import java.nio.charset.StandardCharsets;

/**
 * Fetch current weather from Open-Meteo (no API key) on a background thread.
 * The result is cached in files/weather.txt for the Rust UI to read.
 */
public class WeatherHelper {
    private static final String TAG = "MandalaWeather";

    public static void refresh(Context context, String city) {
        if (context == null || city == null) {
            return;
        }
        final Context appContext = context.getApplicationContext();
        final String query = city.trim();
        if (query.isEmpty()) {
            return;
        }
        Thread thread = new Thread(() -> fetch(appContext, query), "mandala-weather");
        thread.setDaemon(true);
        thread.start();
    }

    private static void fetch(Context context, String city) {
        try {
            String geoUrl = "https://geocoding-api.open-meteo.com/v1/search?count=1&language=en&format=json&name="
                    + URLEncoder.encode(city, "UTF-8");
            JSONObject geo = new JSONObject(read(geoUrl));
            JSONArray results = geo.optJSONArray("results");
            if (results == null || results.length() == 0) {
                writeWeather(context, city, "", "City not found");
                return;
            }
            JSONObject place = results.getJSONObject(0);
            double latitude = place.getDouble("latitude");
            double longitude = place.getDouble("longitude");
            String name = place.optString("name", city);
            if (name == null || name.trim().isEmpty()) {
                name = city;
            }
            String forecastUrl = "https://api.open-meteo.com/v1/forecast?latitude="
                    + latitude + "&longitude=" + longitude
                    + "&current=temperature_2m,weather_code&timezone=auto";
            JSONObject forecast = new JSONObject(read(forecastUrl));
            JSONObject current = forecast.getJSONObject("current");
            int temperature = (int) Math.round(current.getDouble("temperature_2m"));
            int code = current.optInt("weather_code", -1);
            writeWeather(context, name, temperature + "\u00b0C", describe(code));
        } catch (Exception error) {
            Log.w(TAG, "Weather fetch failed: " + error.getMessage());
            writeWeather(context, city, "", "Unavailable");
        }
    }

    private static String read(String address) throws IOException {
        HttpURLConnection connection = null;
        try {
            URL url = new URL(address);
            connection = (HttpURLConnection) url.openConnection();
            connection.setConnectTimeout(10000);
            connection.setReadTimeout(10000);
            connection.setRequestProperty("User-Agent", "MandalaLauncher");
            int status = connection.getResponseCode();
            if (status < 200 || status >= 300) {
                throw new IOException("HTTP " + status);
            }
            StringBuilder out = new StringBuilder();
            try (BufferedReader reader = new BufferedReader(
                    new InputStreamReader(connection.getInputStream(), StandardCharsets.UTF_8))) {
                String line;
                while ((line = reader.readLine()) != null) {
                    out.append(line);
                }
            }
            return out.toString();
        } finally {
            if (connection != null) {
                connection.disconnect();
            }
        }
    }

    private static void writeWeather(Context context, String city, String temperature, String condition) {
        if (context == null) {
            return;
        }
        String safeCity = clean(city, 40);
        String safeTemp = clean(temperature, 12);
        String safeCondition = clean(condition, 40);
        if (safeCity.isEmpty()) {
            safeCity = "Weather";
        }
        if (safeCondition.isEmpty()) {
            safeCondition = "Unavailable";
        }
        File target = new File(context.getFilesDir(), "weather.txt");
        String text = "city=" + safeCity + "\n"
                + "temp=" + safeTemp + "\n"
                + "condition=" + safeCondition + "\n";
        try (FileOutputStream stream = new FileOutputStream(target)) {
            stream.write(text.getBytes(StandardCharsets.UTF_8));
        } catch (Exception error) {
            Log.w(TAG, "Could not save weather: " + error.getMessage());
        }
    }

    private static String clean(String text, int limit) {
        if (text == null) {
            return "";
        }
        String value = text.replace('\n', ' ').replace('\r', ' ').replace('=', ' ').trim();
        if (value.length() > limit) {
            value = value.substring(0, limit);
        }
        return value;
    }

    private static String describe(int code) {
        if (code == 0) {
            return "Clear sky";
        }
        if (code == 1) {
            return "Mainly clear";
        }
        if (code == 2) {
            return "Partly cloudy";
        }
        if (code == 3) {
            return "Overcast";
        }
        if (code == 45 || code == 48) {
            return "Fog";
        }
        if (code >= 51 && code <= 57) {
            return "Drizzle";
        }
        if (code >= 61 && code <= 67) {
            return "Rain";
        }
        if (code >= 71 && code <= 77) {
            return "Snow";
        }
        if (code >= 80 && code <= 82) {
            return "Rain showers";
        }
        if (code == 85 || code == 86) {
            return "Snow showers";
        }
        if (code >= 95 && code <= 99) {
            return "Thunderstorm";
        }
        return "Weather";
    }
}
