use config::{
    AnimationStyle, BackgroundMode, BorderStyle, Config, IndicatorStyle, PinnedApplicationConfig,
    RendererBackend, ScrollbarMode, VisibilityMode, WorkspaceMode, dock_items_width,
    dock_pill_height,
};
use gio::prelude::*;
use iced::keyboard::{self, Key, key::Named};
use iced::time::Instant;
use iced::widget::operation;
use iced::widget::{container, image, scrollable, text};
use iced::{Alignment, Color, Element, Length, Padding, Subscription, Task};
use iced_exwlshell::actions::RegionActionCB;
use iced_exwlshell::build_pattern::daemon;
use iced_exwlshell::reexport::{
    Anchor, KeyboardInteractivity, Layer, LayerSize, Margin, NewLayerShellSettings, OutputOption,
};
use iced_exwlshell::settings::{ExWlSettings, LayerShellSettings};
use std::sync::OnceLock;
use std::time::Duration;
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

mod app;
mod config;
mod domain;
mod niri;
mod ui;
use app::{
    ColorPickerState, ColorTarget, ContextTarget, DesktopApp, DockHoverItem, DragSource, Message,
    PickerSpike, SettingsChange, SettingsChoiceOption, SettingsChoiceTarget, SettingsFocusTarget,
    SettingsInputTarget, SettingsSliderTarget, new_pointer_filter, redraw_scope, schedule_hide,
    subscription, update,
};
use ui::{context_item_anchor, dock_view, popup_view, *};

const APP_LIST_ID: &str = "picker-app-list";
const COLOR_PICKER_WIDTH: f32 = 312.0;
const COLOR_PICKER_HEIGHT: f32 = 300.0;
const POPUP_SURFACE_EXTRA_HEIGHT: u32 = 468;
const COLOR_PICKER_SURFACE_EXTRA_HEIGHT: u32 = COLOR_PICKER_HEIGHT as u32 + 8;
static ICON_RESOLUTION_CACHE: OnceLock<std::sync::Mutex<HashMap<String, Option<PathBuf>>>> =
    OnceLock::new();
static ICON_HANDLE_CACHE: OnceLock<std::sync::Mutex<HashMap<PathBuf, app::CachedIconHandle>>> =
    OnceLock::new();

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

