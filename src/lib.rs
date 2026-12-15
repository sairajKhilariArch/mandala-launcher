//! Mandala: a small Android launcher whose entire UI and logic are Rust.

slint::include_modules!();

mod apps;

use apps::AppData;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::{Cell, RefCell};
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

fn lifted_accent(argb: u32) -> slint::Color {
    let alpha = ((argb >> 24) & 0xff) as u8;
    let mut red = ((argb >> 16) & 0xff) as u8;
    let mut green = ((argb >> 8) & 0xff) as u8;
    let mut blue = (argb & 0xff) as u8;
    if red.max(green).max(blue) < 150 {
        red = red.saturating_add((255 - red) / 3);
        green = green.saturating_add((255 - green) / 3);
        blue = blue.saturating_add((255 - blue) / 3);
    }
    slint::Color::from_argb_u8(alpha.max(255), red, green, blue)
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
    badges: &HashMap<String, apps::NotifInfo>,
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
        badge: badges.get(&app.package).map(|info| info.count).unwrap_or(0),
        preview: badges
            .get(&app.package)
            .map(|info| info.preview.as_str())
            .unwrap_or("")
            .into(),
        is_folder: false,
        in_folder: false,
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

struct QuickAction {
    id: &'static str,
    label: &'static str,
    keywords: &'static str,
}

const QUICK_ACTIONS: &[QuickAction] = &[
    QuickAction { id: "wifi", label: "Wi-Fi settings", keywords: "wifi wireless network internet" },
    QuickAction { id: "bluetooth", label: "Bluetooth settings", keywords: "bluetooth devices" },
    QuickAction { id: "display", label: "Display settings", keywords: "display brightness screen" },
    QuickAction { id: "sound", label: "Sound settings", keywords: "sound volume ringtone" },
    QuickAction { id: "battery", label: "Battery settings", keywords: "battery power usage" },
    QuickAction { id: "storage", label: "Storage settings", keywords: "storage memory disk" },
    QuickAction { id: "location", label: "Location settings", keywords: "location gps" },
    QuickAction { id: "apps", label: "Installed apps", keywords: "apps applications installed" },
    QuickAction { id: "notifications", label: "Notification settings", keywords: "notifications alerts" },
    QuickAction { id: "notification_access", label: "Notification access", keywords: "notification access listener badges" },
    QuickAction { id: "date", label: "Date and time", keywords: "date time clock" },
    QuickAction { id: "accessibility", label: "Accessibility settings", keywords: "accessibility" },
    QuickAction { id: "default_home", label: "Set default home", keywords: "default home launcher" },
];

fn contact_entry(name: &str, number: &str) -> AppEntry {
    AppEntry {
        package_id: format!("contact:{number}").into(),
        label: name.into(),
        letter: letter_for(name),
        tint: slint::Color::from_rgb_u8(0x7f, 0xb8, 0xa3),
        pinned: false,
        hidden: false,
        is_header: false,
        icon: Default::default(),
        has_icon: false,
        badge: 0,
        preview: number.into(),
        is_folder: false,
        in_folder: false,
    }
}

fn action_entry(action: &QuickAction) -> AppEntry {
    AppEntry {
        package_id: format!("action:{}", action.id).into(),
        label: action.label.into(),
        letter: letter_for(action.label),
        tint: slint::Color::from_rgb_u8(0xd8, 0xb2, 0x6a),
        pinned: false,
        hidden: false,
        is_header: false,
        icon: Default::default(),
        has_icon: false,
        badge: 0,
        preview: "".into(),
        is_folder: false,
        in_folder: false,
    }
}

fn folder_entry(name: &str, count: i32) -> AppEntry {
    AppEntry {
        package_id: format!("folder:{name}").into(),
        label: name.into(),
        letter: "▣".into(),
        tint: slint::Color::from_rgb_u8(0xd8, 0xb2, 0x6a),
        pinned: false,
        hidden: false,
        is_header: false,
        icon: Default::default(),
        has_icon: false,
        badge: count,
        preview: "".into(),
        is_folder: true,
        in_folder: false,
    }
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
        badge: 0,
        preview: "".into(),
        is_folder: false,
        in_folder: false,
    }
}

