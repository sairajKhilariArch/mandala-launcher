package org.mandala.launcher;

import android.Manifest;
import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.database.Cursor;
import android.net.Uri;
import android.provider.ContactsContract;

/**
 * Small helper for contact search and dialing.
 */
public class ContactsHelper {
    public static boolean hasPermission(Context context) {
        return context.checkSelfPermission(Manifest.permission.READ_CONTACTS)
                == PackageManager.PERMISSION_GRANTED;
    }

    public static void requestPermission(Activity activity) {
        activity.requestPermissions(new String[]{Manifest.permission.READ_CONTACTS}, 1001);
    }

    public static String search(Context context, String query) {
        if (!hasPermission(context) || query == null || query.trim().isEmpty()) {
            return "";
        }
        StringBuilder out = new StringBuilder();
        String selection = ContactsContract.CommonDataKinds.Phone.DISPLAY_NAME + " LIKE ?";
        String[] args = new String[]{"%" + query.trim() + "%"};
        String[] projection = new String[]{
                ContactsContract.CommonDataKinds.Phone.DISPLAY_NAME,
                ContactsContract.CommonDataKinds.Phone.NUMBER
        };
        Cursor cursor = null;
        try {
            cursor = context.getContentResolver().query(
                    ContactsContract.CommonDataKinds.Phone.CONTENT_URI,
                    projection,
                    selection,
                    args,
                    ContactsContract.CommonDataKinds.Phone.DISPLAY_NAME + " ASC");
            if (cursor != null) {
                int nameIdx = cursor.getColumnIndex(ContactsContract.CommonDataKinds.Phone.DISPLAY_NAME);
                int numberIdx = cursor.getColumnIndex(ContactsContract.CommonDataKinds.Phone.NUMBER);
                int count = 0;
                while (cursor.moveToNext() && count < 5) {
                    String name = nameIdx >= 0 ? cursor.getString(nameIdx) : "";
                    String number = numberIdx >= 0 ? cursor.getString(numberIdx) : "";
                    if (name == null) {
                        name = "";
                    }
                    if (number == null) {
                        number = "";
                    }
                    name = name.replace('\n', ' ').replace('\r', ' ').replace('|', ' ').trim();
                    number = number.replace('\n', ' ').replace('\r', ' ').replace('|', ' ').trim();
                    if (number.isEmpty()) {
                        continue;
                    }
                    out.append(name.isEmpty() ? number : name).append('|').append(number).append('\n');
                    count++;
                }
            }
        } catch (Exception ignored) {
        } finally {
            if (cursor != null) {
                cursor.close();
            }
        }
        return out.toString();
    }

    public static void dial(Context context, String number) {
        try {
            Intent intent = new Intent(Intent.ACTION_DIAL, Uri.parse("tel:" + Uri.encode(number)));
            intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            context.startActivity(intent);
        } catch (Exception ignored) {
        }
    }
}