fn discover_applications_task() -> Task<Message> {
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

fn resolve_icon(icon: &str) -> Option<PathBuf> {
    let cache = ICON_RESOLUTION_CACHE.get_or_init(|| std::sync::Mutex::new(HashMap::new()));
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

fn toggle_context_menu(state: &mut PickerSpike, target: ContextTarget) -> Task<Message> {
    let target_is_open = state.context_target.as_ref() == Some(&target);
    let anchor = (!target_is_open).then(|| context_item_anchor(state, &target));
    state.context_target = (!target_is_open).then_some(target);
    state.color_picker = None;
    state.context_anchor = anchor;
    state.picker_open = !target_is_open;
    state.settings_open = false;
    state.dock_visible = true;
    let (inside_dock, inside_trigger) = pointer_over_dock_area(state);
    state.pointer_inside_dock = inside_dock;
    state.pointer_inside_trigger = inside_trigger;
    state.hide_generation = state.hide_generation.wrapping_add(1);
    if let Some(id) = state.surface_id {
        let region = Task::done(input_region_message(id, state, true));
        if target_is_open
            && state.auto_hide
            && !state.pointer_inside_dock
            && !state.pointer_inside_trigger
        {
            return Task::batch([region, schedule_hide(state, id)]);
        }
        return region;
    }
    Task::none()
}

fn matching_window_index(
    windows: &[domain::Window],
    pin: &PinnedApplicationConfig,
    app: Option<&DesktopApp>,
) -> Option<usize> {
    let mut first_match = None;
    for (index, window) in windows.iter().enumerate() {
        let matches = window
            .app_id
            .as_deref()
            .is_some_and(|id| pin_matches_app_id(pin, app, id));
        if !matches {
            continue;
        }
        if window.is_focused {
            return Some(index);
        }
        first_match.get_or_insert(index);
    }
    first_match
}

fn rebuild_app_indices(state: &mut PickerSpike) {
    let mut apps_by_desktop_file = HashMap::with_capacity(state.applications.len());
    let mut apps_by_id = HashMap::with_capacity(state.applications.len());
    for (index, app) in state.applications.iter().enumerate() {
        apps_by_desktop_file
            .entry(app.desktop_file.clone())
            .or_insert(index);
        for app_id in &app.matching_app_ids {
            apps_by_id.entry(app_id.to_lowercase()).or_insert(index);
        }
    }
    state.dock_derived.apps_by_desktop_file = apps_by_desktop_file;
    state.dock_derived.apps_by_id = apps_by_id;
}

fn rebuild_dock_derived(state: &mut PickerSpike) {
    let windows = &state.niri_state.windows;
    let apps_by_desktop_file = &state.dock_derived.apps_by_desktop_file;
    let apps_by_id = &state.dock_derived.apps_by_id;

    let mut window_indices_by_id = HashMap::with_capacity(windows.len());
    let mut window_app_indices = Vec::with_capacity(windows.len());
    for (index, window) in windows.iter().enumerate() {
        window_indices_by_id.insert(window.id.0, index);
        let app_index = window
            .app_id
            .as_deref()
            .and_then(|app_id| apps_by_id.get(&app_id.to_lowercase()).copied());
        window_app_indices.push(app_index);
    }

    let mut matching_window_indices = HashMap::with_capacity(state.config.pinned.len());
    let mut represented = HashSet::with_capacity(state.config.pinned.len());
    for pin in &state.config.pinned {
        let app = apps_by_desktop_file
            .get(pin.desktop_file.as_str())
            .and_then(|&app_index| state.applications.get(app_index));
        let matched = matching_window_index(windows, pin, app);
        if let Some(index) = matched {
            represented.insert(index);
        }
        matching_window_indices.insert(pin.desktop_file.clone(), matched);
    }

    let active_workspace = state
        .niri_state
        .workspaces
        .iter()
        .find(|workspace| workspace.is_focused)
        .or_else(|| {
            state
                .niri_state
                .workspaces
                .iter()
                .find(|workspace| workspace.is_active)
        })
        .map(|workspace| workspace.id);
    let unpinned_window_indices = windows
        .iter()
        .enumerate()
        .filter(|(index, window)| {
            !represented.contains(index)
                && (state.config.behavior.workspace_mode == WorkspaceMode::AllWorkspaces
                    || window.workspace_id == active_workspace)
        })
        .map(|(index, _)| index)
        .collect();

    state.dock_derived.window_indices_by_id = window_indices_by_id;
    state.dock_derived.window_app_indices = window_app_indices;
    state.dock_derived.matching_window_indices = matching_window_indices;
    state.dock_derived.unpinned_window_indices = unpinned_window_indices;
}

pub(crate) fn matching_window_for_pin<'a>(
    state: &'a PickerSpike,
    desktop_file: &str,
) -> Option<&'a domain::Window> {
    let index = (*state
        .dock_derived
        .matching_window_indices
        .get(desktop_file)?)?;
    state.niri_state.windows.get(index)
}

pub(crate) fn unpinned_running_window_indices(state: &PickerSpike) -> &[usize] {
    &state.dock_derived.unpinned_window_indices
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

fn icon_element(path: &Path, size: f32, opacity: f32) -> Element<'static, Message> {
    icon_handle_element(cached_icon_handle(path), size, opacity)
}

pub(crate) fn icon_handle_element(
    handle: app::CachedIconHandle,
    size: f32,
    opacity: f32,
) -> Element<'static, Message> {
    match handle {
        app::CachedIconHandle::Image(handle) => image(handle)
            .opacity(opacity)
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .into(),
        app::CachedIconHandle::Svg(handle) => iced::widget::svg(handle)
            .opacity(opacity)
            .width(Length::Fixed(size))
            .height(Length::Fixed(size))
            .into(),
    }
}

pub(crate) fn cached_icon_handle(path: &Path) -> app::CachedIconHandle {
    let cache = ICON_HANDLE_CACHE.get_or_init(|| std::sync::Mutex::new(HashMap::new()));
    if let Ok(cache) = cache.lock()
        && let Some(handle) = cache.get(path)
    {
        return handle.clone();
    }

    let handle = if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("svg"))
    {
        app::CachedIconHandle::Svg(iced::widget::svg::Handle::from_path(path))
    } else {
        app::CachedIconHandle::Image(image::Handle::from_path(path))
    };
    if let Ok(mut cache) = cache.lock() {
        cache.insert(path.to_path_buf(), handle.clone());
    }
    handle
}