/// Replace the visible model with the apps that match the search text.
fn apply_filter(
    ui: &MainWindow,
    all: &Rc<RefCell<Vec<AppData>>>,
    pinned: &Rc<RefCell<HashSet<String>>>,
    hidden: &Rc<RefCell<HashSet<String>>>,
    icons: &Rc<RefCell<HashMap<String, slint::Image>>>,
    badges: &Rc<RefCell<HashMap<String, apps::NotifInfo>>>,
    folders: &Rc<RefCell<Vec<(String, Vec<String>)>>>,
) {
    let query = ui.get_query().to_lowercase();
    let show_hidden = ui.get_show_hidden();
    let all = all.borrow();
    let pinned = pinned.borrow();
    let hidden = hidden.borrow();
    let icons = icons.borrow();
    let badges = badges.borrow();
    let folders = folders.borrow();
    let filtered: Vec<&AppData> = all
        .iter()
        .filter(|app| {
            if !show_hidden && hidden.contains(&app.package) {
                return false;
            }
            query.is_empty() || app.label.to_lowercase().contains(&query)
        })
        .collect();

    let mut grid_sorted: Vec<&AppData> = filtered.clone();
    grid_sorted.sort_by(|a, b| {
        let a_pinned = pinned.contains(&a.package);
        let b_pinned = pinned.contains(&b.package);
        if a_pinned != b_pinned {
            return b_pinned.cmp(&a_pinned);
        }
        a.label.to_lowercase().cmp(&b.label.to_lowercase())
    });
    let grid_entries: Vec<AppEntry> = grid_sorted
        .iter()
        .copied()
        .map(|app| to_entry(app, &pinned, &hidden, false, &icons, &badges))
        .collect();

    let mut entries: Vec<AppEntry> = Vec::new();
    if !query.is_empty() {
        let mut flat: Vec<AppEntry> = filtered
            .iter()
            .map(|app| to_entry(app, &pinned, &hidden, false, &icons, &badges))
            .collect();
        flat.sort_by(|a, b| {
            if a.pinned != b.pinned {
                return b.pinned.cmp(&a.pinned);
            }
            a.label.to_lowercase().cmp(&b.label.to_lowercase())
        });
        entries = flat;
        let contacts = if query.chars().count() >= 2 {
            apps::search_contacts(&query)
        } else {
            Vec::new()
        };
        if !contacts.is_empty() {
            entries.push(header_entry("Contacts"));
            for (name, number) in contacts {
                entries.push(contact_entry(&name, &number));
            }
        }
        let mut actions: Vec<AppEntry> = Vec::new();
        for action in QUICK_ACTIONS {
            if action.label.to_lowercase().contains(&query)
                || action.keywords.contains(&query)
            {
                actions.push(action_entry(action));
            }
        }
        if !actions.is_empty() {
            entries.push(header_entry("Quick actions"));
            entries.extend(actions);
        }
    } else {
        let pinned_apps: Vec<&AppData> =
            filtered.iter().filter(|a| pinned.contains(&a.package)).copied().collect();
        if !pinned_apps.is_empty() {
            entries.push(header_entry("Pinned"));
            for app in &pinned_apps {
                entries.push(to_entry(app, &pinned, &hidden, false, &icons, &badges));
            }
        }
        if !folders.is_empty() {
            entries.push(header_entry("Folders"));
            for (name, apps) in folders.iter() {
                entries.push(folder_entry(name, apps.len() as i32));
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
                entries.push(to_entry(app, &pinned, &hidden, false, &icons, &badges));
            }
        }
    }
    let mut dock_apps: Vec<&AppData> = all.iter().filter(|a| pinned.contains(&a.package)).collect();
    dock_apps.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
    dock_apps.truncate(5);
    let dock_entries: Vec<AppEntry> = dock_apps
        .iter()
        .map(|app| to_entry(app, &pinned, &hidden, false, &icons, &badges))
        .collect();
    ui.set_dock(ModelRc::new(VecModel::from(dock_entries)));
    ui.set_hidden_count(hidden.len() as i32);
    let grid_rows: Vec<GridRow> = grid_entries
        .chunks(4)
        .map(|chunk| GridRow {
            apps: ModelRc::new(VecModel::from(chunk.to_vec())),
        })
        .collect();
    let none = entries.is_empty();
    ui.set_grid_rows(ModelRc::new(VecModel::from(grid_rows)));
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
    badges: &Rc<RefCell<HashMap<String, apps::NotifInfo>>>,
) {
    let all = all.borrow();
    let recents = recents.borrow();
    let icons = icons.borrow();
    let badges = badges.borrow();
    let empty_pinned = HashSet::new();
    let empty_hidden = HashSet::new();
    let mut entries: Vec<AppEntry> = Vec::new();
    for package in recents.iter() {
        if let Some(app) = all.iter().find(|a| a.package == *package) {
            entries.push(to_entry(app, &empty_pinned, &empty_hidden, false, &icons, &badges));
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

fn apply_folders(ui: &MainWindow, folders: &Rc<RefCell<Vec<(String, Vec<String>)>>>) {
    let entries: Vec<FolderEntry> = folders
        .borrow()
        .iter()
        .map(|(name, apps)| FolderEntry {
            name: name.as_str().into(),
            count: apps.len() as i32,
        })
        .collect();
    ui.set_folder_list(ModelRc::new(VecModel::from(entries)));
}

fn apply_folder_editor(
    ui: &MainWindow,
    all: &Rc<RefCell<Vec<AppData>>>,
    icons: &Rc<RefCell<HashMap<String, slint::Image>>>,
    badges: &Rc<RefCell<HashMap<String, apps::NotifInfo>>>,
    folders: &Rc<RefCell<Vec<(String, Vec<String>)>>>,
) {
    let editing = ui.get_editing_folder().to_string();
    if editing.is_empty() {
        ui.set_folder_editor(ModelRc::new(VecModel::from(Vec::<AppEntry>::new())));
        return;
    }
    let all = all.borrow();
    let icons = icons.borrow();
    let badges = badges.borrow();
    let folders = folders.borrow();
    let empty_pinned = HashSet::new();
    let empty_hidden = HashSet::new();
    let members: HashSet<String> = folders
        .iter()
        .find(|(name, _)| *name == editing)
        .map(|(_, apps)| apps.iter().cloned().collect())
        .unwrap_or_default();
    let entries: Vec<AppEntry> = all
        .iter()
        .map(|app| {
            let mut entry = to_entry(app, &empty_pinned, &empty_hidden, false, &icons, &badges);
            entry.in_folder = members.contains(&app.package);
            entry
        })
        .collect();
    ui.set_folder_editor(ModelRc::new(VecModel::from(entries)));
}

fn apply_folder_view(
    ui: &MainWindow,
    all: &Rc<RefCell<Vec<AppData>>>,
    icons: &Rc<RefCell<HashMap<String, slint::Image>>>,
    badges: &Rc<RefCell<HashMap<String, apps::NotifInfo>>>,
    name: &str,
    packages: &[String],
) {
    let all = all.borrow();
    let icons = icons.borrow();
    let badges = badges.borrow();
    let empty_pinned = HashSet::new();
    let empty_hidden = HashSet::new();
    let entries: Vec<AppEntry> = packages
        .iter()
        .filter_map(|package| all.iter().find(|app| app.package == *package))
        .map(|app| to_entry(app, &empty_pinned, &empty_hidden, false, &icons, &badges))
        .collect();
    ui.set_folder_name(name.into());
    ui.set_folder_apps(ModelRc::new(VecModel::from(entries)));
}

fn reload(
    ui: &MainWindow,
    all: &Rc<RefCell<Vec<AppData>>>,
    pinned: &Rc<RefCell<HashSet<String>>>,
    hidden: &Rc<RefCell<HashSet<String>>>,
    recents: &Rc<RefCell<Vec<String>>>,
    icons: &Rc<RefCell<HashMap<String, slint::Image>>>,
    current_pack: &Rc<RefCell<String>>,
    badges: &Rc<RefCell<HashMap<String, apps::NotifInfo>>>,
    folders: &Rc<RefCell<Vec<(String, Vec<String>)>>>,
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
    *badges.borrow_mut() = apps::load_notifications();
    apply_icon_packs(ui, current_pack);
    apply_folders(ui, folders);
    apply_filter(ui, all, pinned, hidden, icons, badges, folders);
    apply_recents(ui, all, recents, icons, badges);
    if let Some(level) = apps::battery_level() {
        ui.set_battery_level(level);
    }
    if let Some(free) = apps::storage_free_gb() {
        ui.set_storage_free(format!("{:.1} GB free", free).into());
    }
    if let Some(argb) = apps::material_you_accent() {
        ui.set_my_accent(lifted_accent(argb));
    }
}

/// Build the weather widget text from the saved city and cached weather.
fn update_weather(ui: &MainWindow) {
    let city = ui.get_weather_city().to_string();
    if city.is_empty() {
        ui.set_weather_text("".into());
        return;
    }
    let info = apps::load_weather();
    let shown_city = if info.city.is_empty() {
        city
    } else {
        info.city.clone()
    };
    let text = if info.temp.is_empty() {
        let condition = if info.condition.is_empty() {
            "Loading..."
        } else {
            info.condition.as_str()
        };
        format!("{shown_city} · {condition}")
    } else if info.condition.is_empty() {
        format!("{shown_city} · {}", info.temp)
    } else {
        format!("{shown_city} · {} {}", info.temp, info.condition)
    };
    if ui.get_weather_text() != text {
        ui.set_weather_text(text.into());
    }
}

fn start_clock(ui: &MainWindow) -> slint::Timer {
    let ticks = Rc::new(Cell::new(0u32));
    let update = {
        let weak = ui.as_weak();
        let ticks = ticks.clone();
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
                update_weather(&ui);
                let count = ticks.get().wrapping_add(1);
                ticks.set(count);
                if count % 1800 == 0 {
                    let city = ui.get_weather_city().to_string();
                    if !city.is_empty() {
                        let _ = apps::refresh_weather(&city);
                    }
                }
            }
        }
    };
    update();

    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_secs(1), update);
    timer
}

