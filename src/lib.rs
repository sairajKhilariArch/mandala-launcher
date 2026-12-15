//! Mandala: a small Android launcher whose entire UI and logic are Rust.

slint::include_modules!();

mod apps;

use apps::AppData;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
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

fn to_entry(
    app: &AppData,
    pinned: &HashSet<String>,
    hidden: &HashSet<String>,
    is_header: bool,
    icons: &HashMap<String, slint::Image>,
) -> AppEntry {
    AppEntry {
        package_id: app.package.as_str().into(),
        label: app.label.as_str().into(),
        letter: letter_for(&app.label),
        tint: tint_for(&app.package),
        pinned: pinned.contains(&app.package),
        hidden: hidden.contains(&app.package),
        is_header: is_header,
        icon: icons.get(&app.package).cloned().unwrap_or_default(),
        has_icon: icons.contains_key(&app.package),
    }
}

/// Guess a category for an app from its package name and label.
fn category_for(app: &AppData) -> &'static str {
    let text = format!("{} {}", app.package, app.label).to_lowercase();
    let social = ["social", "chat", "message", "whatsapp", "telegram", "signal", "facebook", "instagram", "twitter", "tiktok", "discord", "slack", "mail", "gmail", "email", "contact"];
    let media = ["music", "video", "photo", "gallery", "camera", "youtube", "netflix", "spotify", "player", "media", "image", "podcast"];
    let games = ["game", "play"];
    let tools = ["settings", "calculator", "calendar", "clock", "file", "document", "browser", "chrome", "maps", "weather", "notes", "tool", "utility", "store", "wallet"];
    for word in &social {
        if text.contains(word) {
            return "Social";
        }
    }
    for word in &media {
        if text.contains(word) {
            return "Media";
        }
    }
    for word in &games {
        if text.contains(word) {
            return "Games";
        }
    }
    for word in &tools {
        if text.contains(word) {
            return "Tools";
        }
    }
    "Other"
}

fn header_entry(name: &str) -> AppEntry {
    AppEntry {
        package_id: "".into(),
        label: name.into(),
        letter: "".into(),
        tint: slint::Color::from_argb_u8(0, 0, 0, 0),
        pinned: false,
        hidden: false,
        is_header: true,
        icon: Default::default(),
        has_icon: false,
    }
}