fn edit_settings_draft(state: &mut PickerSpike, change: SettingsChange) {
    let changed_color = match &change {
        SettingsChange::BackgroundColor(_) => Some(ColorTarget::Background),
        SettingsChange::GradientEndColor(_) => Some(ColorTarget::GradientEnd),
        SettingsChange::BorderColor(_) => Some(ColorTarget::Border),
        _ => None,
    };
    let draft = &mut state.settings_draft;
    match change {
        SettingsChange::BackgroundColor(value) => draft.dock.background_color = value,
        SettingsChange::BackgroundMode(value) => draft.dock.background_mode = value,
        SettingsChange::GradientEndColor(value) => draft.dock.background_end_color = value,
        SettingsChange::GradientAngle(value) => draft.dock.background_angle_deg = value,
        SettingsChange::BorderWidth(value) => draft.dock.border_width = value,
        SettingsChange::BorderStyle(value) => draft.dock.border_style = value,
        SettingsChange::BorderColor(value) => draft.dock.border_color = value,
        SettingsChange::Opacity(value) => draft.dock.opacity_percent = value,
        SettingsChange::IconSize(value) => draft.dock.icon_size = value,
        SettingsChange::Radius(value) => draft.dock.corner_radius = value,
        SettingsChange::Spacing(value) => draft.dock.spacing = value,
        SettingsChange::Padding(value) => draft.dock.padding = value,
        SettingsChange::Inset(value) => draft.dock.inset_px = value,
        SettingsChange::MaxWidth(value) => draft.dock.max_width = value,
        SettingsChange::HoverScale(value) => draft.dock.hover_scale_percent = value,
        SettingsChange::HoverDuration(value) => draft.dock.hover_animation_ms = value,
        SettingsChange::Scrollbar(value) => draft.dock.scrollbar = value,
        SettingsChange::Indicator(value) => draft.dock.indicator_style = value,
        SettingsChange::Visibility(value) => draft.behavior.visibility = value,
        SettingsChange::Animation(value) => draft.behavior.animation_style = value,
        SettingsChange::Workspace(value) => draft.behavior.workspace_mode = value,
        SettingsChange::RendererBackend(value) => draft.behavior.renderer_backend = value,
        SettingsChange::ShowDelay(value) => draft.behavior.show_delay_ms = value,
        SettingsChange::HideDelay(value) => draft.behavior.hide_delay_ms = value,
        SettingsChange::AnimationDuration(value) => draft.behavior.animation_duration_ms = value,
        SettingsChange::TriggerThickness(value) => draft.behavior.trigger_thickness_px = value,
        SettingsChange::Monitor(value) => draft.behavior.monitor = value,
    }
    state.settings_status = None;
    if let Some(target) = changed_color
        && let Some(picker) = state
            .color_picker
            .as_mut()
            .filter(|picker| picker.target == target)
    {
        picker.hex_input = settings_color(&state.settings_draft, target).to_owned();
        if let Some((hue, saturation, value, alpha)) = hex_to_hsva(&picker.hex_input) {
            picker.hue = hue;
            picker.saturation = saturation;
            picker.value = value;
            picker.alpha = alpha;
        }
    }
}