fn export_backup(
    ui: &MainWindow,
    pinned: &Rc<RefCell<HashSet<String>>>,
    hidden: &Rc<RefCell<HashSet<String>>>,
    recents: &Rc<RefCell<Vec<String>>>,
    current_pack: &Rc<RefCell<String>>,
    folders: &Rc<RefCell<Vec<(String, Vec<String>)>>>,
) -> Result<String, String> {
    let Some(path) = apps::backup_file() else {
        return Err("Backup storage is not available.".into());
    };
    let mut out = String::new();
    out.push_str(&format!("shape={}\n", ui.get_icon_shape()));
    out.push_str(&format!("density={}\n", ui.get_density()));
    out.push_str(&format!("theme={}\n", ui.get_theme()));
    out.push_str(&format!("grid={}\n", if ui.get_grid_mode() { 1 } else { 0 }));
    out.push_str(&format!("icon_pack={}\n", current_pack.borrow()));
    for package in pinned.borrow().iter() {
        out.push_str(&format!("pinned={package}\n"));
    }
    for package in hidden.borrow().iter() {
        out.push_str(&format!("hidden={package}\n"));
    }
    for package in recents.borrow().iter() {
        out.push_str(&format!("recents={package}\n"));
    }
    for (name, apps) in folders.borrow().iter() {
        out.push_str(&format!("folder={name}|{}\n", apps.join(",")));
    }
    std::fs::write(&path, out).map_err(|error| format!("Backup failed: {error}"))?;
    Ok(format!("Saved to {}", path.display()))
}

