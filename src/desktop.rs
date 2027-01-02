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

fn clear_icon_resolution_cache() {
    if let Some(cache) = ICON_RESOLUTION_CACHE.get()
        && let Ok(mut cache) = cache.lock()
    {
        cache.clear();
    }
}

pub(crate) fn application_directories() -> Vec<PathBuf> {
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|home| !home.is_empty())
                .map(|home| PathBuf::from(home).join(".local/share"))
        });
    let data_dirs = std::env::var("XDG_DATA_DIRS")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "/usr/local/share:/usr/share".to_owned());
    application_directories_from(data_home.as_deref(), &data_dirs)
}

fn application_directories_from(data_home: Option<&Path>, data_dirs: &str) -> Vec<PathBuf> {
    let mut directories = Vec::new();
    if let Some(home) = data_home {
        push_directory(&mut directories, home.join("applications"));
        push_directory(
            &mut directories,
            home.join("flatpak/exports/share/applications"),
        );
    }
    for root in data_dirs.split(':').filter(|value| !value.is_empty()) {
        let root = Path::new(root);
        if root.is_absolute() {
            push_directory(&mut directories, root.join("applications"));
        }
    }
    push_directory(
        &mut directories,
        PathBuf::from("/var/lib/flatpak/exports/share/applications"),
    );
    directories
}

fn push_directory(directories: &mut Vec<PathBuf>, directory: PathBuf) {
    if !directories.contains(&directory) {
        directories.push(directory);
    }
}

fn discover_applications() -> Vec<DesktopApp> {
    clear_icon_resolution_cache();
    let mut by_id = BTreeMap::new();
    for app_info in gio::AppInfo::all().into_iter() {
        let desktop_app = app_info.clone().downcast::<gio::DesktopAppInfo>().ok();
        let hidden = desktop_app
            .as_ref()
            .map(|app| app.boolean("Hidden"))
            .unwrap_or(false);
        let no_display = desktop_app
            .as_ref()
            .map(|app| app.boolean("NoDisplay"))
            .unwrap_or(false);
        if hidden || no_display {
            continue;
        }
        let Some(desktop_file) = app_info.id().map(|id| id.to_string()) else {
            continue;
        };
        let name = app_info.display_name().to_string();
        if name.trim().is_empty() {
            continue;
        }
        let startup_wm_class = desktop_app
            .as_ref()
            .and_then(|app| app.startup_wm_class())
            .map(|value| value.to_string());
        let flatpak_id = desktop_app
            .as_ref()
            .and_then(|app| app.string("X-Flatpak"))
            .map(|value| value.to_string());
        let executable = app_info.executable();
        let executable_name = executable
            .file_name()
            .and_then(|name| name.to_str())
            .map(str::to_owned);
        let matching_app_ids = build_matching_app_ids(
            &desktop_file,
            startup_wm_class.as_deref(),
            flatpak_id.as_deref(),
            executable_name.as_deref(),
            &name,
        );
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

fn build_matching_app_ids(
    desktop_file: &str,
    startup_wm_class: Option<&str>,
    flatpak_id: Option<&str>,
    executable: Option<&str>,
    name: &str,
) -> Vec<String> {
    let mut aliases = Vec::new();
    push_alias(&mut aliases, desktop_file);
    if let Some(stem) = desktop_file.strip_suffix(".desktop") {
        push_alias(&mut aliases, stem);
    }
    for alias in [startup_wm_class, flatpak_id, executable, Some(name)]
        .into_iter()
        .flatten()
    {
        push_alias(&mut aliases, alias);
    }
    aliases
}

fn push_alias(aliases: &mut Vec<String>, alias: &str) {
    let alias = alias.trim();
    if !alias.is_empty()
        && !aliases
            .iter()
            .any(|existing| existing.eq_ignore_ascii_case(alias))
    {
        aliases.push(alias.to_owned());
    }
}

pub(crate) async fn discover_applications_async() -> Vec<DesktopApp> {
    let (sender, receiver) = iced::futures::channel::oneshot::channel();
    std::thread::spawn(move || {
        let _ = sender.send(discover_applications());
    });
    receiver.await.unwrap_or_default()
}

pub(crate) fn discover_applications_task() -> Task<Message> {
    Task::perform(discover_applications_async(), Message::ApplicationsLoaded)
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

#[cfg(test)]
mod tests {
    use super::{application_directories_from, build_matching_app_ids};
    use std::path::{Path, PathBuf};

    #[test]
    fn application_directories_include_user_system_and_flatpak() {
        let directories = application_directories_from(
            Some(Path::new("/home/meow/.local/share")),
            "/usr/local/share:/usr/share:/usr/share",
        );

        assert_eq!(
            directories,
            vec![
                PathBuf::from("/home/meow/.local/share/applications"),
                PathBuf::from("/home/meow/.local/share/flatpak/exports/share/applications"),
                PathBuf::from("/usr/local/share/applications"),
                PathBuf::from("/usr/share/applications"),
                PathBuf::from("/var/lib/flatpak/exports/share/applications"),
            ]
        );
    }

    #[test]
    fn builds_aliases_from_desktop_entry_metadata() {
        let aliases = build_matching_app_ids(
            "visual-studio-code.desktop",
            Some("Code"),
            Some("com.visualstudio.code"),
            Some("code"),
            "Visual Studio Code",
        );

        assert_eq!(
            aliases,
            vec![
                "visual-studio-code.desktop",
                "visual-studio-code",
                "Code",
                "com.visualstudio.code",
                "Visual Studio Code",
            ]
        );
    }

    #[test]
    fn aliases_are_trimmed_and_deduplicated_case_insensitively() {
        let aliases = build_matching_app_ids(
            "firefox.desktop",
            Some("firefox"),
            None,
            Some("  "),
            "Firefox",
        );

        assert_eq!(aliases, vec!["firefox.desktop", "firefox"]);
    }
}
