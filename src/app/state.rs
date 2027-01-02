use super::visibility::schedule_hide;
use super::{
    ColorTarget, ContextTarget, DesktopApp, Message, PickerSpike, SettingsChange, normalize_app_id,
};
use crate::config::{self, Config, PinnedApplicationConfig, VisibilityMode, WorkspaceMode};
use crate::domain;
use crate::layout::{dock_geometry_task, input_region_message, pointer_over_dock_area};
use crate::ui::{config_color, context_item_anchor, hex_to_hsva, hsva_to_hex, pin_matches_app_id};
use iced::Task;
use iced::time::Instant;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

pub(super) fn toggle_context_menu(state: &mut PickerSpike, target: ContextTarget) -> Task<Message> {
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
            && !state.forced_visible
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

pub(super) fn rebuild_app_indices(state: &mut PickerSpike) {
    let mut apps_by_desktop_file = HashMap::with_capacity(state.applications.len());
    let mut apps_by_id = HashMap::with_capacity(state.applications.len());
    for (index, app) in state.applications.iter().enumerate() {
        apps_by_desktop_file
            .entry(app.desktop_file.clone())
            .or_insert(index);
        for app_id in &app.matching_app_ids {
            apps_by_id.entry(app_id.to_lowercase()).or_insert(index);
            apps_by_id.entry(normalize_app_id(app_id)).or_insert(index);
        }
    }
    state.dock_derived.apps_by_desktop_file = apps_by_desktop_file;
    state.dock_derived.apps_by_id = apps_by_id;
}

pub(super) fn rebuild_dock_derived(state: &mut PickerSpike) {
    let windows = &state.niri_state.windows;
    let apps_by_desktop_file = &state.dock_derived.apps_by_desktop_file;
    let apps_by_id = &state.dock_derived.apps_by_id;

    let mut window_indices_by_id = HashMap::with_capacity(windows.len());
    let mut window_app_indices = Vec::with_capacity(windows.len());
    for (index, window) in windows.iter().enumerate() {
        window_indices_by_id.insert(window.id.0, index);
        let app_index = window.app_id.as_deref().and_then(|app_id| {
            apps_by_id
                .get(&app_id.to_lowercase())
                .or_else(|| apps_by_id.get(&normalize_app_id(app_id)))
                .copied()
        });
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

pub(super) fn edit_settings_draft(state: &mut PickerSpike, change: SettingsChange) {
    let changed_color = match &change {
        SettingsChange::BackgroundColor(_) => Some(ColorTarget::Background),
        SettingsChange::GradientEndColor(_) => Some(ColorTarget::GradientEnd),
        SettingsChange::BorderColor(_) => Some(ColorTarget::Border),
        _ => None,
    };
    let draft = &mut state.settings_draft;
    match change {
        SettingsChange::Position(value) => draft.dock.position = value,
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

fn apply_runtime_config(
    state: &mut PickerSpike,
    candidate: Config,
    sync_draft: bool,
) -> (bool, bool) {
    let monitor_changed = state.config.behavior.monitor != candidate.behavior.monitor;
    let backend_changed =
        state.config.behavior.renderer_backend != candidate.behavior.renderer_backend;
    state.config = candidate.clone();
    if sync_draft {
        state.settings_draft = candidate;
    }
    state.opacity = f32::from(state.config.dock.opacity_percent);
    state.icon_size = f32::from(state.config.dock.icon_size);
    state.dock_background_color = config_color(&state.config.dock.background_color);
    state.dock_background_end_color = config_color(&state.config.dock.background_end_color);
    state.dock_border_color = config_color(&state.config.dock.border_color);
    state.auto_hide = state.config.behavior.visibility == VisibilityMode::AutoHide;
    if state.auto_hide {
        state.forced_hidden = false;
    }
    rebuild_dock_derived(state);
    state.show_generation = state.show_generation.wrapping_add(1);
    state.hide_generation = state.hide_generation.wrapping_add(1);
    let (inside_dock, inside_trigger) = pointer_over_dock_area(state);
    state.pointer_inside_dock = inside_dock;
    state.pointer_inside_trigger = inside_trigger;
    state.dock_visible = state.forced_visible
        || (!state.auto_hide && !state.forced_hidden)
        || state.settings_open
        || state.picker_open;
    state.visibility_progress = if state.dock_visible { 1.0 } else { 0.0 };
    state.visibility_animation = visibility_animation(
        state.dock_visible,
        state.config.behavior.animation_duration_ms,
    );
    (monitor_changed, backend_changed)
}

fn apply_config_status(monitor_changed: bool, backend_changed: bool, prefix: &str) -> String {
    match (monitor_changed, backend_changed) {
        (true, true) => {
            format!("{prefix} Monitor and renderer backend take effect after restarting the dock.")
        }
        (true, false) => {
            format!("{prefix} The selected monitor takes effect after restarting the dock.")
        }
        (false, true) => {
            format!("{prefix} The renderer backend takes effect after restarting the dock.")
        }
        (false, false) => format!("{prefix} Applied."),
    }
}

pub(super) fn apply_settings_draft(state: &mut PickerSpike) -> Task<Message> {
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

    let (monitor_changed, backend_changed) = apply_runtime_config(state, candidate, true);
    state.pending_config_reload = None;
    state.settings_status = Some(apply_config_status(
        monitor_changed,
        backend_changed,
        "Settings saved.",
    ));

    state
        .surface_id
        .map_or_else(Task::none, |id| dock_geometry_task(state, id))
}

pub(super) fn config_file_changed(
    state: &mut PickerSpike,
    result: Result<Config, String>,
) -> Task<Message> {
    match result {
        Err(error) => {
            let message =
                format!("Config file could not be reloaded; keeping current settings. {error}");
            eprintln!("{message}");
            state.pending_config_reload = None;
            state.settings_status = Some(message);
            Task::none()
        }
        Ok(candidate) => {
            if candidate == state.config {
                state.pending_config_reload = None;
                state.settings_status =
                    Some("Config file matches the current settings.".to_owned());
                return Task::none();
            }
            if state.settings_open {
                state.pending_config_reload = Some(candidate);
                state.settings_status = Some(
                    "Config file changed on disk. Close Settings to apply the new configuration."
                        .to_owned(),
                );
                return Task::none();
            }
            state.pending_config_reload = None;
            apply_external_config(state, candidate)
        }
    }
}

pub(super) fn apply_pending_config_reload(state: &mut PickerSpike) -> Task<Message> {
    if state.settings_open {
        return Task::none();
    }
    let Some(candidate) = state.pending_config_reload.take() else {
        return Task::none();
    };
    if candidate == state.config {
        return Task::none();
    }
    apply_external_config(state, candidate)
}

fn apply_external_config(state: &mut PickerSpike, candidate: Config) -> Task<Message> {
    let (monitor_changed, backend_changed) = apply_runtime_config(state, candidate, true);
    state.settings_status = Some(apply_config_status(
        monitor_changed,
        backend_changed,
        "Config reloaded.",
    ));
    state
        .surface_id
        .map_or_else(Task::none, |id| dock_geometry_task(state, id))
}

pub(super) fn settings_color(config: &Config, target: ColorTarget) -> &str {
    match target {
        ColorTarget::Background => &config.dock.background_color,
        ColorTarget::GradientEnd => &config.dock.background_end_color,
        ColorTarget::Border => &config.dock.border_color,
    }
}

pub(super) fn set_settings_color(config: &mut Config, target: ColorTarget, value: String) {
    match target {
        ColorTarget::Background => config.dock.background_color = value,
        ColorTarget::GradientEnd => config.dock.background_end_color = value,
        ColorTarget::Border => config.dock.border_color = value,
    }
}

pub(super) fn sync_color_picker(state: &mut PickerSpike) {
    let Some(picker) = state.color_picker.as_mut() else {
        return;
    };
    let target = picker.target;
    let hex = hsva_to_hex(picker.hue, picker.saturation, picker.value, picker.alpha);
    picker.hex_input = hex.clone();
    set_settings_color(&mut state.settings_draft, target, hex);
    state.settings_status = None;
}

pub(super) fn visibility_animation(
    visible: bool,
    duration_ms: u16,
) -> iced::animation::Animation<bool> {
    iced::animation::Animation::new(visible)
        .duration(Duration::from_millis(u64::from(duration_ms)))
        .easing(iced::animation::Easing::Custom(smoothstep_easing))
}

fn smoothstep_easing(progress: f32) -> f32 {
    progress * progress * (3.0 - 2.0 * progress)
}

pub(super) fn start_visibility_transition(state: &mut PickerSpike, target: f32) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::new_pointer_filter;

    fn test_state() -> PickerSpike {
        PickerSpike::new(Config::default(), None, new_pointer_filter())
    }

    #[test]
    fn config_reload_waits_while_settings_is_open() {
        let mut state = test_state();
        state.settings_open = true;
        let mut next = state.config.clone();
        next.dock.icon_size = 48;

        let _ = config_file_changed(&mut state, Ok(next.clone()));

        assert_eq!(state.config, Config::default());
        assert_eq!(state.settings_draft, Config::default());
        assert_eq!(state.pending_config_reload, Some(next));
        assert!(
            state
                .settings_status
                .as_deref()
                .is_some_and(|status| status.contains("Close Settings"))
        );

        state.settings_open = false;
        let _ = apply_pending_config_reload(&mut state);

        assert_eq!(state.config.dock.icon_size, 48);
        assert_eq!(state.settings_draft.dock.icon_size, 48);
        assert!(state.pending_config_reload.is_none());
    }

    #[test]
    fn config_reload_applies_valid_file_when_closed() {
        let mut state = test_state();
        let mut next = state.config.clone();
        next.dock.icon_size = 52;

        let _ = config_file_changed(&mut state, Ok(next));

        assert_eq!(state.config.dock.icon_size, 52);
        assert_eq!(state.settings_draft.dock.icon_size, 52);
    }

    #[test]
    fn invalid_config_reload_keeps_current_settings() {
        let mut state = test_state();
        state.settings_open = true;
        let mut pending = state.config.clone();
        pending.dock.icon_size = 48;
        state.pending_config_reload = Some(pending);

        let _ = config_file_changed(&mut state, Err("bad toml".to_owned()));

        assert_eq!(state.config, Config::default());
        assert!(state.pending_config_reload.is_none());
        assert!(
            state
                .settings_status
                .as_deref()
                .is_some_and(|status| status.contains("keeping current settings"))
        );
    }
}
