//! Mandala: a small Android launcher whose entire UI and logic are Rust.

slint::include_modules!();

mod apps;

use apps::AppData;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

/// 6 muted accents. Each package gets a stable color from its name.
fn tint_for(package: &str) -> slint::Color {
    let hash = package
        .bytes()
        .fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
    match hash % 6 {
        0 => slint::Color::from_rgb_u8(0xd8, 0xb2, 0x6a),
        1 => slint::Color::from_rgb_u8(0x7f, 0xb8, 0xa3),
        2 => slint::Color::from_rgb_u8(0x8c, 0x9f, 0xd8),
        3 => slint::Color::from_rgb_u8(0xd1, 0x8f, 0x8f),
        4 => slint::Color::from_rgb_u8(0xb0, 0xa3, 0xd8),
        _ => slint::Color::from_rgb_u8(0xc9, 0xa9, 0x7e),
    }
}

fn letter_for(label: &str) -> SharedString {
    label
        .chars()
        .find(|c| c.is_alphanumeric())
        .and_then(|c| c.to_uppercase().next())
        .unwrap_or('?')
        .to_string()
        .into()
}

fn to_entry(app: &AppData, pinned: &HashSet<String>) -> AppEntry {
    AppEntry {
        package_id: app.package.as_str().into(),
        label: app.label.as_str().into(),
        letter: letter_for(&app.label),
        tint: tint_for(&app.package),
        pinned: pinned.contains(&app.package),
    }
}

/// Replace the visible model with the apps that match the search text.
fn apply_filter(
    ui: &MainWindow,
    all: &Rc<RefCell<Vec<AppData>>>,
    pinned: &Rc<RefCell<HashSet<String>>>,
) {
    let query = ui.get_query().to_lowercase();
    let all = all.borrow();
    let pinned = pinned.borrow();
    let mut entries: Vec<AppEntry> = all
        .iter()
        .filter(|app| query.is_empty() || app.label.to_lowercase().contains(&query))
        .map(|app| to_entry(app, &pinned))
        .collect();
    entries.sort_by(|a, b| {
        if a.pinned != b.pinned {
            return b.pinned.cmp(&a.pinned);
        }
        a.label.to_lowercase().cmp(&b.label.to_lowercase())
    });
    let none = entries.is_empty();
    ui.set_apps(ModelRc::new(VecModel::from(entries)));
    if none {
        ui.set_empty_text(
            if query.is_empty() {
                "No apps found. Tap refresh."
            } else {
                "No apps match your search."
            }
            .into(),
        );
    }
}

fn reload(
    ui: &MainWindow,
    all: &Rc<RefCell<Vec<AppData>>>,
    pinned: &Rc<RefCell<HashSet<String>>>,
) {
    match apps::list() {
        Ok(list) => {
            *all.borrow_mut() = list;
            ui.set_status("".into());
        }
        Err(error) => {
            all.borrow_mut().clear();
            ui.set_status(error.into());
            ui.set_empty_text("Could not read installed apps.".into());
        }
    }
    apply_filter(ui, all, pinned);
}

fn start_clock(ui: &MainWindow) -> slint::Timer {
    let update = {
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                let now = chrono::Local::now();
                ui.set_clock_text(now.format("%H:%M").to_string().into());
                ui.set_date_text(now.format("%A · %-d %B").to_string().to_uppercase().into());
            }
        }
    };
    update();

    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_secs(1), update);
    timer
}

/// Build the window, wire the callbacks and run the UI loop.
pub fn run() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let all: Rc<RefCell<Vec<AppData>>> = Rc::new(RefCell::new(Vec::new()));
    let pinned: Rc<RefCell<HashSet<String>>> =
        Rc::new(RefCell::new(apps::load_pinned()));

    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        ui.on_refresh(move || {
            if let Some(ui) = weak.upgrade() {
                reload(&ui, &all, &pinned);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_settings(move || {
            if let Some(ui) = weak.upgrade() {
                if let Err(error) = apps::settings() {
                    ui.set_status(error.into());
                } else {
                    ui.set_status("".into());
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        ui.on_search(move |_text| {
            if let Some(ui) = weak.upgrade() {
                apply_filter(&ui, &all, &pinned);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_launch(move |package| {
            if let Some(ui) = weak.upgrade() {
                if let Err(error) = apps::launch(package.as_str()) {
                    ui.set_status(error.into());
                } else {
                    ui.set_status("".into());
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        ui.on_pin(move |package| {
            if let Some(ui) = weak.upgrade() {
                let package = package.to_string();
                {
                    let mut set = pinned.borrow_mut();
                    if set.contains(&package) {
                        set.remove(&package);
                    } else {
                        set.insert(package);
                    }
                    let _ = apps::save_pinned(&set);
                }
                apply_filter(&ui, &all, &pinned);
            }
        });
    }

    reload(&ui, &all, &pinned);
    let _clock = start_clock(&ui);
    ui.run()
}

#[cfg(all(target_os = "android", feature = "android"))]
#[no_mangle]
pub fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("initialize the Slint Android backend");
    if let Err(error) = run() {
        eprintln!("Mandala stopped: {error}");
    }
}
