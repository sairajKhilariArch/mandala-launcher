//! Installed-app discovery and launching.
//!
//! On Android this talks to `PackageManager` through JNI. On desktop it
//! returns a fixed list so the UI can be developed without a device.

use std::collections::HashSet;

/// One launchable app, in the form the UI needs.
#[derive(Clone, Debug)]
pub struct AppData {
    pub package: String,
    pub label: String,
    pub activity: String,
}

#[cfg(not(target_os = "android"))]
mod platform {
    use super::AppData;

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

    pub fn settings() -> Result<(), String> {
        eprintln!("desktop preview: would open app settings");
        Ok(())
    }

    pub fn open_notifications() -> Result<(), String> {
        eprintln!("desktop preview: would open notifications");
        Ok(())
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

    pub fn data_dir() -> Option<std::path::PathBuf> {
        std::env::current_dir().ok()
    }
}

#[cfg(target_os = "android")]
mod platform {
    use super::AppData;
    use jni::objects::{JObject, JString, JValue};
    use jni::{JNIEnv, JavaVM};
    use std::collections::HashSet;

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

pub use platform::{launch, list, settings, open_notifications, battery_level, storage_free_gb, load_icon_shape, save_icon_shape, data_dir};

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
