package org.mandala.launcher;

import android.content.Context;
import android.database.Cursor;
import android.database.sqlite.SQLiteDatabase;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.nio.charset.StandardCharsets;
import java.util.LinkedHashMap;
import java.util.LinkedHashSet;
import java.util.Map;
import java.util.Set;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;

/**
 * Reads a Nova Launcher .novabackup file (zip with nova.db inside) and writes
 * pinned apps and folders to nova_import.txt for the Rust launcher to load.
 */
public class NovaImporter {
    public static String importBackup(Context context) {
        try {
            File backup = findBackup(context);
            if (backup == null) {
                File dir = context.getExternalFilesDir(null);
                String where = dir != null ? dir.getAbsolutePath() : context.getFilesDir().getAbsolutePath();
                return "No .novabackup file found. Copy it to " + where + " and try again.";
            }
            File dbFile = extractDatabase(context, backup);
            if (dbFile == null) {
                return "No database found inside the Nova backup.";
            }

            Map<Long, String> folderNames = new LinkedHashMap<>();
            Map<String, Set<String>> folderApps = new LinkedHashMap<>();
            Set<String> pinned = new LinkedHashSet<>();

            SQLiteDatabase db = SQLiteDatabase.openDatabase(
                    dbFile.getAbsolutePath(), null, SQLiteDatabase.OPEN_READONLY);
            try {
                try (Cursor cursor = db.rawQuery("SELECT * FROM favorites", null)) {
                    int idIdx = cursor.getColumnIndex("_id");
                    int titleIdx = cursor.getColumnIndex("title");
                    int typeIdx = cursor.getColumnIndex("itemType");
                    if (idIdx >= 0 && typeIdx >= 0 && titleIdx >= 0) {
                        while (cursor.moveToNext()) {
                            if (cursor.getInt(typeIdx) != 2) {
                                continue;
                            }
                            String name = cleanFolderName(cursor.getString(titleIdx));
                            if (name.isEmpty()) {
                                name = "Folder";
                            }
                            long id = cursor.getLong(idIdx);
                            folderNames.put(id, name);
                            if (!folderApps.containsKey(name)) {
                                folderApps.put(name, new LinkedHashSet<>());
                            }
                        }
                    }
                }
                try (Cursor cursor = db.rawQuery("SELECT * FROM favorites", null)) {
                    int intentIdx = cursor.getColumnIndex("intent");
                    int containerIdx = cursor.getColumnIndex("container");
                    int typeIdx = cursor.getColumnIndex("itemType");
                    if (intentIdx >= 0 && containerIdx >= 0 && typeIdx >= 0) {
                        while (cursor.moveToNext()) {
                            if (cursor.getInt(typeIdx) != 0) {
                                continue;
                            }
                            String intent = cursor.isNull(intentIdx) ? "" : cursor.getString(intentIdx);
                            String packageName = extractPackage(intent);
                            if (packageName == null || packageName.isEmpty()) {
                                continue;
                            }
                            long container = cursor.getLong(containerIdx);
                            if (container == -100 || container == -101) {
                                pinned.add(packageName);
                            } else {
                                String folder = folderNames.get(container);
                                if (folder != null) {
                                    Set<String> apps = folderApps.get(folder);
                                    if (apps != null) {
                                        apps.add(packageName);
                                    }
                                }
                            }
                        }
                    }
                }
            } finally {
                db.close();
            }

            StringBuilder out = new StringBuilder();
            for (String packageName : pinned) {
                out.append("pinned=").append(packageName).append('\n');
            }
            int folderCount = 0;
            for (Map.Entry<String, Set<String>> entry : folderApps.entrySet()) {
                if (entry.getValue().isEmpty()) {
                    continue;
                }
                out.append("folder=").append(entry.getKey()).append('|');
                boolean first = true;
                for (String packageName : entry.getValue()) {
                    if (!first) {
                        out.append(',');
                    }
                    out.append(packageName);
                    first = false;
                }
                out.append('\n');
                folderCount++;
            }

            File target = new File(context.getFilesDir(), "nova_import.txt");
            try (FileOutputStream stream = new FileOutputStream(target)) {
                stream.write(out.toString().getBytes(StandardCharsets.UTF_8));
            }
            //noinspection ResultOfMethodCallIgnored
            dbFile.delete();
            return "Imported " + pinned.size() + " pinned apps and " + folderCount + " folders.";
        } catch (Exception error) {
            return "Nova import failed: " + error.getMessage();
        }
    }

    private static String cleanFolderName(String raw) {
        if (raw == null) {
            return "";
        }
        return raw.replace('|', ' ')
                .replace('=', ' ')
                .replace('\n', ' ')
                .replace('\r', ' ')
                .trim();
    }

    private static String extractPackage(String intent) {
        if (intent == null || intent.isEmpty()) {
            return null;
        }
        int componentIdx = intent.indexOf("component=");
        if (componentIdx >= 0) {
            String component = intent.substring(componentIdx + "component=".length());
            int end = component.indexOf(';');
            if (end >= 0) {
                component = component.substring(0, end);
            }
            int slash = component.indexOf('/');
            if (slash > 0) {
                return component.substring(0, slash);
            }
        }
        int packageIdx = intent.indexOf("package=");
        if (packageIdx >= 0) {
            String packageName = intent.substring(packageIdx + "package=".length());
            int end = packageName.indexOf(';');
            if (end >= 0) {
                packageName = packageName.substring(0, end);
            }
            return packageName;
        }
        if (intent.startsWith("ComponentInfo{")) {
            String inner = intent.substring("ComponentInfo{".length());
            int slash = inner.indexOf('/');
            if (slash > 0) {
                return inner.substring(0, slash);
            }
        }
        return null;
    }

    private static File findBackup(Context context) {
        File[] dirs = new File[]{context.getExternalFilesDir(null), context.getFilesDir()};
        for (File dir : dirs) {
            if (dir == null || !dir.exists()) {
                continue;
            }
            File[] files = dir.listFiles();
            if (files == null) {
                continue;
            }
            File best = null;
            for (File file : files) {
                if (file.isFile() && file.getName().toLowerCase().endsWith(".novabackup")) {
                    if (best == null || file.lastModified() > best.lastModified()) {
                        best = file;
                    }
                }
            }
            if (best != null) {
                return best;
            }
        }
        return null;
    }

    private static File extractDatabase(Context context, File backup) throws Exception {
        File out = new File(context.getCacheDir(), "nova_import.db");
        try (ZipInputStream zip = new ZipInputStream(new FileInputStream(backup))) {
            ZipEntry entry;
            while ((entry = zip.getNextEntry()) != null) {
                String name = entry.getName().toLowerCase();
                if (!entry.isDirectory() && name.endsWith(".db")) {
                    try (FileOutputStream stream = new FileOutputStream(out)) {
                        byte[] buffer = new byte[8192];
                        int read;
                        while ((read = zip.read(buffer)) > 0) {
                            stream.write(buffer, 0, read);
                        }
                    }
                    return out;
                }
            }
        }
        return null;
    }

}