fn import_backup(
    ui: &MainWindow,
    pinned: &Rc<RefCell<HashSet<String>>>,
    hidden: &Rc<RefCell<HashSet<String>>>,
    recents: &Rc<RefCell<Vec<String>>>,
    current_pack: &Rc<RefCell<String>>,
    folders: &Rc<RefCell<Vec<(String, Vec<String>)>>>,
) -> Result<String, String> {
    let Some(path) = apps::backup_file() else {
        return Err("Backup storage is not available.".into());
    };
    let contents =
        std::fs::read_to_string(&path).map_err(|_| "No backup file found.".to_string())?;
    let mut pinned_set = HashSet::new();
    let mut hidden_set = HashSet::new();
    let mut recents_list = Vec::new();
    let mut folders_list: Vec<(String, Vec<String>)> = Vec::new();
    let mut shape = ui.get_icon_shape();
    let mut density = ui.get_density();
    let mut theme = ui.get_theme();
    let mut grid = ui.get_grid_mode();
    let mut pack = current_pack.borrow().clone();
    for line in contents.lines() {
        let line = line.trim();
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key {
            "shape" => shape = value.parse::<i32>().unwrap_or(shape).clamp(0, 2),
            "density" => density = value.parse::<i32>().unwrap_or(density).clamp(0, 2),
            "theme" => theme = value.parse::<i32>().unwrap_or(theme).clamp(0, 4),
            "grid" => grid = value.trim() == "1",
            "icon_pack" => pack = value.to_string(),
            "pinned" if !value.is_empty() => {
                pinned_set.insert(value.to_string());
            }
            "hidden" if !value.is_empty() => {
                hidden_set.insert(value.to_string());
            }
            "recents" if !value.is_empty() => recents_list.push(value.to_string()),
            "folder" => {
                if let Some((name, apps)) = value.split_once('|') {
                    let name = name.trim();
                    if !name.is_empty() {
                        let apps: Vec<String> = apps
                            .split(',')
                            .map(|item| item.trim())
                            .filter(|item| !item.is_empty())
                            .map(|item| item.to_string())
                            .collect();
                        folders_list.push((name.to_string(), apps));
                    }
                }
            }
            _ => {}
        }
    }
    recents_list.truncate(6);
    *pinned.borrow_mut() = pinned_set;
    *hidden.borrow_mut() = hidden_set;
    *recents.borrow_mut() = recents_list;
    *current_pack.borrow_mut() = pack;
    *folders.borrow_mut() = folders_list;
    let _ = apps::save_folders(&folders.borrow());
    let _ = apps::save_pinned(&pinned.borrow());
    let _ = apps::save_hidden(&hidden.borrow());
    let _ = apps::save_recents(&recents.borrow());
    let _ = apps::save_icon_shape(shape);
    let _ = apps::save_density(density);
    let _ = apps::save_theme(theme);
    let _ = apps::save_grid_mode(grid);
    let _ = apps::save_icon_pack(&current_pack.borrow());
    ui.set_icon_shape(shape);
    ui.set_density(density);
    ui.set_theme(theme);
    ui.set_grid_mode(grid);
    Ok(format!("Loaded from {}", path.display()))
}

