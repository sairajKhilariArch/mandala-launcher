package org.mandala.launcher;

import android.app.Notification;
import android.os.Bundle;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;

/**
 * Listens for notifications and writes two small files the Rust launcher reads:
 * notif_counts.txt (package=count) and notif_previews.txt (package=latest text).
 */
public class MandalaNotificationListener extends NotificationListenerService {
    @Override
    public void onListenerConnected() {
        super.onListenerConnected();
        writeState();
    }

    @Override
    public void onNotificationPosted(StatusBarNotification sbn) {
        writeState();
    }

    @Override
    public void onNotificationRemoved(StatusBarNotification sbn) {
        writeState();
    }

    private static String extractPreview(Notification notification) {
        Bundle extras = notification.extras;
        if (extras == null) {
            return "";
        }
        CharSequence text = extras.getCharSequence(Notification.EXTRA_BIG_TEXT);
        if (text == null || text.length() == 0) {
            text = extras.getCharSequence(Notification.EXTRA_TEXT);
        }
        if (text == null || text.length() == 0) {
            text = extras.getCharSequence(Notification.EXTRA_TITLE);
        }
        if (text == null) {
            return "";
        }
        String preview = text.toString().replace('\n', ' ').replace('\r', ' ').trim();
        if (preview.length() > 80) {
            preview = preview.substring(0, 80);
        }
        return preview;
    }

    private void writeState() {
        try {
            Map<String, Integer> counts = new HashMap<>();
            Map<String, String> previews = new HashMap<>();
            Map<String, Long> latestTime = new HashMap<>();
            StatusBarNotification[] active = getActiveNotifications();
            if (active != null) {
                for (StatusBarNotification sbn : active) {
                    if (sbn == null || sbn.getNotification() == null) {
                        continue;
                    }
                    Notification notification = sbn.getNotification();
                    if ((notification.flags & Notification.FLAG_ONGOING_EVENT) != 0) {
                        continue;
                    }
                    String packageName = sbn.getPackageName();
                    if (packageName == null || packageName.equals(getPackageName())) {
                        continue;
                    }
                    Integer current = counts.get(packageName);
                    counts.put(packageName, current == null ? 1 : current + 1);

                    String preview = extractPreview(notification);
                    if (!preview.isEmpty()) {
                        Long previous = latestTime.get(packageName);
                        long postTime = sbn.getPostTime();
                        if (previous == null || postTime >= previous) {
                            previews.put(packageName, preview);
                            latestTime.put(packageName, postTime);
                        }
                    }
                }
            }

            StringBuilder countOut = new StringBuilder();
            for (Map.Entry<String, Integer> entry : counts.entrySet()) {
                countOut.append(entry.getKey()).append('=').append(entry.getValue()).append('\n');
            }
            StringBuilder previewOut = new StringBuilder();
            for (Map.Entry<String, String> entry : previews.entrySet()) {
                previewOut.append(entry.getKey()).append('=').append(entry.getValue()).append('\n');
            }
            writeFile("notif_counts.txt", countOut.toString());
            writeFile("notif_previews.txt", previewOut.toString());
        } catch (Exception ignored) {
        }
    }

    private void writeFile(String name, String content) {
        try {
            File dir = getFilesDir();
            File target = new File(dir, name);
            File temp = new File(dir, name + ".tmp");
            try (FileOutputStream stream = new FileOutputStream(temp)) {
                stream.write(content.getBytes(StandardCharsets.UTF_8));
            }
            if (target.exists()) {
                //noinspection ResultOfMethodCallIgnored
                target.delete();
            }
            //noinspection ResultOfMethodCallIgnored
            temp.renameTo(target);
        } catch (Exception ignored) {
        }
    }
}