fn apply_settings_draft(state: &mut PickerSpike) -> Task<Message> {
    let mut candidate = state.settings_draft.clone();
    candidate.pinned = state.config.pinned.clone();
    if let Err(error) = candidate.validate() {
        state.settings_status = Some(format!("Settings not valid: {error}"));
        return Task::none();
    }
    if let Err(error) = config::save_user_config(&candidate) {
        state.settings_status = Some(format!("Could not save settings: {error}"));
        return Task::none();
    }

    let monitor_changed = state.config.behavior.monitor != candidate.behavior.monitor;
    let backend_changed =
        state.config.behavior.renderer_backend != candidate.behavior.renderer_backend;
    state.config = candidate.clone();
    state.settings_draft = candidate;
    state.opacity = f32::from(state.config.dock.opacity_percent);
    state.icon_size = f32::from(state.config.dock.icon_size);
    state.dock_background_color = config_color(&state.config.dock.background_color);
    state.dock_background_end_color = config_color(&state.config.dock.background_end_color);
    state.dock_border_color = config_color(&state.config.dock.border_color);
    state.auto_hide = state.config.behavior.visibility == VisibilityMode::AutoHide;
    rebuild_dock_derived(state);
    state.show_generation = state.show_generation.wrapping_add(1);
    state.hide_generation = state.hide_generation.wrapping_add(1);
    let (inside_dock, inside_trigger) = pointer_over_dock_area(state);
    state.pointer_inside_dock = inside_dock;
    state.pointer_inside_trigger = inside_trigger;
    state.dock_visible = !state.auto_hide || state.settings_open || state.picker_open;
    state.visibility_progress = if state.dock_visible { 1.0 } else { 0.0 };
    state.visibility_animation = visibility_animation(
        state.dock_visible,
        state.config.behavior.animation_duration_ms,
    );
    state.settings_status = Some(match (monitor_changed, backend_changed) {
        (true, true) => {
            "Settings saved. Monitor and renderer backend take effect after restarting the dock."
                .to_owned()
        }
        (true, false) => {
            "Settings saved. The selected monitor takes effect after restarting the dock."
                .to_owned()
        }
        (false, true) => {
            "Settings saved. The renderer backend takes effect after restarting the dock."
                .to_owned()
        }
        (false, false) => "Settings saved and applied.".to_owned(),
    });

    state
        .surface_id
        .map_or_else(Task::none, |id| dock_geometry_task(state, id))
}

fn settings_color(config: &Config, target: ColorTarget) -> &str {
    match target {
        ColorTarget::Background => &config.dock.background_color,
        ColorTarget::GradientEnd => &config.dock.background_end_color,
        ColorTarget::Border => &config.dock.border_color,
    }
}

fn set_settings_color(config: &mut Config, target: ColorTarget, value: String) {
    match target {
        ColorTarget::Background => config.dock.background_color = value,
        ColorTarget::GradientEnd => config.dock.background_end_color = value,
        ColorTarget::Border => config.dock.border_color = value,
    }
}

fn sync_color_picker(state: &mut PickerSpike) {
    let Some(picker) = state.color_picker.as_mut() else {
        return;
    };
    let target = picker.target;
    let hex = hsva_to_hex(picker.hue, picker.saturation, picker.value, picker.alpha);
    picker.hex_input = hex.clone();
    set_settings_color(&mut state.settings_draft, target, hex);
    state.settings_status = None;
}

fn hex_to_hsva(hex: &str) -> Option<(f32, f32, f32, f32)> {
    let hex = hex.strip_prefix('#')?;
    if hex.len() != 6 && hex.len() != 8 {
        return None;
    }
    if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let red = u8::from_str_radix(&hex[0..2], 16).ok()? as f32 / 255.0;
    let green = u8::from_str_radix(&hex[2..4], 16).ok()? as f32 / 255.0;
    let blue = u8::from_str_radix(&hex[4..6], 16).ok()? as f32 / 255.0;
    let alpha = if hex.len() == 8 {
        u8::from_str_radix(&hex[6..8], 16).ok()? as f32 / 255.0
    } else {
        1.0
    };
    let maximum = red.max(green).max(blue);
    let minimum = red.min(green).min(blue);
    let delta = maximum - minimum;
    let hue = if delta == 0.0 {
        0.0
    } else if maximum == red {
        60.0 * (((green - blue) / delta) % 6.0)
    } else if maximum == green {
        60.0 * ((blue - red) / delta + 2.0)
    } else {
        60.0 * ((red - green) / delta + 4.0)
    };
    Some((
        hue.rem_euclid(360.0),
        if maximum == 0.0 { 0.0 } else { delta / maximum },
        maximum,
        alpha,
    ))
}

