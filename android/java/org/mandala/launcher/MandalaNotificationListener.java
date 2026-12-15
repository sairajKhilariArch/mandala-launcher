package org.mandala.launcher;

import android.app.Notification;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;

import java.io.File;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;

/**
 * Listens for notifications and writes a small package=count file that the
 * Rust launcher reads to draw app badges.
 */
public class MandalaNotificationListener extends NotificationListenerService {
    @Override
    public void onListenerConnected() {
        super.onListenerConnected();
        writeCounts();
    }

    @Override
    public void onNotificationPosted(StatusBarNotification sbn) {
        writeCounts();
    }

    @Override
    public void onNotificationRemoved(StatusBarNotification sbn) {
        writeCounts();
    }

    private void writeCounts() {
        try {
            Map<String, Integer> counts = new HashMap<>();
            StatusBarNotification[] active = getActiveNotifications();
            if (active != null) {
                for (StatusBarNotification sbn : active) {
                    if (sbn == null || sbn.getNotification() == null) {
                        continue;
                    }
                    if ((sbn.getNotification().flags & Notification.FLAG_ONGOING_EVENT) != 0) {
                        continue;
                    }
                    String packageName = sbn.getPackageName();
                    if (packageName == null || packageName.equals(getPackageName())) {
                        continue;
                    }
                    Integer current = counts.get(packageName);
                    counts.put(packageName, current == null ? 1 : current + 1);
                }
            }

            StringBuilder out = new StringBuilder();
            for (Map.Entry<String, Integer> entry : counts.entrySet()) {
                out.append(entry.getKey()).append('=').append(entry.getValue()).append('\n');
            }

            File dir = getFilesDir();
            File target = new File(dir, "notif_counts.txt");
            File temp = new File(dir, "notif_counts.tmp");
            try (FileOutputStream stream = new FileOutputStream(temp)) {
                stream.write(out.toString().getBytes(StandardCharsets.UTF_8));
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
