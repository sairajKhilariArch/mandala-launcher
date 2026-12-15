//! Installed-app discovery and launching.
//!
//! On Android this talks to `PackageManager` through JNI. On desktop it
//! returns a fixed list so the UI can be developed without a device.

use std::collections::{HashMap, HashSet};

/// One launchable app, in the form the UI needs.
#[derive(Clone, Debug)]
pub struct AppData {
    pub package: String,
    pub label: String,
    pub activity: String,
}

/// One installed icon pack app.
#[derive(Clone, Debug)]
pub struct IconPack {
    pub package: String,
    pub label: String,
}

/// Map a quick-action id to the Android Settings intent action.
pub fn action_intent(id: &str) -> Option<&'static str> {
    match id {
        "wifi" => Some("android.settings.WIFI_SETTINGS"),
        "bluetooth" => Some("android.settings.BLUETOOTH_SETTINGS"),
        "display" => Some("android.settings.DISPLAY_SETTINGS"),
        "sound" => Some("android.settings.SOUND_SETTINGS"),
        "battery" => Some("android.intent.action.POWER_USAGE_SUMMARY"),
        "storage" => Some("android.settings.INTERNAL_STORAGE_SETTINGS"),
        "location" => Some("android.settings.LOCATION_SOURCE_SETTINGS"),
        "apps" => Some("android.settings.APPLICATION_SETTINGS"),
        "notifications" => Some("android.settings.NOTIFICATION_SETTINGS"),
        "notification_access" => Some("android.settings.ACTION_NOTIFICATION_LISTENER_SETTINGS"),
        "date" => Some("android.settings.DATE_SETTINGS"),
        "accessibility" => Some("android.settings.ACCESSIBILITY_SETTINGS"),
        "default_home" => Some("android.settings.HOME_SETTINGS"),
        _ => None,
    }
}

#[cfg(not(target_os = "android"))]
mod platform {
    use super::{AppData, IconPack};
    use std::collections::HashMap;

    const DEMO: &[(&str, &str)] = &[
        ("com.android.calculator", "Calculator"),
        ("com.android.calendar", "Calendar"),
        ("com.android.camera", "Camera"),
        ("com.android.contacts", "Contacts"),
        ("com.android.gallery", "Gallery"),
        ("com.android.maps", "Maps"),
        ("com.android.messages", "Messages"),
        ("com.android.music", "Music"),
        ("com.android.notes", "Notes"),
        ("com.android.settings", "Settings"),
        ("com.android.weather", "Weather"),
    ];

    pub fn list() -> Result<Vec<AppData>, String> {
        Ok(DEMO
            .iter()
            .map(|(package, label)| AppData {
                package: (*package).to_string(),
                label: (*label).to_string(),
                activity: String::new(),
            })
            .collect())
    }

    pub fn launch(package: &str) -> Result<(), String> {
        eprintln!("desktop preview: would launch {package}");
        Ok(())
    }

    pub fn launch_action(id: &str) -> Result<(), String> {
        eprintln!("desktop preview: would launch action {id}");
        Ok(())
    }

    pub fn lock_screen() -> Result<bool, String> {
        eprintln!("desktop preview: would lock the screen");
        Ok(true)
    }

    pub fn import_nova() -> Result<String, String> {
        Err("Nova import is only available on Android.".into())
    }

    pub fn contacts_permission_granted() -> bool {
        false
    }

    pub fn request_contacts_permission() {
        eprintln!("desktop preview: would request contacts permission");
    }

    pub fn search_contacts(_query: &str) -> Vec<(String, String)> {
        Vec::new()
    }

    pub fn dial_number(_number: &str) -> Result<(), String> {
        eprintln!("desktop preview: would dial");
        Ok(())
    }

    pub fn settings() -> Result<(), String> {
        eprintln!("desktop preview: would open app settings");
        Ok(())
    }

    pub fn open_notifications() -> Result<(), String> {
        eprintln!("desktop preview: would open notifications");
        Ok(())
    }

    pub fn open_notification_access() -> Result<(), String> {
        eprintln!("desktop preview: would open notification access settings");
        Ok(())
    }

    pub fn refresh_weather(_city: &str) -> Result<(), String> {
        eprintln!("desktop preview: would fetch weather");
        Ok(())
    }

    pub fn notification_access_enabled() -> bool {
        false
    }

    pub fn material_you_accent() -> Option<u32> {
        Some(0xFF8A_B4F8)
    }

    pub fn battery_level() -> Option<i32> {
        Some(84)
    }

    pub fn storage_free_gb() -> Option<f32> {
        Some(12.5)
    }

    pub fn load_icon_shape() -> i32 {
        if let Some(dir) = data_dir() {
            if let Ok(text) = std::fs::read_to_string(dir.join("config.txt")) {
                if let Ok(value) = text.trim().parse::<i32>() {
                    return value.clamp(0, 2);
                }
            }
        }
        0
    }

    pub fn save_icon_shape(shape: i32) -> Result<(), String> {
        if let Some(dir) = data_dir() {
            let _ = std::fs::create_dir_all(&dir);
            std::fs::write(dir.join("config.txt"), shape.to_string())
                .map_err(|error| format!("Could not save settings: {error}"))?;
        }
        Ok(())
    }

    pub fn load_density() -> i32 {
        if let Some(dir) = data_dir() {
            if let Ok(text) = std::fs::read_to_string(dir.join("density.txt")) {
                if let Ok(value) = text.trim().parse::<i32>() {
                    return value.clamp(0, 2);
                }
            }
        }
        1
    }

    pub fn save_density(density: i32) -> Result<(), String> {
        if let Some(dir) = data_dir() {
            let _ = std::fs::create_dir_all(&dir);
            std::fs::write(dir.join("density.txt"), density.to_string())
                .map_err(|error| format!("Could not save layout: {error}"))?;
        }
        Ok(())
    }

    pub fn load_theme() -> i32 {
        if let Some(dir) = data_dir() {
            if let Ok(text) = std::fs::read_to_string(dir.join("theme.txt")) {
                if let Ok(value) = text.trim().parse::<i32>() {
                    return value.clamp(0, 4);
                }
            }
        }
        0
    }

    pub fn save_theme(theme: i32) -> Result<(), String> {
        if let Some(dir) = data_dir() {
            let _ = std::fs::create_dir_all(&dir);
            std::fs::write(dir.join("theme.txt"), theme.to_string())
                .map_err(|error| format!("Could not save theme: {error}"))?;
        }
        Ok(())
    }

    pub fn list_icon_packs() -> Vec<IconPack> {
        Vec::new()
    }

    pub fn load_icon_pack() -> String {
        if let Some(dir) = data_dir() {
            if let Ok(text) = std::fs::read_to_string(dir.join("icon_pack.txt")) {
                return text.trim().to_string();
            }
        }
        String::new()
    }

    pub fn save_icon_pack(package: &str) -> Result<(), String> {
        if let Some(dir) = data_dir() {
            let _ = std::fs::create_dir_all(&dir);
            std::fs::write(dir.join("icon_pack.txt"), package)
                .map_err(|error| format!("Could not save icon pack: {error}"))?;
        }
        Ok(())
    }

    pub fn pack_icon_paths(_pack: &str, _apps: &[AppData]) -> HashMap<String, String> {
        HashMap::new()
    }

    pub fn data_dir() -> Option<std::path::PathBuf> {
        std::env::current_dir().ok()
    }

    pub fn backup_dir() -> Option<std::path::PathBuf> {
        data_dir()
    }
}

#[cfg(target_os = "android")]
mod platform {
    use super::{AppData, IconPack};
    use jni::objects::{JObject, JString, JValue};
    use jni::{JNIEnv, JavaVM};
    use std::collections::{HashMap, HashSet};

    const OWN_PACKAGE: &str = "org.mandala.launcher";