fn hsva_to_color(hue: f32, saturation: f32, value: f32, alpha: f32) -> Color {
    let chroma = value * saturation;
    let x = chroma * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let m = value - chroma;
    let (red, green, blue) = match hue {
        h if h < 60.0 => (chroma, x, 0.0),
        h if h < 120.0 => (x, chroma, 0.0),
        h if h < 180.0 => (0.0, chroma, x),
        h if h < 240.0 => (0.0, x, chroma),
        h if h < 300.0 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    Color::from_rgba(
        (red + m).clamp(0.0, 1.0),
        (green + m).clamp(0.0, 1.0),
        (blue + m).clamp(0.0, 1.0),
        alpha.clamp(0.0, 1.0),
    )
}

fn hsva_to_hex(hue: f32, saturation: f32, value: f32, alpha: f32) -> String {
    let color = hsva_to_color(hue, saturation, value, alpha);
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (red, green, blue, alpha) = (
        channel(color.r),
        channel(color.g),
        channel(color.b),
        channel(color.a),
    );
    if alpha == u8::MAX {
        format!("#{red:02x}{green:02x}{blue:02x}")
    } else {
        format!("#{red:02x}{green:02x}{blue:02x}{alpha:02x}")
    }
}

fn visibility_animation(visible: bool, duration_ms: u16) -> iced::animation::Animation<bool> {
    iced::animation::Animation::new(visible)
        .duration(Duration::from_millis(u64::from(duration_ms)))
        .easing(iced::animation::Easing::Custom(smoothstep_easing))
}

fn smoothstep_easing(progress: f32) -> f32 {
    progress * progress * (3.0 - 2.0 * progress)
}

fn start_visibility_transition(state: &mut PickerSpike, target: f32) {
    let now = Instant::now();
    state.hovered_item = None;
    state.hover_animations.clear();
    state.visibility_progress = state.visibility_animation.interpolate(0.0, 1.0, now);
    state.visibility_animation =
        state
            .visibility_animation
            .clone()
            .duration(Duration::from_millis(u64::from(
                state.config.behavior.animation_duration_ms,
            )));
    state.visibility_animation.go_mut(target >= 0.5, now);
    state.visibility_progress = state.visibility_animation.interpolate(0.0, 1.0, now);
}

fn dock_input_width(state: &PickerSpike) -> u16 {
    // Keep this in step with the fixed-size widgets built in `view`: the scroll
    // viewport is the smaller of the natural row width and configured max width.
    let running = unpinned_running_window_indices(state).len();
    let row_width = dock_items_width(
        state.config.dock.icon_size,
        state.config.dock.padding,
        state.config.dock.spacing,
        state.config.pinned.len().saturating_add(running),
        running > 0,
    );
    let monitor_cap = if state.surface_width > 26 {
        state.surface_width - 26
    } else {
        u32::MAX
    };
    let viewport = row_width
        .min(u32::from(state.config.dock.max_width))
        .min(monitor_cap)
        .max(1);
    // Scroll viewport + 12px padding on each side + 2px pill padding.
    viewport.saturating_add(26).clamp(1, u32::from(u16::MAX)) as u16
}

fn dock_surface_height(state: &PickerSpike) -> u32 {
    dock_pill_height(&state.config.dock).saturating_add(u32::from(state.config.dock.inset_px))
}

fn popup_surface_height(state: &PickerSpike) -> u32 {
    dock_surface_height(state)
        .saturating_add(POPUP_SURFACE_EXTRA_HEIGHT)
        .saturating_add(COLOR_PICKER_SURFACE_EXTRA_HEIGHT)
}

fn popup_blocks_input(state: &PickerSpike) -> bool {
    state.picker_open
        || state.settings_open
        || state.color_picker.is_some()
        || state.context_target.is_some()
}

fn popup_surface_needed(state: &PickerSpike) -> bool {
    popup_blocks_input(state) || state.drag_source.is_some()
}

fn popup_keyboard_interactivity(state: &PickerSpike) -> KeyboardInteractivity {
    if popup_blocks_input(state) {
        KeyboardInteractivity::Exclusive
    } else {
        KeyboardInteractivity::None
    }
}

fn popup_layer_settings(state: &PickerSpike) -> NewLayerShellSettings {
    let output_option = state
        .config
        .behavior
        .monitor
        .clone()
        .map(OutputOption::OutputName)
        .unwrap_or(OutputOption::LastOutput);
    let keyboard_interactivity = popup_keyboard_interactivity(state);
    NewLayerShellSettings {
        size: LayerSize::fill_width(popup_surface_height(state)),
        layer: Layer::Overlay,
        anchor: Anchor::Bottom,
        exclusive_zone: Some(-1),
        margin: Some(Margin::default()),
        keyboard_interactivity,
        output_option,
        events_transparent: true,
        namespace: Some(namespace()),
        ..Default::default()
    }
}

fn focus_popup_widget(state: &mut PickerSpike, id: &'static str) -> Task<Message> {
    if state.popup_surface_ready {
        operation::focus(id)
    } else {
        state.pending_popup_focus = Some(id);
        Task::none()
    }
}

fn dock_geometry_height(state: &PickerSpike) -> u32 {
    effective_surface_height(state.surface_height, dock_surface_height(state))
}

fn popup_geometry_height(state: &PickerSpike) -> u32 {
    popup_surface_height(state)
}

fn effective_surface_height(measured: u32, requested: u32) -> u32 {
    if measured == 0 { requested } else { measured }
}

fn dock_height_from_config(dock: &config::DockConfig) -> u32 {
    dock_pill_height(dock)
}

fn pointer_is_over_pill(state: &PickerSpike, x: f32, y: f32) -> bool {
    let surface_width = (if state.surface_width > 0 {
        state.surface_width
    } else {
        u32::from(dock_input_width(state))
    }) as f32;
    let pill_width = (if state.pill_width > 0 {
        state.pill_width
    } else {
        u32::from(dock_input_width(state))
    }) as f32;
    let surface_height = dock_geometry_height(state) as f32;
    let pill_height = if state.pill_height > 0 {
        state.pill_height as f32
    } else {
        surface_height
    };
    let left = (surface_width - pill_width).max(0.0) / 2.0;
    let top = (surface_height - pill_height - f32::from(state.config.dock.inset_px)).max(0.0);
    x >= left && x < left + pill_width && y >= top && y < (top + pill_height).min(surface_height)
}

fn edge_trigger_height(state: &PickerSpike) -> u32 {
    u32::from(state.config.behavior.trigger_thickness_px)
        .max(u32::from(state.config.dock.inset_px).saturating_add(1))
}

fn pointer_is_in_trigger(state: &PickerSpike, y: f32) -> bool {
    pointer_is_in_trigger_at(y, dock_geometry_height(state), edge_trigger_height(state))
}

fn pointer_is_in_trigger_at(y: f32, surface_height: u32, trigger_height: u32) -> bool {
    let surface_height = surface_height as f32;
    y >= (surface_height - trigger_height as f32).max(0.0) && y <= surface_height
}

fn pointer_over_dock_area(state: &PickerSpike) -> (bool, bool) {
    let (position, surface_height) =
        if state.popup_surface_id.is_some() && state.pointer_surface == state.popup_surface_id {
            (state.popup_pointer_position, popup_geometry_height(state))
        } else if state.surface_id.is_some() && state.pointer_surface == state.surface_id {
            (state.pointer_position, dock_geometry_height(state))
        } else {
            return (false, false);
        };
    let Some((x, y)) = position else {
        return (false, false);
    };
    let dock_height = dock_geometry_height(state) as f32;
    let y_in_dock = dock_height - (surface_height as f32 - y);
    (
        pointer_is_over_pill(state, x, y_in_dock),
        pointer_is_in_trigger(state, y_in_dock),
    )
}

fn pin_drop_slot(state: &PickerSpike, x: f32, y: f32) -> Option<usize> {
    if !pointer_is_over_pill(state, x, y) {
        return None;
    }
    let dock_left = (state.surface_width as f32 - state.pill_width as f32) / 2.0;
    let icon_size = f32::from(state.config.dock.icon_size);
    let padding = f32::from(state.config.dock.padding);
    let pins_left =
        dock_left + 14.0 + icon_size + padding * 2.0 + f32::from(state.config.dock.spacing);
    let pins_right = dock_left + state.pill_width as f32 - 12.0;
    let pitch = icon_size + padding * 2.0 + f32::from(state.config.dock.spacing);
    pin_insertion_slot(
        x,
        pins_left,
        pins_right,
        pitch,
        state.dock_scroll_offset,
        state.config.pinned.len(),
    )
}

fn pin_insertion_slot(
    x: f32,
    left: f32,
    right: f32,
    pitch: f32,
    scroll_offset: f32,
    pin_count: usize,
) -> Option<usize> {
    if x < left || x > right || pitch <= 0.0 {
        return None;
    }
    // Boundaries sit halfway between icon centers. This lets the marker show
    // both before and after each pin instead of changing slots at its left edge.
    let index = (((x - left + scroll_offset) / pitch) + 0.5)
        .floor()
        .max(0.0) as usize;
    Some(index.min(pin_count))
}

fn dock_exclusive_zone(state: &PickerSpike) -> i32 {
    if state.auto_hide {
        -1
    } else {
        dock_height_from_config(&state.config.dock)
            .saturating_add(u32::from(state.config.dock.inset_px))
            .min(i32::MAX as u32) as i32
    }
}

fn dock_geometry_task(state: &PickerSpike, id: iced::window::Id) -> Task<Message> {
    Task::batch([
        Task::done(input_region_message(id, state, state.dock_visible)),
        Task::done(Message::ExclusiveZoneChange {
            id,
            zone_size: dock_exclusive_zone(state),
        }),
    ])
}

fn input_region_message(id: iced::window::Id, state: &PickerSpike, dock_visible: bool) -> Message {
    let fallback_width = i32::from(dock_input_width(state));
    let measured_width = if state.pill_width > 0 {
        state.pill_width.min(i32::MAX as u32) as i32
    } else {
        fallback_width
    };
    let measured_height = if state.pill_height > 0 {
        state.pill_height.min(i32::MAX as u32) as i32
    } else {
        dock_height_from_config(&state.config.dock) as i32
    };
    let configured_trigger_height = edge_trigger_height(state).min(i32::MAX as u32) as i32;
    let dock_inset = i32::from(state.config.dock.inset_px);
    let auto_hide = state.auto_hide;
    Message::SetInputRegion {
        id,
        callback: RegionActionCB::new(move |region| {
            let width = region.surface_width() as i32;
            let height = region.surface_height() as i32;
            if dock_visible {
                let region_width = width.min(measured_width);
                let region_height = height.min(measured_height);
                let x = (width - region_width) / 2;
                let y = height
                    .saturating_sub(region_height)
                    .saturating_sub(dock_inset)
                    .max(0);
                let clipped_height = region_height.min(height.saturating_sub(y));
                if clipped_height > 0 {
                    let _ = region.add(x, y, region_width, clipped_height);
                }
                if auto_hide {
                    let trigger_height = height.min(configured_trigger_height);
                    let _ = region.add(0, height - trigger_height, width, trigger_height);
                }
            } else {
                let trigger_height = height.min(configured_trigger_height);
                let _ = region.add(0, height - trigger_height, width, trigger_height);
            }
        }),
    }
}

fn popup_input_region_message(id: iced::window::Id, state: &PickerSpike) -> Message {
    let blocks_input = popup_blocks_input(state);
    let pill_width = if state.pill_width > 0 {
        state.pill_width
    } else {
        u32::from(dock_input_width(state))
    };
    let pill_height = if state.pill_height > 0 {
        state.pill_height
    } else {
        dock_height_from_config(&state.config.dock)
    };
    let dock_inset = i32::from(state.config.dock.inset_px);
    Message::SetInputRegion {
        id,
        callback: RegionActionCB::new(move |region| {
            if !blocks_input {
                return;
            }
            let width = region.surface_width() as i32;
            let height = region.surface_height() as i32;
            if width <= 0 || height <= 0 {
                return;
            }
            let _ = region.add(0, 0, width, height);
            let pill_width = pill_width.min(i32::MAX as u32) as i32;
            let pill_height = pill_height.min(i32::MAX as u32) as i32;
            if pill_width > 0 && pill_height > 0 {
                let left = (width - pill_width).max(0) / 2;
                let top = height
                    .saturating_sub(pill_height)
                    .saturating_sub(dock_inset)
                    .max(0);
                let _ = region.subtract(left, top, pill_width, pill_height);
            }
        }),
    }
}

fn config_path_display() -> &'static str {
    static CONFIG_PATH: OnceLock<String> = OnceLock::new();
    CONFIG_PATH.get_or_init(|| {
        config::config_path()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|error| format!("unavailable ({error})"))
    })
}

