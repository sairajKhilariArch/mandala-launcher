//! Installed-app discovery and launching.
//!
//! On Android this talks to `PackageManager` through JNI. On desktop it
//! returns a fixed list so the UI can be developed without a device.

/// One launchable app, in the form the UI needs.
#[derive(Clone, Debug)]
pub struct AppData {
    pub package: String,
    pub label: String,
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
        ("org.mandala.notes", "Mandala Notes"),
    ];

    pub fn list() -> Result<Vec<AppData>, String> {
        Ok(DEMO
            .iter()
            .map(|(package, label)| AppData {
                package: (*package).to_string(),
                label: (*label).to_string(),
            })
            .collect())
    }

    pub fn launch(package: &str) -> Result<(), String> {
        eprintln!("desktop preview: would launch {package}");
        Ok(())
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

                apps.push(AppData { package, label });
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
            let name: JObject = env
                .new_string(package)
                .map_err(|error| format!("App name: {error}"))?
                .into();
            let intent = env
                .call_method(
                    &manager,
                    "getLaunchIntentForPackage",
                    "(Ljava/lang/String;)Landroid/content/Intent;",
                    &[JValue::Object(&name)],
                )
                .and_then(|value| value.l())
                .map_err(|error| format!("Launch intent: {error}"))?;
            if intent.is_null() {
                return Err(format!("{package} cannot be opened."));
            }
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
}

pub use platform::{launch, list};
