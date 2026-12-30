use crate::app::{CachedIconHandle, DesktopApp, Message};
use crate::ui::ellipsize_name;
use gio::prelude::*;
use iced::widget::image;
use iced::{Element, Length, Task};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

static ICON_RESOLUTION_CACHE: OnceLock<Mutex<HashMap<String, Option<PathBuf>>>> = OnceLock::new();
static ICON_HANDLE_CACHE: OnceLock<Mutex<HashMap<PathBuf, CachedIconHandle>>> = OnceLock::new();

fn discover_applications() -> Vec<DesktopApp> {
    let mut by_id = BTreeMap::new();
    for app_info in gio::AppInfo::all()
        .into_iter()
        .filter(|app| app.should_show())
    {
        let Some(desktop_file) = app_info.id().map(|id| id.to_string()) else {
            continue;
        };
        let name = app_info.display_name().to_string();
        if name.trim().is_empty() {
            continue;
        }
        let mut matching_app_ids = vec![desktop_file.clone()];
        if let Some(stem) = desktop_file.strip_suffix(".desktop") {
            matching_app_ids.push(stem.to_owned());
        }
        if let Ok(desktop_app) = app_info.clone().downcast::<gio::DesktopAppInfo>()
            && let Some(wm_class) = desktop_app.startup_wm_class()
            && !wm_class.trim().is_empty()
        {
            matching_app_ids.push(wm_class.to_string());
        }
        let (file_icon_path, themed_icon_names) =
            app_info.icon().map(resolve_gio_icon).unwrap_or_default();
        let icon_path =
            file_icon_path.or_else(|| themed_icon_names.iter().find_map(|name| resolve_icon(name)));
        let display_name = ellipsize_name(&name, 26);
        let search_name = name.to_lowercase();
        let search_desktop_file = desktop_file.to_lowercase();
        by_id.entry(desktop_file.clone()).or_insert(DesktopApp {
            name,
            display_name,
            search_name,
            desktop_file,
            search_desktop_file,
            icon_path,
            matching_app_ids,
        });
    }
    let _ = fallback_icon_path();
    let mut apps: Vec<_> = by_id.into_values().collect();
    apps.sort_by(|left, right| {
        left.search_name
            .cmp(&right.search_name)
            .then_with(|| left.desktop_file.cmp(&right.desktop_file))
    });
    apps
}

pub(crate) fn discover_applications_task() -> Task<Message> {
    Task::perform(
        async {
            let (sender, receiver) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let _ = sender.send(discover_applications());
            });
            receiver.await.unwrap_or_default()
        },
        Message::ApplicationsLoaded,
    )
}

fn resolve_gio_icon(icon: gio::Icon) -> (Option<PathBuf>, Vec<String>) {
    if let Ok(file_icon) = icon.clone().downcast::<gio::FileIcon>()
        && let Some(path) = file_icon.file().path()
    {
        return (Some(path), Vec::new());
    }
    if let Ok(themed_icon) = icon.downcast::<gio::ThemedIcon>() {
        return (
            None,
            themed_icon
                .names()
                .iter()
                .map(|name| name.to_string())
                .collect(),
        );
    }
    (None, Vec::new())
}

pub(crate) fn app_icon_path(app: &DesktopApp) -> Option<&Path> {
    app.icon_path.as_deref()
}

pub(crate) fn fallback_icon_path() -> Option<&'static Path> {
    static FALLBACK: OnceLock<Option<PathBuf>> = OnceLock::new();
    FALLBACK
        .get_or_init(|| resolve_icon("application-x-executable"))
        .as_deref()
}

pub(crate) fn resolve_icon(icon: &str) -> Option<PathBuf> {
    let cache = ICON_RESOLUTION_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(cache) = cache.lock()
        && let Some(path) = cache.get(icon)
    {
        return path.clone();
    }

    let direct = PathBuf::from(icon);
    let resolved = if direct.is_file() {
        Some(direct)
    } else {
        let theme = gtk_icon_theme_name().or_else(freedesktop_icons::default_theme_gtk);
        let lookup = freedesktop_icons::lookup(icon).with_size(48).with_scale(1);
        match theme {
            Some(theme) => lookup.with_theme(&theme).with_cache().find(),
            None => lookup.with_cache().find(),
        }
    };
    if let Ok(mut cache) = cache.lock() {
        cache.insert(icon.to_owned(), resolved.clone());
    }
    resolved
}

fn gtk_icon_theme_name() -> Option<String> {
    static THEME_NAME: OnceLock<Option<String>> = OnceLock::new();
    THEME_NAME.get_or_init(load_gtk_icon_theme_name).clone()
}

fn load_gtk_icon_theme_name() -> Option<String> {
    let config_home = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")));
    let config_home = config_home?;
    for toolkit in ["gtk-4.0", "gtk-3.0"] {
        let settings = config_home.join(toolkit).join("settings.ini");
        let Ok(contents) = fs::read_to_string(settings) else {
            continue;
        };
        if let Some(value) = contents
            .lines()
            .find_map(|line| {
                let (key, value) = line.trim().split_once('=')?;
                (key.trim() == "gtk-icon-theme-name")
                    .then(|| value.trim().trim_matches(['\"', '\'']).to_owned())
            })
            .filter(|value| !value.is_empty())
        {
            return Some(value);
        }
    }
    None
}

pub(crate) fn icon_element(path: &Path, size: f32, opacity: f32) -> Element<'static, Message> {
    icon_handle_element(cached_icon_handle(path), size, opacity)
}

pub(crate) fn icon_handle_element(
    handle: CachedIconHandle,
    size: f32,
    opacity: f32,
) -> Element<'static, Message> {
    match handle {
        CachedIconHandle::Image(handle) => image(handle)
            .opacity(opacity)
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .into(),
        CachedIconHandle::Svg(handle) => iced::widget::svg(handle)
            .opacity(opacity)
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .into(),
    }
}

pub(crate) fn cached_icon_handle(path: &Path) -> CachedIconHandle {
    let cache = ICON_HANDLE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(cache) = cache.lock()
        && let Some(handle) = cache.get(path)
    {
        return handle.clone();
    }

    let handle = if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
    {
        CachedIconHandle::Svg(iced::widget::svg::Handle::from_path(path))
    } else {
        CachedIconHandle::Image(image::Handle::from_path(path))
    };
    if let Ok(mut cache) = cache.lock() {
        cache.insert(path.to_path_buf(), handle.clone());
    }
    handle
}