fn namespace() -> String {
    "niri-dock".to_owned()
}

fn style(_state: &PickerSpike, theme: &iced::Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: theme.palette().text,
    }
}

fn view(state: &PickerSpike, window: iced::window::Id) -> Element<'_, Message> {
    if state.popup_surface_id == Some(window) {
        popup_view(state)
    } else if state.surface_id == Some(window) {
        dock_view(state)
    } else {
        container(text(""))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn main() -> Result<(), iced_exwlshell::Error> {
    eprintln!("Niri Dock config: {}", config_path_display());
    let (initial_config, initial_settings_status) = match config::load_user_config() {
        Ok(config) => (config, None),
        Err(error) => (
            Config::default(),
            Some(format!(
                "Could not load config; defaults are active. Saving will back up the existing file. {error}"
            )),
        ),
    };
    let default_backends = match initial_config.behavior.renderer_backend {
        RendererBackend::Vulkan => iced_wgpu::wgpu::Backends::VULKAN,
        RendererBackend::Gl => iced_wgpu::wgpu::Backends::GL,
        RendererBackend::Auto => iced_wgpu::wgpu::Backends::VULKAN | iced_wgpu::wgpu::Backends::GL,
    };
    iced_wgpu::settings::set_default_backends(default_backends);
    let initial_dock_height = dock_height_from_config(&initial_config.dock);
    let initial_surface_height = dock_pill_height(&initial_config.dock)
        .saturating_add(u32::from(initial_config.dock.inset_px));
    let initial_exclusive_zone = if initial_config.behavior.visibility == VisibilityMode::AutoHide {
        -1
    } else {
        initial_dock_height.saturating_add(u32::from(initial_config.dock.inset_px)) as i32
    };
    let start_mode = initial_config
        .behavior
        .monitor
        .clone()
        .map(exwlshellev::StartMode::TargetScreen)
        .unwrap_or_default();
    let boot_config = initial_config;
    let boot_status = initial_settings_status;
    let shared_pointer_filter = new_pointer_filter();
    let boot_pointer_filter = std::sync::Arc::clone(&shared_pointer_filter);
    daemon(
        move || {
            (
                PickerSpike::new(
                    boot_config.clone(),
                    boot_status.clone(),
                    std::sync::Arc::clone(&boot_pointer_filter),
                ),
                discover_applications_task(),
            )
        },
        namespace,
        update,
        view,
    )
    .redraw_scope(move |message| redraw_scope(message, &shared_pointer_filter))
    .subscription(subscription)
    .style(style)
    .on_new_shell(|info| Some(Message::ShellCreated(info.window)))
    .wl_settings(ExWlSettings {
        layer_settings: LayerShellSettings {
            size: LayerSize::fill_width(initial_surface_height),
            exclusive_zone: initial_exclusive_zone,
            anchor: Anchor::Bottom,
            margin: Margin::default(),
            layer: Layer::Overlay,
            keyboard_interactivity: iced_exwlshell::reexport::KeyboardInteractivity::OnDemand,
            start_mode,
            ..Default::default()
        },
        ..Default::default()
    })
    .antialiasing(true)
    .run()
}

#[cfg(test)]
mod tests {
    use super::{effective_surface_height, pin_insertion_slot, pointer_is_in_trigger_at};

    #[test]
    fn edge_trigger_uses_the_compositor_measured_surface_height() {
        let measured_height = effective_surface_height(1_029, 1_076);

        assert_eq!(measured_height, 1_029);
        assert!(pointer_is_in_trigger_at(1_025.0, measured_height, 12));
        assert!(!pointer_is_in_trigger_at(1_025.0, 1_076, 12));
        assert_eq!(effective_surface_height(0, 1_076), 1_076);
    }

    #[test]
    fn drag_slot_uses_midpoints_scroll_and_bounds() {
        assert_eq!(
            pin_insertion_slot(100.0, 100.0, 300.0, 50.0, 0.0, 4),
            Some(0)
        );
        assert_eq!(
            pin_insertion_slot(124.0, 100.0, 300.0, 50.0, 0.0, 4),
            Some(0)
        );
        assert_eq!(
            pin_insertion_slot(126.0, 100.0, 300.0, 50.0, 0.0, 4),
            Some(1)
        );
        assert_eq!(
            pin_insertion_slot(151.0, 100.0, 300.0, 50.0, 50.0, 4),
            Some(2)
        );
        assert_eq!(pin_insertion_slot(99.0, 100.0, 300.0, 50.0, 0.0, 4), None);
        assert_eq!(pin_insertion_slot(301.0, 100.0, 300.0, 50.0, 0.0, 4), None);
        assert_eq!(pin_insertion_slot(200.0, 100.0, 300.0, 0.0, 0.0, 4), None);
    }
}