fn start_badge_refresh(
    ui: &MainWindow,
    all: &Rc<RefCell<Vec<AppData>>>,
    pinned: &Rc<RefCell<HashSet<String>>>,
    hidden: &Rc<RefCell<HashSet<String>>>,
    recents: &Rc<RefCell<Vec<String>>>,
    icons: &Rc<RefCell<HashMap<String, slint::Image>>>,
    badges: &Rc<RefCell<HashMap<String, apps::NotifInfo>>>,
    folders: &Rc<RefCell<Vec<(String, Vec<String>)>>>,
) -> slint::Timer {
    let weak = ui.as_weak();
    let all = all.clone();
    let pinned = pinned.clone();
    let hidden = hidden.clone();
    let recents = recents.clone();
    let icons = icons.clone();
    let badges = badges.clone();
    let folders = folders.clone();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(2),
        move || {
            let fresh = apps::load_notifications();
            if *badges.borrow() == fresh {
                return;
            }
            *badges.borrow_mut() = fresh;
            if let Some(ui) = weak.upgrade() {
                apply_filter(&ui, &all, &pinned, &hidden, &icons, &badges, &folders);
                apply_recents(&ui, &all, &recents, &icons, &badges);
            }
        },
    );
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
    let badges: Rc<RefCell<HashMap<String, apps::NotifInfo>>> = Rc::new(RefCell::new(apps::load_notifications()));
    let folders: Rc<RefCell<Vec<(String, Vec<String>)>>> =
        Rc::new(RefCell::new(apps::load_folders()));
    ui.set_icon_shape(apps::load_icon_shape());
    ui.set_density(apps::load_density());
    ui.set_theme(apps::load_theme());
    ui.set_grid_mode(apps::load_grid_mode());
    ui.set_note_text(apps::load_note().into());
    let saved_city = apps::load_weather_city();
    ui.set_weather_city(saved_city.as_str().into());
    ui.set_weather_input(saved_city.as_str().into());
    update_weather(&ui);
    if !saved_city.is_empty() {
        let _ = apps::refresh_weather(&saved_city);
    }
    if let Some(argb) = apps::material_you_accent() {
        ui.set_my_accent(lifted_accent(argb));
    }

    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let recents = recents.clone();
        let icons = icons.clone();
        let current_pack = current_pack.clone();
        let badges = badges.clone();
        let folders = folders.clone();
        ui.on_refresh(move || {
            if let Some(ui) = weak.upgrade() {
                reload(&ui, &all, &pinned, &hidden, &recents, &icons, &current_pack, &badges, &folders);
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
        let badges = badges.clone();
        let folders = folders.clone();
        let contacts_asked: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        ui.on_search(move |text| {
            if text.chars().count() >= 2
                && !contacts_asked.get()
                && !apps::contacts_permission_granted()
            {
                contacts_asked.set(true);
                apps::request_contacts_permission();
            }
            if let Some(ui) = weak.upgrade() {
                apply_filter(&ui, &all, &pinned, &hidden, &icons, &badges, &folders);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let recents = recents.clone();
        let icons = icons.clone();
        let badges = badges.clone();
        let folders = folders.clone();
        ui.on_launch(move |package| {
            if let Some(ui) = weak.upgrade() {
                let package = package.to_string();
                if let Some(folder_name) = package.strip_prefix("folder:") {
                    let packages = folders
                        .borrow()
                        .iter()
                        .find(|(name, _)| name == folder_name)
                        .map(|(_, apps)| apps.clone())
                        .unwrap_or_default();
                    apply_folder_view(&ui, &all, &icons, &badges, folder_name, &packages);
                    ui.set_show_folder(true);
                    ui.set_status("".into());
                } else if let Some(number) = package.strip_prefix("contact:") {
                    if let Err(error) = apps::dial_number(number) {
                        ui.set_status(error.into());
                    } else {
                        ui.set_status("".into());
                    }
                } else if let Some(action_id) = package.strip_prefix("action:") {
                    if let Err(error) = apps::launch_action(action_id) {
                        ui.set_status(error.into());
                    } else {
                        ui.set_status("".into());
                    }
                } else if let Err(error) = apps::launch(&package) {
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
                    apply_recents(&ui, &all, &recents, &icons, &badges);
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
        let badges = badges.clone();
        let folders = folders.clone();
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
                apply_filter(&ui, &all, &pinned, &hidden, &icons, &badges, &folders);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let icons = icons.clone();
        let badges = badges.clone();
        let folders = folders.clone();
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
                apply_filter(&ui, &all, &pinned, &hidden, &icons, &badges, &folders);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let icons = icons.clone();
        let badges = badges.clone();
        let folders = folders.clone();
        ui.on_toggle_hidden(move || {
            if let Some(ui) = weak.upgrade() {
                let current = ui.get_show_hidden();
                ui.set_show_hidden(!current);
                apply_filter(&ui, &all, &pinned, &hidden, &icons, &badges, &folders);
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
        let last_tap: Rc<RefCell<Option<std::time::Instant>>> = Rc::new(RefCell::new(None));
        ui.on_clock_tap(move || {
            let now = std::time::Instant::now();
            let mut last = last_tap.borrow_mut();
            let double = last
                .map(|previous| now.duration_since(previous) <= Duration::from_millis(400))
                .unwrap_or(false);
            *last = if double { None } else { Some(now) };
            if double {
                if let Some(ui) = weak.upgrade() {
                    if let Err(error) = apps::lock_screen() {
                        ui.set_status(error.into());
                    }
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
        ui.on_cycle_density(move || {
            if let Some(ui) = weak.upgrade() {
                let next = (ui.get_density() + 1) % 3;
                ui.set_density(next);
                let _ = apps::save_density(next);
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_cycle_theme(move || {
            if let Some(ui) = weak.upgrade() {
                let next = (ui.get_theme() + 1) % 5;
                ui.set_theme(next);
                if next == 3 {
                    if let Some(argb) = apps::material_you_accent() {
                        ui.set_my_accent(lifted_accent(argb));
                    }
                }
                let _ = apps::save_theme(next);
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_toggle_grid(move || {
            if let Some(ui) = weak.upgrade() {
                let next = !ui.get_grid_mode();
                ui.set_grid_mode(next);
                let _ = apps::save_grid_mode(next);
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_open_weather(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_show_backup(false);
                ui.set_weather_input(ui.get_weather_city());
                ui.set_show_weather(true);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_close_weather(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_show_weather(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_save_weather(move || {
            if let Some(ui) = weak.upgrade() {
                let city = ui.get_weather_input().trim().to_string();
                let city: String = city.chars().take(40).collect();
                if let Err(error) = apps::save_weather_city(&city) {
                    ui.set_status(error.into());
                } else {
                    ui.set_weather_city(city.as_str().into());
                    ui.set_weather_text("".into());
                    if !city.is_empty() {
                        let _ = apps::refresh_weather(&city);
                    }
                    update_weather(&ui);
                    ui.set_status("".into());
                }
                ui.set_show_weather(false);
            }
        });
    }

    {
        let weak = ui.as_weak();
        let current_pack = current_pack.clone();
        ui.on_open_icon_packs(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_show_backup(false);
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
        let badges = badges.clone();
        let folders = folders.clone();
        ui.on_select_icon_pack(move |package| {
            if let Some(ui) = weak.upgrade() {
                let package = package.to_string();
                let _ = apps::save_icon_pack(&package);
                *current_pack.borrow_mut() = package;
                ui.set_show_icon_packs(false);
                reload(&ui, &all, &pinned, &hidden, &recents, &icons, &current_pack, &badges, &folders);
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_open_backup(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_backup_message("".into());
                ui.set_show_backup(true);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_close_backup(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_show_backup(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let recents = recents.clone();
        let current_pack = current_pack.clone();
        let folders = folders.clone();
        ui.on_export_backup(move || {
            if let Some(ui) = weak.upgrade() {
                let message = match export_backup(&ui, &pinned, &hidden, &recents, &current_pack, &folders) {
                    Ok(text) => text,
                    Err(error) => error,
                };
                ui.set_backup_message(message.into());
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
        let badges = badges.clone();
        let folders = folders.clone();
        ui.on_import_backup(move || {
            if let Some(ui) = weak.upgrade() {
                match import_backup(&ui, &pinned, &hidden, &recents, &current_pack, &folders) {
                    Ok(message) => {
                        ui.set_backup_message(message.into());
                        reload(&ui, &all, &pinned, &hidden, &recents, &icons, &current_pack, &badges, &folders);
                    }
                    Err(error) => ui.set_backup_message(error.into()),
                }
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_open_notification_access(move || {
            if let Some(ui) = weak.upgrade() {
                if let Err(error) = apps::open_notification_access() {
                    ui.set_status(error.into());
                } else {
                    ui.set_status("".into());
                }
            }
        });
    }

    {
        let weak = ui.as_weak();
        ui.on_close_folder(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_show_folder(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_open_default_home(move || {
            if let Some(ui) = weak.upgrade() {
                if let Err(error) = apps::launch_action("default_home") {
                    ui.set_status(error.into());
                } else {
                    ui.set_status("".into());
                }
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_open_note(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_show_backup(false);
                ui.set_show_note(true);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_close_note(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_note_text(apps::load_note().into());
                ui.set_show_note(false);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_save_note(move || {
            if let Some(ui) = weak.upgrade() {
                let text = ui.get_note_text().to_string();
                if let Err(error) = apps::save_note(&text) {
                    ui.set_status(error.into());
                } else {
                    ui.set_status("".into());
                }
                ui.set_show_note(false);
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
        let badges = badges.clone();
        let folders = folders.clone();
        ui.on_import_nova(move || {
            if let Some(ui) = weak.upgrade() {
                match apps::import_nova() {
                    Ok(message) => {
                        let (imported_pinned, imported_folders) = apps::load_nova_import();
                        if !imported_pinned.is_empty() || !imported_folders.is_empty() {
                            {
                                let mut set = pinned.borrow_mut();
                                for package in imported_pinned {
                                    set.insert(package);
                                }
                                let _ = apps::save_pinned(&set);
                            }
                            {
                                let mut list = folders.borrow_mut();
                                for (name, apps_list) in imported_folders {
                                    if let Some((_, existing)) =
                                        list.iter_mut().find(|(existing, _)| *existing == name)
                                    {
                                        *existing = apps_list;
                                    } else {
                                        list.push((name, apps_list));
                                    }
                                }
                                let _ = apps::save_folders(&list);
                            }
                        }
                        ui.set_backup_message(message.into());
                        reload(
                            &ui, &all, &pinned, &hidden, &recents, &icons, &current_pack, &badges,
                            &folders,
                        );
                    }
                    Err(error) => ui.set_backup_message(error.into()),
                }
            }
        });
    }

    {
        let weak = ui.as_weak();
        let folders = folders.clone();
        ui.on_open_folders(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_show_backup(false);
                ui.set_editing_folder("".into());
                ui.set_new_folder_name("".into());
                apply_folders(&ui, &folders);
                ui.set_show_folders(true);
            }
        });
    }
    {
        let weak = ui.as_weak();
        ui.on_close_folders(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_show_folders(false);
                ui.set_editing_folder("".into());
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let icons = icons.clone();
        let badges = badges.clone();
        let folders = folders.clone();
        ui.on_create_folder(move |name| {
            if let Some(ui) = weak.upgrade() {
                let name = name.trim().to_string();
                if name.is_empty()
                    || name.contains('=')
                    || name.contains('\n')
                    || name.contains('|')
                {
                    return;
                }
                let name: String = name.chars().take(24).collect();
                {
                    let mut list = folders.borrow_mut();
                    if !list.iter().any(|(existing, _)| *existing == name) {
                        list.push((name.clone(), Vec::new()));
                        let _ = apps::save_folders(&list);
                    }
                }
                ui.set_new_folder_name("".into());
                ui.set_editing_folder(name.into());
                apply_folder_editor(&ui, &all, &icons, &badges, &folders);
                apply_folders(&ui, &folders);
                apply_filter(&ui, &all, &pinned, &hidden, &icons, &badges, &folders);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let icons = icons.clone();
        let badges = badges.clone();
        let folders = folders.clone();
        ui.on_edit_folder(move |name| {
            if let Some(ui) = weak.upgrade() {
                ui.set_editing_folder(name);
                apply_folder_editor(&ui, &all, &icons, &badges, &folders);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let icons = icons.clone();
        let badges = badges.clone();
        let folders = folders.clone();
        ui.on_delete_folder(move |name| {
            if let Some(ui) = weak.upgrade() {
                let name = name.to_string();
                {
                    let mut list = folders.borrow_mut();
                    list.retain(|(existing, _)| existing != &name);
                    let _ = apps::save_folders(&list);
                }
                ui.set_editing_folder("".into());
                apply_folders(&ui, &folders);
                apply_filter(&ui, &all, &pinned, &hidden, &icons, &badges, &folders);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let all = all.clone();
        let pinned = pinned.clone();
        let hidden = hidden.clone();
        let icons = icons.clone();
        let badges = badges.clone();
        let folders = folders.clone();
        ui.on_toggle_folder_app(move |package| {
            if let Some(ui) = weak.upgrade() {
                let editing = ui.get_editing_folder().to_string();
                if editing.is_empty() {
                    return;
                }
                let package = package.to_string();
                {
                    let mut list = folders.borrow_mut();
                    if let Some((_, apps)) = list.iter_mut().find(|(name, _)| *name == editing) {
                        if let Some(index) = apps.iter().position(|item| *item == package) {
                            apps.remove(index);
                        } else {
                            apps.push(package);
                        }
                    }
                    let _ = apps::save_folders(&list);
                }
                apply_folder_editor(&ui, &all, &icons, &badges, &folders);
                apply_folders(&ui, &folders);
                apply_filter(&ui, &all, &pinned, &hidden, &icons, &badges, &folders);
            }
        });
    }
    {
        let weak = ui.as_weak();
        let folders = folders.clone();
        ui.on_close_folder_editor(move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_editing_folder("".into());
                apply_folders(&ui, &folders);
            }
        });
    }

    reload(&ui, &all, &pinned, &hidden, &recents, &icons, &current_pack, &badges, &folders);
    apply_icon_packs(&ui, &current_pack);
    let _badge_timer = start_badge_refresh(
        &ui, &all, &pinned, &hidden, &recents, &icons, &badges, &folders,
    );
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