    /// Run `f` with the current Android Activity and a usable JNI environment.
    fn with_activity<T>(
        f: impl for<'local> FnOnce(&mut JNIEnv<'local>, &JObject<'local>) -> Result<T, String>,
    ) -> Result<T, String> {
        let context = ndk_context::android_context();
        // SAFETY: android-activity installs this VM and Activity before
        // `android_main` runs.
        let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }
            .map_err(|error| format!("Java VM unavailable: {error}"))?;
        let mut env = vm
            .attach_current_thread()
            .map_err(|error| format!("Java thread unavailable: {error}"))?;
        // SAFETY: the context holds a valid local reference to the Activity.
        let activity = unsafe { JObject::from_raw(context.context().cast()) };

        let result = f(&mut env, &activity);
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
            return Err("Android reported an error while reading apps.".into());
        }
        result
    }

    fn java_string(env: &mut JNIEnv<'_>, value: JObject<'_>) -> Result<String, String> {
        let text = JString::from(value);
        env.get_string(&text)
            .map(|value| value.into())
            .map_err(|error| format!("Java string: {error}"))
    }

    pub fn list() -> Result<Vec<AppData>, String> {
        with_activity(|env, activity| {
            let manager = env
                .call_method(
                    activity,
                    "getPackageManager",
                    "()Landroid/content/pm/PackageManager;",
                    &[],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("PackageManager: {error}"))?;

            let intent_class = env
                .find_class("android/content/Intent")
                .map_err(|error| format!("Intent class: {error}"))?;
            let intent = env
                .new_object(&intent_class, "()V", &[])
                .map_err(|error| format!("Intent: {error}"))?;
            let action = env
                .new_string("android.intent.action.MAIN")
                .map_err(|error| format!("Intent action: {error}"))?;
            let category = env
                .new_string("android.intent.category.LAUNCHER")
                .map_err(|error| format!("Intent category: {error}"))?;
            env.call_method(
                &intent,
                "setAction",
                "(Ljava/lang/String;)Landroid/content/Intent;",
                &[JValue::Object(&action)],
            )
            .map_err(|error| format!("Intent action: {error}"))?;
            env.call_method(
                &intent,
                "addCategory",
                "(Ljava/lang/String;)Landroid/content/Intent;",
                &[JValue::Object(&category)],
            )
            .map_err(|error| format!("Intent category: {error}"))?;

            let resolved = env
                .call_method(
                    &manager,
                    "queryIntentActivities",
                    "(Landroid/content/Intent;I)Ljava/util/List;",
                    &[JValue::Object(&intent), JValue::Int(0)],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Installed apps: {error}"))?;
            let count = env
                .call_method(&resolved, "size", "()I", &[])
                .and_then(|value| value.i())
                .map_err(|error| format!("Installed apps: {error}"))?;

            let mut apps = Vec::new();
            let mut seen = HashSet::new();
            for index in 0..count {
                let info = env
                    .call_method(
                        &resolved,
                        "get",
                        "(I)Ljava/lang/Object;",
                        &[JValue::Int(index)],
                    )
                    .and_then(|value| value.l())
                    .map_err(|error| format!("App entry: {error}"))?;
                let activity_info = env
                    .get_field(
                        &info,
                        "activityInfo",
                        "Landroid/content/pm/ActivityInfo;",
                    )
                    .and_then(|value| value.l())
                    .map_err(|error| format!("App entry: {error}"))?;
                let app_info = env
                    .get_field(
                        &activity_info,
                        "applicationInfo",
                        "Landroid/content/pm/ApplicationInfo;",
                    )
                    .and_then(|value| value.l())
                    .map_err(|error| format!("App entry: {error}"))?;
                let package_name = env
                    .get_field(
                        &app_info,
                        "packageName",
                        "Ljava/lang/String;",
                    )
                    .and_then(|value| value.l())
                    .map_err(|error| format!("App package: {error}"))?;
                let package = java_string(env, package_name)?;

                if package == OWN_PACKAGE || !seen.insert(package.clone()) {
                    continue;
                }

                let label_object = env
                    .call_method(
                        &manager,
                        "getApplicationLabel",
                        "(Landroid/content/pm/ApplicationInfo;)Ljava/lang/CharSequence;",
                        &[JValue::Object(&app_info)],
                    )
                    .and_then(|value| value.l())
                    .map_err(|error| format!("App label: {error}"))?;
                let label_string = env
                    .call_method(
                        &label_object,
                        "toString",
                        "()Ljava/lang/String;",
                        &[],
                    )
                    .and_then(|value| value.l())
                    .map_err(|error| format!("App label: {error}"))?;
                let label = java_string(env, label_string)?;
                let label = if label.trim().is_empty() {
                    package.clone()
                } else {
                    label
                };

                let activity_name = env
                    .get_field(
                        &activity_info,
                        "name",
                        "Ljava/lang/String;",
                    )
                    .and_then(|value| value.l())
                    .ok()
                    .and_then(|object| java_string(env, object).ok())
                    .unwrap_or_default();

                apps.push(AppData {
                    package,
                    label,
                    activity: activity_name,
                });
            }

            apps.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
            Ok(apps)
        })
    }

    pub fn launch(package: &str) -> Result<(), String> {
        with_activity(|env, activity| {
            let manager = env
                .call_method(
                    activity,
                    "getPackageManager",
                    "()Landroid/content/pm/PackageManager;",
                    &[],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("PackageManager: {error}"))?;

            // First try the standard launch intent.
            let name: JObject = env
                .new_string(package)
                .map_err(|error| format!("App name: {error}"))?
                .into();
            let mut intent = env
                .call_method(
                    &manager,
                    "getLaunchIntentForPackage",
                    "(Ljava/lang/String;)Landroid/content/Intent;",
                    &[JValue::Object(&name)],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Launch intent: {error}"))?;

            // Fall back to an explicit component intent when the standard one
            // is missing (some apps do not register a default launch intent).
            if intent.is_null() {
                let main_action = env.new_string("android.intent.action.MAIN").map_err(|e| format!("Intent: {e}"))?;
                let launcher_cat = env.new_string("android.intent.category.LAUNCHER").map_err(|e| format!("Intent: {e}"))?;
                let intent_class = env.find_class("android/content/Intent").map_err(|e| format!("Intent: {e}"))?;
                let fallback = env.new_object(&intent_class, "()V", &[]).map_err(|e| format!("Intent: {e}"))?;
                env.call_method(&fallback, "setAction", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&main_action)]).map_err(|e| format!("Intent: {e}"))?;
                env.call_method(&fallback, "addCategory", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&launcher_cat)]).map_err(|e| format!("Intent: {e}"))?;

                let resolved = env
                    .call_method(&manager, "queryIntentActivities", "(Landroid/content/Intent;I)Ljava/util/List;", &[JValue::Object(&fallback), JValue::Int(0)])
                    .and_then(|v| v.l())
                    .map_err(|e| format!("Installed apps: {e}"))?;
                let count = env.call_method(&resolved, "size", "()I", &[]).and_then(|v| v.i()).map_err(|e| format!("Installed apps: {e}"))?;

                for index in 0..count {
                    let info = env.call_method(&resolved, "get", "(I)Ljava/lang/Object;", &[JValue::Int(index)]).and_then(|v| v.l()).map_err(|e| format!("App entry: {e}"))?;
                    let activity_info = env.get_field(&info, "activityInfo", "Landroid/content/pm/ActivityInfo;").and_then(|v| v.l()).map_err(|e| format!("App entry: {e}"))?;
                    let app_info = env.get_field(&activity_info, "applicationInfo", "Landroid/content/pm/ApplicationInfo;").and_then(|v| v.l()).map_err(|e| format!("App entry: {e}"))?;
                    let pkg_obj = env.get_field(&app_info, "packageName", "Ljava/lang/String;").and_then(|v| v.l()).map_err(|e| format!("App package: {e}"))?;
                    let pkg = java_string(env, pkg_obj)?;
                    if pkg != package {
                        continue;
                    }
                    let class_obj = env.get_field(&activity_info, "name", "Ljava/lang/String;").and_then(|v| v.l()).map_err(|e| format!("App activity: {e}"))?;
                    let class_name = java_string(env, class_obj)?;

                    let component_class = env.find_class("android/content/ComponentName").map_err(|e| format!("ComponentName: {e}"))?;
                    let pkg_str = env.new_string(package).map_err(|e| format!("ComponentName: {e}"))?;
                    let cls_str = env.new_string(&class_name).map_err(|e| format!("ComponentName: {e}"))?;
                    let component = env.new_object(&component_class, "(Ljava/lang/String;Ljava/lang/String;)V", &[JValue::Object(&pkg_str), JValue::Object(&cls_str)]).map_err(|e| format!("ComponentName: {e}"))?;

                    let explicit = env.new_object(&intent_class, "()V", &[]).map_err(|e| format!("Intent: {e}"))?;
                    env.call_method(&explicit, "setComponent", "(Landroid/content/ComponentName;)Landroid/content/Intent;", &[JValue::Object(&component)]).map_err(|e| format!("Intent: {e}"))?;
                    let flag: i32 = 0x1000_0000; // FLAG_ACTIVITY_NEW_TASK
                    env.call_method(&explicit, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(flag)]).map_err(|e| format!("Intent: {e}"))?;
                    intent = explicit;
                    break;
                }
            }

            if intent.is_null() {
                return Err(format!("{package} cannot be opened."));
            }
            // Make sure the launched app starts in its own task.
            let flag: i32 = 0x1000_0000; // FLAG_ACTIVITY_NEW_TASK
            let _ = env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(flag)]);

            env.call_method(
                activity,
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[JValue::Object(&intent)],
            )
            .map_err(|error| format!("Could not open {package}: {error}"))?;
            Ok(())
        })
    }

    pub fn launch_action(id: &str) -> Result<(), String> {
        let Some(action_text) = super::action_intent(id) else {
            return Err("Unknown quick action.".into());
        };
        with_activity(|env, activity| {
            let action = env
                .new_string(action_text)
                .map_err(|error| format!("Intent: {error}"))?;
            let intent_class = env
                .find_class("android/content/Intent")
                .map_err(|error| format!("Intent: {error}"))?;
            let intent = env
                .new_object(&intent_class, "(Ljava/lang/String;)V", &[JValue::Object(&action)])
                .map_err(|error| format!("Intent: {error}"))?;
            let flag: i32 = 0x1000_0000;
            let _ = env.call_method(
                &intent,
                "addFlags",
                "(I)Landroid/content/Intent;",
                &[JValue::Int(flag)],
            );
            env.call_method(
                activity,
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[JValue::Object(&intent)],
            )
            .map_err(|error| format!("Could not open settings: {error}"))?;
            Ok(())
        })
    }

    pub fn lock_screen() -> Result<bool, String> {
        with_activity(|env, activity| {
            let service_class = env
                .find_class("org/mandala/launcher/MandalaAccessibilityService")
                .map_err(|error| format!("Lock: {error}"))?;
            let can_lock = env
                .call_static_method(&service_class, "canLock", "()Z", &[])
                .and_then(|value| value.z())
                .unwrap_or(false);
            if can_lock {
                let locked = env
                    .call_static_method(&service_class, "lockScreen", "()Z", &[])
                    .and_then(|value| value.z())
                    .unwrap_or(false);
                if locked {
                    return Ok(true);
                }
            }
            let action = env
                .new_string("android.settings.ACCESSIBILITY_SETTINGS")
                .map_err(|error| format!("Lock: {error}"))?;
            let intent_class = env
                .find_class("android/content/Intent")
                .map_err(|error| format!("Lock: {error}"))?;
            let intent = env
                .new_object(&intent_class, "(Ljava/lang/String;)V", &[JValue::Object(&action)])
                .map_err(|error| format!("Lock: {error}"))?;
            let flag: i32 = 0x1000_0000;
            let _ = env.call_method(
                &intent,
                "addFlags",
                "(I)Landroid/content/Intent;",
                &[JValue::Int(flag)],
            );
            env.call_method(
                activity,
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[JValue::Object(&intent)],
            )
            .map_err(|error| format!("Could not open accessibility settings: {error}"))?;
            Ok(false)
        })
    }

    pub fn contacts_permission_granted() -> bool {
        with_activity(|env, activity| {
            let class = env
                .find_class("org/mandala/launcher/ContactsHelper")
                .map_err(|error| format!("Contacts: {error}"))?;
            let granted = env
                .call_static_method(
                    &class,
                    "hasPermission",
                    "(Landroid/content/Context;)Z",
                    &[JValue::Object(activity)],
                )
                .and_then(|value| value.z())
                .unwrap_or(false);
            Ok(granted)
        })
        .unwrap_or(false)
    }

    pub fn request_contacts_permission() {
        let _ = with_activity(|env, activity| {
            let class = env
                .find_class("org/mandala/launcher/ContactsHelper")
                .map_err(|error| format!("Contacts: {error}"))?;
            env.call_static_method(
                &class,
                "requestPermission",
                "(Landroid/app/Activity;)V",
                &[JValue::Object(activity)],
            )
            .map_err(|error| format!("Contacts: {error}"))?;
            Ok(())
        });
    }

    pub fn search_contacts(query: &str) -> Vec<(String, String)> {
        let mut contacts = Vec::new();
        let result = with_activity(|env, activity| {
            let class = env
                .find_class("org/mandala/launcher/ContactsHelper")
                .map_err(|error| format!("Contacts: {error}"))?;
            let query_string = env
                .new_string(query)
                .map_err(|error| format!("Contacts: {error}"))?;
            let text_obj = env
                .call_static_method(
                    &class,
                    "search",
                    "(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;",
                    &[JValue::Object(activity), JValue::Object(&query_string)],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Contacts: {error}"))?;
            if text_obj.is_null() {
                return Ok(String::new());
            }
            java_string(env, text_obj)
        });
        if let Ok(text) = result {
            for line in text.lines() {
                if let Some((name, number)) = line.split_once('|') {
                    contacts.push((name.trim().to_string(), number.trim().to_string()));
                }
            }
        }
        contacts
    }

    pub fn dial_number(number: &str) -> Result<(), String> {
        with_activity(|env, activity| {
            let class = env
                .find_class("org/mandala/launcher/ContactsHelper")
                .map_err(|error| format!("Contacts: {error}"))?;
            let number_string = env
                .new_string(number)
                .map_err(|error| format!("Contacts: {error}"))?;
            env.call_static_method(
                &class,
                "dial",
                "(Landroid/content/Context;Ljava/lang/String;)V",
                &[JValue::Object(activity), JValue::Object(&number_string)],
            )
            .map_err(|error| format!("Could not open dialer: {error}"))?;
            Ok(())
        })
    }

    pub fn import_nova() -> Result<String, String> {
        with_activity(|env, activity| {
            let class = env
                .find_class("org/mandala/launcher/NovaImporter")
                .map_err(|error| format!("Nova import: {error}"))?;
            let message = env
                .call_static_method(
                    &class,
                    "importBackup",
                    "(Landroid/content/Context;)Ljava/lang/String;",
                    &[JValue::Object(activity)],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Nova import: {error}"))?;
            if message.is_null() {
                return Err("Nova import failed.".into());
            }
            java_string(env, message)
        })
    }

    pub fn settings() -> Result<(), String> {
        with_activity(|env, activity| {
            let pkg_obj = env
                .call_method(activity, "getPackageName", "()Ljava/lang/String;", &[])
                .and_then(|value| value.l())
                .map_err(|error| format!("Package: {error}"))?;
            let pkg = java_string(env, pkg_obj)?;
            let uri_text = format!("package:{}", pkg);
            let uri_string = env
                .new_string(&uri_text)
                .map_err(|error| format!("Uri: {error}"))?;
            let uri_class = env
                .find_class("android/net/Uri")
                .map_err(|error| format!("Uri: {error}"))?;
            let uri = env
                .call_static_method(
                    &uri_class,
                    "parse",
                    "(Ljava/lang/String;)Landroid/net/Uri;",
                    &[JValue::Object(&uri_string)],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Uri: {error}"))?;
            let action = env
                .new_string("android.settings.APPLICATION_DETAILS_SETTINGS")
                .map_err(|error| format!("Intent: {error}"))?;
            let intent_class = env
                .find_class("android/content/Intent")
                .map_err(|error| format!("Intent: {error}"))?;
            let intent = env
                .new_object(
                    &intent_class,
                    "(Ljava/lang/String;Landroid/net/Uri;)V",
                    &[JValue::Object(&action), JValue::Object(&uri)],
                )
                .map_err(|error| format!("Intent: {error}"))?;
            let flag: i32 = 0x1000_0000; // FLAG_ACTIVITY_NEW_TASK
            let _ = env.call_method(
                &intent,
                "addFlags",
                "(I)Landroid/content/Intent;",
                &[JValue::Int(flag)],
            );
            env.call_method(
                activity,
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[JValue::Object(&intent)],
            )
            .map_err(|error| format!("Could not open settings: {error}"))?;
            Ok(())
        })
    }

    pub fn open_notifications() -> Result<(), String> {
        with_activity(|env, activity| {
            let service_name = env
                .new_string("statusbar")
                .map_err(|error| format!("Service: {error}"))?;
            let service = env
                .call_method(
                    activity,
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[jni::objects::JValue::Object(&service_name)],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Service: {error}"))?;
            env.call_method(&service, "expandNotificationsPanel", "()V", &[])
                .map_err(|error| format!("Notifications: {error}"))?;
            Ok(())
        })
    }

    pub fn refresh_weather(city: &str) -> Result<(), String> {
        with_activity(|env, activity| {
            let class = env
                .find_class("org/mandala/launcher/WeatherHelper")
                .map_err(|error| format!("Weather: {error}"))?;
            let city_string = env
                .new_string(city)
                .map_err(|error| format!("Weather: {error}"))?;
            env.call_static_method(
                &class,
                "refresh",
                "(Landroid/content/Context;Ljava/lang/String;)V",
                &[JValue::Object(activity), JValue::Object(&city_string)],
            )
            .map_err(|error| format!("Weather: {error}"))?;
            Ok(())
        })
    }

    pub fn open_notification_access() -> Result<(), String> {
        with_activity(|env, activity| {
            let action = env
                .new_string("android.settings.ACTION_NOTIFICATION_LISTENER_SETTINGS")
                .map_err(|error| format!("Intent: {error}"))?;
            let intent_class = env
                .find_class("android/content/Intent")
                .map_err(|error| format!("Intent: {error}"))?;
            let intent = env
                .new_object(&intent_class, "(Ljava/lang/String;)V", &[JValue::Object(&action)])
                .map_err(|error| format!("Intent: {error}"))?;
            let flag: i32 = 0x1000_0000;
            let _ = env.call_method(
                &intent,
                "addFlags",
                "(I)Landroid/content/Intent;",
                &[JValue::Int(flag)],
            );
            env.call_method(
                activity,
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[JValue::Object(&intent)],
            )
            .map_err(|error| format!("Could not open notification access: {error}"))?;
            Ok(())
        })
    }

    pub fn notification_access_enabled() -> bool {
        with_activity(|env, activity| {
            let resolver = env
                .call_method(
                    activity,
                    "getContentResolver",
                    "()Landroid/content/ContentResolver;",
                    &[],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Resolver: {error}"))?;
            let settings_class = env
                .find_class("android/provider/Settings$Secure")
                .map_err(|error| format!("Settings: {error}"))?;
            let key = env
                .new_string("enabled_notification_listeners")
                .map_err(|error| format!("Settings: {error}"))?;
            let value = env
                .call_static_method(
                    &settings_class,
                    "getString",
                    "(Landroid/content/ContentResolver;Ljava/lang/String;)Ljava/lang/String;",
                    &[JValue::Object(&resolver), JValue::Object(&key)],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Settings: {error}"))?;
            if value.is_null() {
                return Ok(false);
            }
            let text = java_string(env, value)?;
            Ok(text.contains(OWN_PACKAGE))
        })
        .unwrap_or(false)
    }

    pub fn material_you_accent() -> Option<u32> {
        with_activity(|env, activity| {
            let service_name = env
                .new_string("wallpaper")
                .map_err(|error| format!("Wallpaper: {error}"))?;
            if let Ok(manager) = env
                .call_method(
                    activity,
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[JValue::Object(&service_name)],
                )
                .and_then(|value| value.l())
            {
                if !manager.is_null() {
                    if let Ok(colors) = env
                        .call_method(
                            &manager,
                            "getWallpaperColors",
                            "(I)Landroid/app/WallpaperColors;",
                            &[JValue::Int(1)],
                        )
                        .and_then(|value| value.l())
                    {
                        if !colors.is_null() {
                            if let Ok(primary) = env
                                .call_method(
                                    &colors,
                                    "getPrimaryColor",
                                    "()Landroid/graphics/Color;",
                                    &[],
                                )
                                .and_then(|value| value.l())
                            {
                                if !primary.is_null() {
                                    if let Ok(argb) = env
                                        .call_method(&primary, "toArgb", "()I", &[])
                                        .and_then(|value| value.i())
                                    {
                                        return Ok(Some((argb as u32) | 0xFF00_0000));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            clear_exception(env);
            let resources = env
                .call_method(
                    activity,
                    "getResources",
                    "()Landroid/content/res/Resources;",
                    &[],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Resources: {error}"))?;
            let res_name = env
                .new_string("system_accent1_500")
                .map_err(|error| format!("Color: {error}"))?;
            let res_type = env
                .new_string("color")
                .map_err(|error| format!("Color: {error}"))?;
            let res_pack = env
                .new_string("android")
                .map_err(|error| format!("Color: {error}"))?;
            let id = env
                .call_method(
                    &resources,
                    "getIdentifier",
                    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
                    &[
                        JValue::Object(&res_name),
                        JValue::Object(&res_type),
                        JValue::Object(&res_pack),
                    ],
                )
                .and_then(|value| value.i())
                .unwrap_or(0);
            if id != 0 {
                if let Ok(color) = env
                    .call_method(&resources, "getColor", "(I)I", &[JValue::Int(id)])
                    .and_then(|value| value.i())
                {
                    return Ok(Some((color as u32) | 0xFF00_0000));
                }
            }
            clear_exception(env);
            Ok(None)
        })
        .ok()
        .flatten()
    }

    pub fn battery_level() -> Option<i32> {
        with_activity(|env, activity| {
            let service_name = env
                .new_string("batterymanager")
                .map_err(|error| format!("Battery: {error}"))?;
            let service = env
                .call_method(
                    activity,
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[jni::objects::JValue::Object(&service_name)],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Battery: {error}"))?;
            if service.is_null() {
                return Ok(None);
            }
            let capacity = env
                .call_method(&service, "getIntProperty", "(I)I", &[jni::objects::JValue::Int(4)])
                .and_then(|value| value.i())
                .unwrap_or(-1);
            if capacity < 0 {
                Ok(None)
            } else {
                Ok(Some(capacity))
            }
        })
        .ok()
        .flatten()
    }

    pub fn storage_free_gb() -> Option<f32> {
        with_activity(|env, activity| {
            let dir = env
                .call_method(activity, "getFilesDir", "()Ljava/io/File;", &[])
                .and_then(|value| value.l())
                .map_err(|error| format!("Storage: {error}"))?;
            let path = env
                .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
                .and_then(|value| value.l())
                .map_err(|error| format!("Storage: {error}"))?;
            let path_text = java_string(env, path)?;
            let statfs_class = env
                .find_class("android/os/StatFs")
                .map_err(|error| format!("Storage: {error}"))?;
            let path_string = env
                .new_string(&path_text)
                .map_err(|error| format!("Storage: {error}"))?;
            let statfs = env
                .new_object(&statfs_class, "(Ljava/lang/String;)V", &[jni::objects::JValue::Object(&path_string)])
                .map_err(|error| format!("Storage: {error}"))?;
            let avail = env
                .call_method(&statfs, "getAvailableBytes", "()J", &[])
                .and_then(|value| value.j())
                .map_err(|error| format!("Storage: {error}"))?;
            Ok(Some((avail as f64 / 1_073_741_824.0) as f32))
        })
        .ok()
        .flatten()
    }

    const ICON_PACK_ACTIONS: &[&str] = &[
        "com.novalauncher.THEME",
        "org.adw.launcher.THEMES",
        "org.adw.ActivityStarter.THEMES",
        "com.anddoes.launcher.THEME",
        "com.teslacoilsw.launcher.THEME",
    ];

    fn clear_exception(env: &mut JNIEnv<'_>) {
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
    }

    fn sanitize(text: &str) -> String {
        text.chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect()
    }

    fn parse_component(text: &str) -> Option<(String, String)> {
        let trimmed = text.trim();
        let inner = trimmed
            .strip_prefix("ComponentInfo{")
            .and_then(|value| value.strip_suffix('}'))
            .unwrap_or(trimmed);
        let (package, class) = inner.split_once('/')?;
        if package.is_empty() || class.is_empty() {
            return None;
        }
        Some((package.to_string(), class.to_string()))
    }

    pub fn load_density() -> i32 {
        if let Some(dir) = data_dir() {
            if let Ok(text) = std::fs::read_to_string(dir.join("density.txt")) {
                if let Ok(value) = text.trim().parse::<i32>() {
                    return value.clamp(0, 2);
                }
            }
        }
        1
    }

    pub fn save_density(density: i32) -> Result<(), String> {
        if let Some(dir) = data_dir() {
            let _ = std::fs::create_dir_all(&dir);
            std::fs::write(dir.join("density.txt"), density.to_string())
                .map_err(|error| format!("Could not save layout: {error}"))?;
        }
        Ok(())
    }

    pub fn load_theme() -> i32 {
        if let Some(dir) = data_dir() {
            if let Ok(text) = std::fs::read_to_string(dir.join("theme.txt")) {
                if let Ok(value) = text.trim().parse::<i32>() {
                    return value.clamp(0, 4);
                }
            }
        }
        0
    }

    pub fn save_theme(theme: i32) -> Result<(), String> {
        if let Some(dir) = data_dir() {
            let _ = std::fs::create_dir_all(&dir);
            std::fs::write(dir.join("theme.txt"), theme.to_string())
                .map_err(|error| format!("Could not save theme: {error}"))?;
        }
        Ok(())
    }

    pub fn list_icon_packs() -> Vec<IconPack> {
        with_activity(|env, activity| {
            let manager = env
                .call_method(
                    activity,
                    "getPackageManager",
                    "()Landroid/content/pm/PackageManager;",
                    &[],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("PackageManager: {error}"))?;
            let intent_class = env
                .find_class("android/content/Intent")
                .map_err(|error| format!("Intent: {error}"))?;
            let mut seen = HashSet::new();
            let mut packs: Vec<IconPack> = Vec::new();

            for action_name in ICON_PACK_ACTIONS {
                let intent = env
                    .new_object(&intent_class, "()V", &[])
                    .map_err(|error| format!("Intent: {error}"))?;
                let action = env
                    .new_string(action_name)
                    .map_err(|error| format!("Intent: {error}"))?;
                if env
                    .call_method(
                        &intent,
                        "setAction",
                        "(Ljava/lang/String;)Landroid/content/Intent;",
                        &[JValue::Object(&action)],
                    )
                    .is_err()
                {
                    clear_exception(env);
                    continue;
                }
                let resolved = match env
                    .call_method(
                        &manager,
                        "queryIntentActivities",
                        "(Landroid/content/Intent;I)Ljava/util/List;",
                        &[JValue::Object(&intent), JValue::Int(0)],
                    )
                    .and_then(|value| value.l())
                {
                    Ok(value) if !value.is_null() => value,
                    _ => {
                        clear_exception(env);
                        continue;
                    }
                };
                let count = env
                    .call_method(&resolved, "size", "()I", &[])
                    .and_then(|value| value.i())
                    .unwrap_or(0);
                for index in 0..count {
                    let info = match env
                        .call_method(
                            &resolved,
                            "get",
                            "(I)Ljava/lang/Object;",
                            &[JValue::Int(index)],
                        )
                        .and_then(|value| value.l())
                    {
                        Ok(value) => value,
                        Err(_) => {
                            clear_exception(env);
                            continue;
                        }
                    };
                    let activity_info = match env
                        .get_field(
                            &info,
                            "activityInfo",
                            "Landroid/content/pm/ActivityInfo;",
                        )
                        .and_then(|value| value.l())
                    {
                        Ok(value) => value,
                        Err(_) => {
                            clear_exception(env);
                            continue;
                        }
                    };
                    let app_info = match env
                        .get_field(
                            &activity_info,
                            "applicationInfo",
                            "Landroid/content/pm/ApplicationInfo;",
                        )
                        .and_then(|value| value.l())
                    {
                        Ok(value) => value,
                        Err(_) => {
                            clear_exception(env);
                            continue;
                        }
                    };
                    let package_obj = match env
                        .get_field(&app_info, "packageName", "Ljava/lang/String;")
                        .and_then(|value| value.l())
                    {
                        Ok(value) => value,
                        Err(_) => {
                            clear_exception(env);
                            continue;
                        }
                    };
                    let package = match java_string(env, package_obj) {
                        Ok(value) => value,
                        Err(_) => {
                            clear_exception(env);
                            continue;
                        }
                    };
                    if package == OWN_PACKAGE || !seen.insert(package.clone()) {
                        continue;
                    }
                    let mut label = String::new();
                    if let Ok(label_obj) = env
                        .call_method(
                            &manager,
                            "getApplicationLabel",
                            "(Landroid/content/pm/ApplicationInfo;)Ljava/lang/CharSequence;",
                            &[JValue::Object(&app_info)],
                        )
                        .and_then(|value| value.l())
                    {
                        if !label_obj.is_null() {
                            if let Ok(text_obj) = env
                                .call_method(&label_obj, "toString", "()Ljava/lang/String;", &[])
                                .and_then(|value| value.l())
                            {
                                if let Ok(text) = java_string(env, text_obj) {
                                    label = text.trim().to_string();
                                }
                            }
                        }
                    }
                    clear_exception(env);
                    if label.is_empty() {
                        label = package.clone();
                    }
                    packs.push(IconPack { package, label });
                }
            }
            packs.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
            Ok(packs)
        })
        .unwrap_or_default()
    }

    pub fn load_icon_pack() -> String {
        if let Some(dir) = data_dir() {
            if let Ok(text) = std::fs::read_to_string(dir.join("icon_pack.txt")) {
                return text.trim().to_string();
            }
        }
        String::new()
    }

    pub fn save_icon_pack(package: &str) -> Result<(), String> {
        if let Some(dir) = data_dir() {
            let _ = std::fs::create_dir_all(&dir);
            std::fs::write(dir.join("icon_pack.txt"), package)
                .map_err(|error| format!("Could not save icon pack: {error}"))?;
        }
        Ok(())
    }

    fn render_pack_icon(
        env: &mut JNIEnv<'_>,
        resources: &JObject<'_>,
        pack: &str,
        drawable_name: &str,
        out_dir: &str,
        file_label: &str,
    ) -> Result<String, String> {
        let name = env
            .new_string(drawable_name)
            .map_err(|error| format!("Icon: {error}"))?;
        let kind = env
            .new_string("drawable")
            .map_err(|error| format!("Icon: {error}"))?;
        let package = env
            .new_string(pack)
            .map_err(|error| format!("Icon: {error}"))?;
        let mut id = env
            .call_method(
                resources,
                "getIdentifier",
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
                &[
                    JValue::Object(&name),
                    JValue::Object(&kind),
                    JValue::Object(&package),
                ],
            )
            .and_then(|value| value.i())
            .unwrap_or(0);
        if id == 0 {
            let mipmap = env
                .new_string("mipmap")
                .map_err(|error| format!("Icon: {error}"))?;
            id = env
                .call_method(
                    resources,
                    "getIdentifier",
                    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
                    &[
                        JValue::Object(&name),
                        JValue::Object(&mipmap),
                        JValue::Object(&package),
                    ],
                )
                .and_then(|value| value.i())
                .unwrap_or(0);
        }
        if id == 0 {
            return Err("no icon resource".into());
        }
        let drawable = env
            .call_method(
                resources,
                "getDrawable",
                "(I)Landroid/graphics/drawable/Drawable;",
                &[JValue::Int(id)],
            )
            .and_then(|value| value.l())
            .map_err(|error| format!("Icon drawable: {error}"))?;
        if drawable.is_null() {
            return Err("no icon drawable".into());
        }
        let mut width = env
            .call_method(&drawable, "getIntrinsicWidth", "()I", &[])
            .and_then(|value| value.i())
            .unwrap_or(0);
        let mut height = env
            .call_method(&drawable, "getIntrinsicHeight", "()I", &[])
            .and_then(|value| value.i())
            .unwrap_or(0);
        if width <= 0 || height <= 0 {
            width = 144;
            height = 144;
        }
        let limit = 192;
        if width > limit || height > limit {
            let scale = limit as f32 / width.max(height) as f32;
            width = ((width as f32 * scale) as i32).max(1);
            height = ((height as f32 * scale) as i32).max(1);
        }
        let config_class = env
            .find_class("android/graphics/Bitmap$Config")
            .map_err(|error| format!("Bitmap: {error}"))?;
        let config = env
            .get_static_field(
                &config_class,
                "ARGB_8888",
                "Landroid/graphics/Bitmap$Config;",
            )
            .and_then(|value| value.l())
            .map_err(|error| format!("Bitmap: {error}"))?;
        let bitmap_class = env
            .find_class("android/graphics/Bitmap")
            .map_err(|error| format!("Bitmap: {error}"))?;
        let bitmap = env
            .call_static_method(
                &bitmap_class,
                "createBitmap",
                "(IILandroid/graphics/Bitmap$Config;)Landroid/graphics/Bitmap;",
                &[
                    JValue::Int(width),
                    JValue::Int(height),
                    JValue::Object(&config),
                ],
            )
            .and_then(|value| value.l())
            .map_err(|error| format!("Bitmap: {error}"))?;
        let canvas_class = env
            .find_class("android/graphics/Canvas")
            .map_err(|error| format!("Canvas: {error}"))?;
        let canvas = env
            .new_object(
                &canvas_class,
                "(Landroid/graphics/Bitmap;)V",
                &[JValue::Object(&bitmap)],
            )
            .map_err(|error| format!("Canvas: {error}"))?;
        env.call_method(
            &drawable,
            "setBounds",
            "(IIII)V",
            &[
                JValue::Int(0),
                JValue::Int(0),
                JValue::Int(width),
                JValue::Int(height),
            ],
        )
        .map_err(|error| format!("Icon draw: {error}"))?;
        env.call_method(
            &drawable,
            "draw",
            "(Landroid/graphics/Canvas;)V",
            &[JValue::Object(&canvas)],
        )
        .map_err(|error| format!("Icon draw: {error}"))?;

        let out_path = format!("{out_dir}/{file_label}.png");
        let out_string = env
            .new_string(&out_path)
            .map_err(|error| format!("Icon file: {error}"))?;
        let stream_class = env
            .find_class("java/io/FileOutputStream")
            .map_err(|error| format!("Icon file: {error}"))?;
        let stream = env
            .new_object(
                &stream_class,
                "(Ljava/lang/String;)V",
                &[JValue::Object(&out_string)],
            )
            .map_err(|error| format!("Icon file: {error}"))?;
        let format_class = env
            .find_class("android/graphics/Bitmap$CompressFormat")
            .map_err(|error| format!("Icon file: {error}"))?;
        let png = env
            .get_static_field(
                &format_class,
                "PNG",
                "Landroid/graphics/Bitmap$CompressFormat;",
            )
            .and_then(|value| value.l())
            .map_err(|error| format!("Icon file: {error}"))?;
        env.call_method(
            &bitmap,
            "compress",
            "(Landroid/graphics/Bitmap$CompressFormat;ILjava/io/OutputStream;)Z",
            &[
                JValue::Object(&png),
                JValue::Int(100),
                JValue::Object(&stream),
            ],
        )
        .map_err(|error| format!("Icon compress: {error}"))?;
        let _ = env.call_method(&stream, "close", "()V", &[]);
        Ok(out_path)
    }

    pub fn pack_icon_paths(pack: &str, apps: &[AppData]) -> HashMap<String, String> {
        if pack.is_empty() {
            return HashMap::new();
        }
        with_activity(|env, activity| {
            let manager = env
                .call_method(
                    activity,
                    "getPackageManager",
                    "()Landroid/content/pm/PackageManager;",
                    &[],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("PackageManager: {error}"))?;
            let pack_name = env
                .new_string(pack)
                .map_err(|error| format!("Icon pack: {error}"))?;
            let resources = env
                .call_method(
                    &manager,
                    "getResourcesForApplication",
                    "(Ljava/lang/String;)Landroid/content/res/Resources;",
                    &[JValue::Object(&pack_name)],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Icon pack: {error}"))?;

            let mut filter: HashMap<String, String> = HashMap::new();
            let xml_id = {
                let res_name = env
                    .new_string("appfilter")
                    .map_err(|error| format!("Filter: {error}"))?;
                let res_type = env
                    .new_string("xml")
                    .map_err(|error| format!("Filter: {error}"))?;
                let res_pack = env
                    .new_string(pack)
                    .map_err(|error| format!("Filter: {error}"))?;
                env.call_method(
                    &resources,
                    "getIdentifier",
                    "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)I",
                    &[
                        JValue::Object(&res_name),
                        JValue::Object(&res_type),
                        JValue::Object(&res_pack),
                    ],
                )
                .and_then(|value| value.i())
                .unwrap_or(0)
            };
            let mut parser: Option<JObject> = None;
            if xml_id != 0 {
                parser = env
                    .call_method(
                        &resources,
                        "getXml",
                        "(I)Landroid/content/res/XmlResourceParser;",
                        &[JValue::Int(xml_id)],
                    )
                    .and_then(|value| value.l())
                    .ok()
                    .filter(|value| !value.is_null());
            }
            if parser.is_none() {
                clear_exception(env);
                let assets = env
                    .call_method(
                        &resources,
                        "getAssets",
                        "()Landroid/content/res/AssetManager;",
                        &[],
                    )
                    .and_then(|value| value.l())
                    .map_err(|error| format!("Assets: {error}"))?;
                let file_name = env
                    .new_string("appfilter.xml")
                    .map_err(|error| format!("Filter: {error}"))?;
                let stream = match env
                    .call_method(
                        &assets,
                        "open",
                        "(Ljava/lang/String;)Ljava/io/InputStream;",
                        &[JValue::Object(&file_name)],
                    )
                    .and_then(|value| value.l())
                {
                    Ok(value) if !value.is_null() => value,
                    _ => {
                        clear_exception(env);
                        return Ok(filter);
                    }
                };
                let factory_class = env
                    .find_class("org/xmlpull/v1/XmlPullParserFactory")
                    .map_err(|error| format!("Parser: {error}"))?;
                let factory = env
                    .call_static_method(
                        &factory_class,
                        "newInstance",
                        "()Lorg/xmlpull/v1/XmlPullParserFactory;",
                        &[],
                    )
                    .and_then(|value| value.l())
                    .map_err(|error| format!("Parser: {error}"))?;
                let pull_parser = env
                    .call_method(
                        &factory,
                        "newPullParser",
                        "()Lorg/xmlpull/v1/XmlPullParser;",
                        &[],
                    )
                    .and_then(|value| value.l())
                    .map_err(|error| format!("Parser: {error}"))?;
                let null = JObject::null();
                env.call_method(
                    &pull_parser,
                    "setInput",
                    "(Ljava/io/InputStream;Ljava/lang/String;)V",
                    &[JValue::Object(&stream), JValue::Object(&null)],
                )
                .map_err(|error| format!("Parser: {error}"))?;
                parser = Some(pull_parser);
            }

            if let Some(parser) = parser {
                let null = JObject::null();
                let component_attr = env
                    .new_string("component")
                    .map_err(|error| format!("Filter: {error}"))?;
                let drawable_attr = env
                    .new_string("drawable")
                    .map_err(|error| format!("Filter: {error}"))?;
                loop {
                    let event = match env
                        .call_method(&parser, "next", "()I", &[])
                        .and_then(|value| value.i())
                    {
                        Ok(value) => value,
                        Err(_) => {
                            clear_exception(env);
                            break;
                        }
                    };
                    if event == 1 {
                        break;
                    }
                    if event != 2 {
                        continue;
                    }
                    let tag_obj = match env
                        .call_method(&parser, "getName", "()Ljava/lang/String;", &[])
                        .and_then(|value| value.l())
                    {
                        Ok(value) if !value.is_null() => value,
                        _ => continue,
                    };
                    let tag = match java_string(env, tag_obj) {
                        Ok(value) => value,
                        Err(_) => {
                            clear_exception(env);
                            continue;
                        }
                    };
                    if tag != "item" {
                        continue;
                    }
                    let component_obj = match env
                        .call_method(
                            &parser,
                            "getAttributeValue",
                            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                            &[
                                JValue::Object(&null),
                                JValue::Object(&component_attr),
                            ],
                        )
                        .and_then(|value| value.l())
                    {
                        Ok(value) if !value.is_null() => value,
                        _ => continue,
                    };
                    let drawable_obj = match env
                        .call_method(
                            &parser,
                            "getAttributeValue",
                            "(Ljava/lang/String;Ljava/lang/String;)Ljava/lang/String;",
                            &[
                                JValue::Object(&null),
                                JValue::Object(&drawable_attr),
                            ],
                        )
                        .and_then(|value| value.l())
                    {
                        Ok(value) if !value.is_null() => value,
                        _ => continue,
                    };
                    let component = match java_string(env, component_obj) {
                        Ok(value) => value,
                        Err(_) => {
                            clear_exception(env);
                            continue;
                        }
                    };
                    let drawable = match java_string(env, drawable_obj) {
                        Ok(value) => value,
                        Err(_) => {
                            clear_exception(env);
                            continue;
                        }
                    };
                    if let Some((component_package, class)) = parse_component(&component) {
                        let full_class = if class.starts_with('.') {
                            format!("{component_package}{class}")
                        } else {
                            class
                        };
                        filter
                            .entry(format!("{component_package}/{full_class}"))
                            .or_insert_with(|| drawable.clone());
                        filter.entry(component_package).or_insert(drawable);
                    }
                }
            }

            if filter.is_empty() {
                return Ok(filter);
            }

            let cache_dir = env
                .call_method(activity, "getCacheDir", "()Ljava/io/File;", &[])
                .and_then(|value| value.l())
                .map_err(|error| format!("Cache dir: {error}"))?;
            let cache_path_obj = env
                .call_method(&cache_dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
                .and_then(|value| value.l())
                .map_err(|error| format!("Cache dir: {error}"))?;
            let cache_path = java_string(env, cache_path_obj)?;
            let out_dir = format!("{cache_path}/pack_icons");
            let _ = std::fs::create_dir_all(&out_dir);

            let mut out = HashMap::new();
            for app in apps {
                let key = format!("{}/{}", app.package, app.activity);
                let drawable_name = filter
                    .get(&key)
                    .or_else(|| filter.get(&app.package))
                    .cloned();
                let Some(drawable_name) = drawable_name else {
                    continue;
                };
                let file_label = format!("{}_{}", sanitize(pack), sanitize(&app.package));
                match render_pack_icon(
                    env,
                    &resources,
                    pack,
                    &drawable_name,
                    &out_dir,
                    &file_label,
                ) {
                    Ok(path) => {
                        out.insert(app.package.clone(), path);
                    }
                    Err(_) => {
                        clear_exception(env);
                    }
                }
            }
            Ok(out)
        })
        .unwrap_or_default()
    }

    pub fn load_icon_shape() -> i32 {
        if let Some(dir) = data_dir() {
            if let Ok(text) = std::fs::read_to_string(dir.join("config.txt")) {
                if let Ok(value) = text.trim().parse::<i32>() {
                    return value.clamp(0, 2);
                }
            }
        }
        0
    }

    pub fn save_icon_shape(shape: i32) -> Result<(), String> {
        if let Some(dir) = data_dir() {
            let _ = std::fs::create_dir_all(&dir);
            std::fs::write(dir.join("config.txt"), shape.to_string())
                .map_err(|error| format!("Could not save settings: {error}"))?;
        }
        Ok(())
    }

    pub fn backup_dir() -> Option<std::path::PathBuf> {
        with_activity(|env, activity| {
            let null = JObject::null();
            if let Ok(dir) = env
                .call_method(
                    activity,
                    "getExternalFilesDir",
                    "(Ljava/lang/String;)Landroid/io/File;",
                    &[JValue::Object(&null)],
                )
                .and_then(|value| value.l())
            {
                if !dir.is_null() {
                    if let Ok(path) = env
                        .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
                        .and_then(|value| value.l())
                    {
                        if let Ok(text) = java_string(env, path) {
                            return Ok(std::path::PathBuf::from(text));
                        }
                    }
                }
            }
            clear_exception(env);
            let dir = env
                .call_method(activity, "getFilesDir", "()Ljava/io/File;", &[])
                .and_then(|value| value.l())
                .map_err(|error| format!("Files dir: {error}"))?;
            let path = env
                .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
                .and_then(|value| value.l())
                .map_err(|error| format!("Files dir: {error}"))?;
            let text = java_string(env, path)?;
            Ok(std::path::PathBuf::from(text))
        })
        .ok()
    }

    pub fn data_dir() -> Option<std::path::PathBuf> {
        with_activity(|env, activity| {
            let dir = env
                .call_method(activity, "getFilesDir", "()Ljava/io/File;", &[])
                .and_then(|value| value.l())
                .map_err(|error| format!("Files dir: {error}"))?;
            let path = env
                .call_method(&dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
                .and_then(|value| value.l())
                .map_err(|error| format!("Files dir: {error}"))?;
            let text = java_string(env, path)?;
            Ok(std::path::PathBuf::from(text))
        })
        .ok()
    }
}

pub use platform::{launch, launch_action, lock_screen, import_nova, contacts_permission_granted, request_contacts_permission, search_contacts, dial_number, list, settings, open_notifications, open_notification_access, refresh_weather, notification_access_enabled, material_you_accent, battery_level, storage_free_gb, load_icon_shape, save_icon_shape, list_icon_packs, load_icon_pack, save_icon_pack, pack_icon_paths, load_density, save_density, load_theme, save_theme, backup_dir, data_dir};

/// Cached weather shown by the home screen widget.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WeatherInfo {
    pub city: String,
    pub temp: String,
    pub condition: String,
}

/// Read the weather cache written by WeatherHelper.
pub fn load_weather() -> WeatherInfo {
    let mut info = WeatherInfo::default();
    if let Some(dir) = data_dir() {
        if let Ok(contents) = std::fs::read_to_string(dir.join("weather.txt")) {
            for line in contents.lines() {
                let Some((key, value)) = line.split_once('=') else {
                    continue;
                };
                let value = value.trim().to_string();
                match key.trim() {
                    "city" => info.city = value,
                    "temp" => info.temp = value,
                    "condition" => info.condition = value,
                    _ => {}
                }
            }
        }
    }
    info
}

/// City name chosen by the user for the weather widget.
pub fn load_weather_city() -> String {
    if let Some(dir) = data_dir() {
        if let Ok(text) = std::fs::read_to_string(dir.join("weather_city.txt")) {
            return text.trim().to_string();
        }
    }
    String::new()
}

/// Save the weather city name.
pub fn save_weather_city(city: &str) -> Result<(), String> {
    if let Some(dir) = data_dir() {
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("weather_city.txt"), city.trim())
            .map_err(|error| format!("Could not save weather city: {error}"))?;
    }
    Ok(())
}

/// Whether the app list uses the grid view.
pub fn load_grid_mode() -> bool {
    if let Some(dir) = data_dir() {
        if let Ok(text) = std::fs::read_to_string(dir.join("grid.txt")) {
            return text.trim() == "1";
        }
    }
    false
}

/// Save the app list view mode.
pub fn save_grid_mode(grid: bool) -> Result<(), String> {
    if let Some(dir) = data_dir() {
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("grid.txt"), if grid { "1" } else { "0" })
            .map_err(|error| format!("Could not save layout mode: {error}"))?;
    }
    Ok(())
}

/// Latest notification data for one package.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NotifInfo {
    pub count: i32,
    pub preview: String,
}

/// Read notification counts and previews written by the notification listener.
pub fn load_notifications() -> HashMap<String, NotifInfo> {
    let mut map: HashMap<String, NotifInfo> = HashMap::new();
    if let Some(dir) = data_dir() {
        if let Ok(contents) = std::fs::read_to_string(dir.join("notif_counts.txt")) {
            for line in contents.lines() {
                if let Some((package, count)) = line.split_once('=') {
                    if let Ok(value) = count.trim().parse::<i32>() {
                        if value > 0 {
                            map.entry(package.trim().to_string()).or_default().count = value;
                        }
                    }
                }
            }
        }
        if let Ok(contents) = std::fs::read_to_string(dir.join("notif_previews.txt")) {
            for line in contents.lines() {
                if let Some((package, preview)) = line.split_once('=') {
                    let preview = preview.trim();
                    if !preview.is_empty() {
                        map.entry(package.trim().to_string()).or_default().preview = preview.to_string();
                    }
                }
            }
        }
    }
    map
}

/// Path of the settings backup file.
pub fn backup_file() -> Option<std::path::PathBuf> {
    backup_dir().map(|dir| {
        let _ = std::fs::create_dir_all(&dir);
        dir.join("mandala-backup.txt")
    })
}

/// Load app folders from disk as (name, package list) pairs.
pub fn load_folders() -> Vec<(String, Vec<String>)> {
    let mut folders = Vec::new();
    if let Some(dir) = data_dir() {
        if let Ok(contents) = std::fs::read_to_string(dir.join("folders.txt")) {
            for line in contents.lines() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let Some((name, apps)) = line.split_once('=') else {
                    continue;
                };
                let name = name.trim();
                if name.is_empty() {
                    continue;
                }
                let apps: Vec<String> = apps
                    .split(',')
                    .map(|value| value.trim())
                    .filter(|value| !value.is_empty())
                    .map(|value| value.to_string())
                    .collect();
                folders.push((name.to_string(), apps));
            }
        }
    }
    folders
}

/// Save app folders to disk.
pub fn save_folders(folders: &[(String, Vec<String>)]) -> Result<(), String> {
    if let Some(dir) = data_dir() {
        let _ = std::fs::create_dir_all(&dir);
        let mut out = String::new();
        for (name, apps) in folders {
            out.push_str(name);
            out.push('=');
            out.push_str(&apps.join(","));
            out.push('\n');
        }
        std::fs::write(dir.join("folders.txt"), out)
            .map_err(|error| format!("Could not save folders: {error}"))?;
    }
    Ok(())
}

/// Load the home screen note text from disk.
pub fn load_note() -> String {
    if let Some(dir) = data_dir() {
        if let Ok(text) = std::fs::read_to_string(dir.join("note.txt")) {
            return text;
        }
    }
    String::new()
}

/// Save the home screen note text to disk.
pub fn save_note(text: &str) -> Result<(), String> {
    if let Some(dir) = data_dir() {
        let _ = std::fs::create_dir_all(&dir);
        std::fs::write(dir.join("note.txt"), text)
            .map_err(|error| format!("Could not save note: {error}"))?;
    }
    Ok(())
}

/// Read pinned apps and folders extracted from a Nova backup.
pub fn load_nova_import() -> (Vec<String>, Vec<(String, Vec<String>)>) {
    let mut pinned = Vec::new();
    let mut folders: Vec<(String, Vec<String>)> = Vec::new();
    if let Some(dir) = data_dir() {
        if let Ok(contents) = std::fs::read_to_string(dir.join("nova_import.txt")) {
            for line in contents.lines() {
                let line = line.trim();
                if let Some(package) = line.strip_prefix("pinned=") {
                    let package = package.trim();
                    if !package.is_empty() {
                        pinned.push(package.to_string());
                    }
                } else if let Some(rest) = line.strip_prefix("folder=") {
                    if let Some((name, apps)) = rest.split_once('|') {
                        let name = name.trim();
                        if !name.is_empty() {
                            let apps: Vec<String> = apps
                                .split(',')
                                .map(|item| item.trim())
                                .filter(|item| !item.is_empty())
                                .map(|item| item.to_string())
                                .collect();
                            folders.push((name.to_string(), apps));
                        }
                    }
                }
            }
        }
    }
    (pinned, folders)
}

/// Load the set of pinned package names from disk.
pub fn load_pinned() -> HashSet<String> {
    let mut set = HashSet::new();
    if let Some(dir) = data_dir() {
        let path = dir.join("pinned.txt");
        if let Ok(contents) = std::fs::read_to_string(&path) {
            for line in contents.lines() {
                let line = line.trim();
                if !line.is_empty() {
                    set.insert(line.to_string());
                }
            }
        }
    }
    set
}

/// Save the set of pinned package names to disk.
pub fn save_pinned(pinned: &HashSet<String>) -> Result<(), String> {
    if let Some(dir) = data_dir() {
        let _ = std::fs::create_dir_all(&dir);
        let contents = pinned.iter().cloned().collect::<Vec<_>>().join("\n");
        std::fs::write(dir.join("pinned.txt"), contents)
            .map_err(|error| format!("Could not save pinned apps: {error}"))?;
    }
    Ok(())
}

/// Load the set of hidden package names from disk.
pub fn load_hidden() -> HashSet<String> {
    let mut set = HashSet::new();
    if let Some(dir) = data_dir() {
        let path = dir.join("hidden.txt");
        if let Ok(contents) = std::fs::read_to_string(&path) {
            for line in contents.lines() {
                let line = line.trim();
                if !line.is_empty() {
                    set.insert(line.to_string());
                }
            }
        }
    }
    set
}

/// Save the set of hidden package names to disk.
pub fn save_hidden(hidden: &HashSet<String>) -> Result<(), String> {
    if let Some(dir) = data_dir() {
        let _ = std::fs::create_dir_all(&dir);
        let contents = hidden.iter().cloned().collect::<Vec<_>>().join("\n");
        std::fs::write(dir.join("hidden.txt"), contents)
            .map_err(|error| format!("Could not save hidden apps: {error}"))?;
    }
    Ok(())
}

/// Load the recently used package names (most recent first).
pub fn load_recents() -> Vec<String> {
    let mut list = Vec::new();
    let mut seen = HashSet::new();
    if let Some(dir) = data_dir() {
        let path = dir.join("recents.txt");
        if let Ok(contents) = std::fs::read_to_string(&path) {
            for line in contents.lines() {
                let line = line.trim();
                if !line.is_empty() && seen.insert(line.to_string()) {
                    list.push(line.to_string());
                }
            }
        }
    }
    if list.len() > 6 {
        list.truncate(6);
    }
    list
}

/// Save the recently used package names (most recent first).
pub fn save_recents(recents: &[String]) -> Result<(), String> {
    if let Some(dir) = data_dir() {
        let _ = std::fs::create_dir_all(&dir);
        let contents = recents.join("\n");
        std::fs::write(dir.join("recents.txt"), contents)
            .map_err(|error| format!("Could not save recent apps: {error}"))?;
    }
    Ok(())
}