/// Replace the visible model with the apps that match the search text.
fn apply_filter(
    ui: &MainWindow,
    all: &Rc<RefCell<Vec<AppData>>>,
    pinned: &Rc<RefCell<HashSet<String>>>,
    hidden: &Rc<RefCell<HashSet<String>>>,
    icons: &Rc<RefCell<HashMap<String, slint::Image>>>,
) {
    let query = ui.get_query().to_lowercase();
    let show_hidden = ui.get_show_hidden();
    let all = all.borrow();
    let pinned = pinned.borrow();
    let hidden = hidden.borrow();
    let icons = icons.borrow();
    let filtered: Vec<&AppData> = all
        .iter()
        .filter(|app| {
            if !show_hidden && hidden.contains(&app.package) {
                return false;
            }
            query.is_empty() || app.label.to_lowercase().contains(&query)
        })
        .collect();

    let mut entries: Vec<AppEntry> = Vec::new();
    if !query.is_empty() {
        let mut flat: Vec<AppEntry> = filtered
            .iter()
            .map(|app| to_entry(app, &pinned, &hidden, false, &icons))
            .collect();
        flat.sort_by(|a, b| {
            if a.pinned != b.pinned {
                return b.pinned.cmp(&a.pinned);
            }
            a.label.to_lowercase().cmp(&b.label.to_lowercase())
        });
        entries = flat;
    } else {
        let pinned_apps: Vec<&AppData> =
            filtered.iter().filter(|a| pinned.contains(&a.package)).copied().collect();
        if !pinned_apps.is_empty() {
            entries.push(header_entry("Pinned"));
            for app in &pinned_apps {
                entries.push(to_entry(app, &pinned, &hidden, false, &icons));
            }
        }
        let mut by_cat: BTreeMap<&str, Vec<&AppData>> = BTreeMap::new();
        for app in &filtered {
            if pinned.contains(&app.package) {
                continue;
            }
            let cat = category_for(app);
            by_cat.entry(cat).or_default().push(*app);
        }
        for (cat, apps) in &by_cat {
            if apps.is_empty() {
                continue;
            }
            entries.push(header_entry(cat));
            let mut sorted = apps.clone();
            sorted.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
            for app in sorted {
                entries.push(to_entry(app, &pinned, &hidden, false, &icons));
            }
        }
    }
    ui.set_hidden_count(hidden.len() as i32);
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

/// Rebuild the "recently used" row from the stored package list.
fn apply_recents(
    ui: &MainWindow,
    all: &Rc<RefCell<Vec<AppData>>>,
    recents: &Rc<RefCell<Vec<String>>>,
    icons: &Rc<RefCell<HashMap<String, slint::Image>>>,
) {
    let all = all.borrow();
    let recents = recents.borrow();
    let icons = icons.borrow();
    let empty_pinned = HashSet::new();
    let empty_hidden = HashSet::new();
    let mut entries: Vec<AppEntry> = Vec::new();
    for package in recents.iter() {
        if let Some(app) = all.iter().find(|a| a.package == *package) {
            entries.push(to_entry(app, &empty_pinned, &empty_hidden, false, &icons));
        }
    }
    ui.set_recents(ModelRc::new(VecModel::from(entries)));
}

fn apply_icon_packs(ui: &MainWindow, current: &Rc<RefCell<String>>) {
    let selected = current.borrow().clone();
    let mut entries = vec![IconPackEntry {
        package_id: "".into(),
        label: "Monogram".into(),
        selected: selected.is_empty(),
    }];
    for pack in apps::list_icon_packs() {
        entries.push(IconPackEntry {
            package_id: pack.package.as_str().into(),
            label: pack.label.as_str().into(),
            selected: selected == pack.package,
        });
    }
    ui.set_icon_packs(ModelRc::new(VecModel::from(entries)));
}

fn reload(
    ui: &MainWindow,
    all: &Rc<RefCell<Vec<AppData>>>,
    pinned: &Rc<RefCell<HashSet<String>>>,
    hidden: &Rc<RefCell<HashSet<String>>>,
    recents: &Rc<RefCell<Vec<String>>>,
    icons: &Rc<RefCell<HashMap<String, slint::Image>>>,
    current_pack: &Rc<RefCell<String>>,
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
    {
        let pack = current_pack.borrow().clone();
        let mut map = icons.borrow_mut();
        map.clear();
        if !pack.is_empty() {
            let list = all.borrow();
            let paths = apps::pack_icon_paths(&pack, &list);
            for (package, path) in paths {
                if let Ok(image) = slint::Image::load_from_path(std::path::Path::new(&path)) {
                    map.insert(package, image);
                }
            }
        }
    }
    apply_icon_packs(ui, current_pack);
    apply_filter(ui, all, pinned, hidden, icons);
    apply_recents(ui, all, recents, icons);
    if let Some(level) = apps::battery_level() {
        ui.set_battery_level(level);
    }
    if let Some(free) = apps::storage_free_gb() {
        ui.set_storage_free(format!("{:.1} GB free", free).into());
    }
}

fn start_clock(ui: &MainWindow) -> slint::Timer {
    let update = {
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                let now = chrono::Local::now();
                ui.set_clock_text(now.format("%H:%M").to_string().into());
                ui.set_date_text(now.format("%A · %-d %B").to_string().to_uppercase().into());
                if let Some(level) = apps::battery_level() {
                    ui.set_battery_level(level);
                }
                if let Some(free) = apps::storage_free_gb() {
                    ui.set_storage_free(format!("{:.1} GB free", free).into());
                }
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
    let hidden: Rc<RefCell<HashSet<String>>> =
        Rc::new(RefCell::new(apps::load_hidden()));
    let recents: Rc<RefCell<Vec<String>>> =
        Rc::new(RefCell::new(apps::load_recents()));
    let current_pack: Rc<RefCell<String>> = Rc::new(RefCell::new(apps::load_icon_pack()));
    let icons: Rc<RefCell<HashMap<String, slint::Image>>> =
        Rc::new(RefCell::new(HashMap::new()));
    ui.set_icon_shape(apps::load_icon_shape());

    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let recents = recents.clone();
        let icons = icons.clone();
        let current_pack = current_pack.clone();
        ui.on_refresh(move || {
            if let Some(ui) = weak.upgrade() {
                reload(&ui, &all, &pinned, &hidden, &recents, &icons, &current_pack);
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
        let hidden = hidden.clone();
        let icons = icons.clone();
        ui.on_search(move |_text| {
            if let Some(ui) = weak.upgrade() {
                apply_filter(&ui, &all, &pinned, &hidden, &icons);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let recents = recents.clone();
        let icons = icons.clone();
        ui.on_launch(move |package| {
            if let Some(ui) = weak.upgrade() {
                let package = package.to_string();
                if let Err(error) = apps::launch(&package) {
                    ui.set_status(error.into());
                } else {
                    {
                        let mut list = recents.borrow_mut();
                        list.retain(|p| p != &package);
                        list.insert(0, package);
                        if list.len() > 6 {
                            list.truncate(6);
                        }
                        let _ = apps::save_recents(&list);
                    }
                    ui.set_status("".into());
                    apply_recents(&ui, &all, &recents, &icons);
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let icons = icons.clone();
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
                apply_filter(&ui, &all, &pinned, &hidden, &icons);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let icons = icons.clone();
        ui.on_hide_app(move |package| {
            if let Some(ui) = weak.upgrade() {
                let package = package.to_string();
                {
                    let mut set = hidden.borrow_mut();
                    if set.contains(&package) {
                        set.remove(&package);
                    } else {
                        set.insert(package);
                    }
                    let _ = apps::save_hidden(&set);
                }
                apply_filter(&ui, &all, &pinned, &hidden, &icons);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let icons = icons.clone();
        ui.on_toggle_hidden(move || {
            if let Some(ui) = weak.upgrade() {
                let current = ui.get_show_hidden();
                ui.set_show_hidden(!current);
                apply_filter(&ui, &all, &pinned, &hidden, &icons);
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_open_notifications(move || {
            if let Some(ui) = weak.upgrade() {
                if let Err(error) = apps::open_notifications() {
                    ui.set_status(error.into());
                } else {
                    ui.set_status("".into());
                }
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_cycle_shape(move || {
            if let Some(ui) = weak.upgrade() {
                let next = (ui.get_icon_shape() + 1) % 3;
                ui.set_icon_shape(next);
                let _ = apps::save_icon_shape(next);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let current_pack = current_pack.clone();
        ui.on_open_icon_packs(move || {
            if let Some(ui) = weak.upgrade() {
                apply_icon_packs(&ui, &current_pack);
                ui.set_show_icon_packs(true);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_close_icon_packs(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_show_icon_packs(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let recents = recents.clone();
        let icons = icons.clone();
        let current_pack = current_pack.clone();
        ui.on_select_icon_pack(move |package| {
            if let Some(ui) = weak.upgrade() {
                let package = package.to_string();
                let _ = apps::save_icon_pack(&package);
                *current_pack.borrow_mut() = package;
                ui.set_show_icon_packs(false);
                reload(&ui, &all, &pinned, &hidden, &recents, &icons, &current_pack);
            }
        });
    }

    reload(&ui, &all, &pinned, &hidden, &recents, &icons, &current_pack);
    apply_icon_packs(&ui, &current_pack);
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
