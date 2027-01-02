use super::state::{matching_window_for_pin, rebuild_dock_derived, toggle_context_menu};
use super::visibility::schedule_hide;
use super::{ContextTarget, DragSource, LAUNCH_GUARD, Message, PickerSpike};
use crate::config::{self, PinnedApplicationConfig};
use crate::layout::{
    input_region_message, pin_drop_slot, pointer_is_in_trigger, pointer_is_over_pill,
};
use crate::niri;
use crate::ui::{persist_settings, set_hover_target};
use gio::prelude::AppInfoExt;
use iced::Task;
use iced::time::Instant;
use std::sync::OnceLock;

static DEBUG_NIRI_EVENTS: OnceLock<bool> = OnceLock::new();

pub(super) fn launch_guard_tick(state: &mut PickerSpike) {
    let now = Instant::now();
    state
        .launch_started
        .retain(|_, started| now.saturating_duration_since(*started) < LAUNCH_GUARD);
}

fn launch_desktop_app(state: &mut PickerSpike, desktop_file: &str) -> bool {
    if state.is_launching(desktop_file) {
        return false;
    }
    let Some(info) = gio::DesktopAppInfo::new(desktop_file) else {
        eprintln!("desktop entry not found: {desktop_file}");
        return false;
    };
    if let Err(error) = info.launch(&[], None::<&gio::AppLaunchContext>) {
        eprintln!("launch failed for {desktop_file}: {error}");
        return false;
    }
    state
        .launch_started
        .insert(desktop_file.to_owned(), Instant::now());
    true
}

pub(super) fn activate_dock_application(
    state: &mut PickerSpike,
    desktop_file: String,
) -> Task<Message> {
    let close_picker = state.picker_open;
    state.picker_open = false;
    state.settings_open = false;
    state.context_target = None;
    state.context_anchor = None;
    if let Some(window) = matching_window_for_pin(state, &desktop_file) {
        let focus = Task::done(Message::FocusWindow(window.id.0));
        return if close_picker {
            if let Some(id) = state.surface_id {
                Task::batch([
                    focus,
                    Task::done(input_region_message(id, state, state.dock_visible)),
                ])
            } else {
                focus
            }
        } else {
            focus
        };
    }
    if launch_desktop_app(state, &desktop_file) {
        eprintln!("launched {desktop_file}");
    }
    if close_picker {
        return state.surface_id.map_or_else(Task::none, |id| {
            Task::done(input_region_message(id, state, state.dock_visible))
        });
    }
    Task::none()
}

pub(super) fn launch_and_close(state: &mut PickerSpike, desktop_file: String) -> Task<Message> {
    let close_picker = state.picker_open;
    let _ = launch_desktop_app(state, &desktop_file);
    state.context_target = None;
    state.context_anchor = None;
    state.picker_open = false;
    state.settings_open = false;
    if close_picker && let Some(id) = state.surface_id {
        return Task::done(input_region_message(id, state, state.dock_visible));
    }
    Task::none()
}

pub(super) fn show_context_menu(state: &mut PickerSpike, target: ContextTarget) -> Task<Message> {
    toggle_context_menu(state, target)
}

pub(super) fn begin_drag(state: &mut PickerSpike, source: DragSource) {
    state.drag_source = Some(source);
    state.drag_start = state.pointer_position;
    state.drag_target = None;
    state.hide_generation = state.hide_generation.wrapping_add(1);
}

pub(super) fn end_drag(
    state: &mut PickerSpike,
    id: iced::window::Id,
    position: Option<(f32, f32)>,
) -> Task<Message> {
    if state.surface_id == Some(id)
        && let Some(pos) = position
    {
        state.pointer_position = Some(pos);
    }
    let Some(source) = state.drag_source.take() else {
        return Task::none();
    };
    let target = state
        .pointer_position
        .and_then(|(x, y)| pin_drop_slot(state, x, y));
    state.drag_target = None;
    let moved = state
        .pointer_position
        .zip(state.drag_start)
        .is_some_and(|((x, y), (sx, sy))| (x - sx).hypot(y - sy) >= 8.0);
    state.drag_start = None;
    if !moved {
        return match source {
            DragSource::Pin(desktop_file) => {
                Task::done(Message::ActivateDockApplication(desktop_file))
            }
            DragSource::Running { window_id, .. } => Task::done(Message::FocusWindow(window_id)),
        };
    }
    if let Some((x, y)) = state.pointer_position {
        state.pointer_inside_dock = pointer_is_over_pill(state, x, y);
        state.pointer_inside_trigger = pointer_is_in_trigger(state, x, y);
    }
    if let Some(slot) = target {
        match source {
            DragSource::Pin(desktop_file) => {
                if let Some(from) = state
                    .config
                    .pinned
                    .iter()
                    .position(|pin| pin.desktop_file == desktop_file)
                {
                    let pin = state.config.pinned.remove(from);
                    // `slot` is a boundary in the row before the source is
                    // removed. Removing an earlier item shifts that boundary
                    // one place to the left.
                    let to = slot
                        .saturating_sub(usize::from(from < slot))
                        .min(state.config.pinned.len());
                    state.config.pinned.insert(to, pin);
                    persist_settings(state);
                }
            }
            DragSource::Running {
                desktop_file: Some(desktop_file),
                ..
            } if !desktop_file.is_empty() => {
                if !state
                    .config
                    .pinned
                    .iter()
                    .any(|pin| pin.desktop_file == desktop_file)
                {
                    let to = slot.min(state.config.pinned.len());
                    state.config.pinned.insert(
                        to,
                        PinnedApplicationConfig {
                            desktop_file,
                            match_app_ids: Vec::new(),
                        },
                    );
                    persist_settings(state);
                }
            }
            DragSource::Running { .. } => {}
        }
        rebuild_dock_derived(state);
        state.hovered_item = None;
        state.hover_animations.clear();
    }
    if state.auto_hide
        && !state.forced_visible
        && !state.pointer_inside_dock
        && !state.pointer_inside_trigger
        && !state.picker_open
        && !state.settings_open
        && let Some(id) = state.surface_id
    {
        return schedule_hide(state, id);
    }
    Task::none()
}

pub(super) fn toggle_pin(state: &mut PickerSpike, desktop_file: String) -> Task<Message> {
    let close_context_menu = state.context_target.is_some();
    if state
        .config
        .pinned
        .iter()
        .any(|pin| pin.desktop_file == desktop_file)
    {
        state
            .config
            .pinned
            .retain(|pin| pin.desktop_file != desktop_file);
    } else {
        state.config.pinned.push(PinnedApplicationConfig {
            desktop_file,
            match_app_ids: Vec::new(),
        });
    }
    if let Err(error) = config::save_user_config(&state.config) {
        eprintln!("could not save config: {error}");
    }
    rebuild_dock_derived(state);
    state.hovered_item = None;
    state.hover_animations.clear();
    state.context_target = None;
    state.context_anchor = None;
    if close_context_menu {
        state.picker_open = false;
        state.settings_open = false;
        if let Some(id) = state.surface_id {
            let region = Task::done(input_region_message(id, state, state.dock_visible));
            return if state.auto_hide
                && !state.forced_visible
                && !state.pointer_inside_dock
                && !state.pointer_inside_trigger
            {
                Task::batch([region, schedule_hide(state, id)])
            } else {
                region
            };
        }
    }
    Task::none()
}

pub(super) fn hover_dock_item(state: &mut PickerSpike, item: Option<super::DockHoverItem>) {
    let now = Instant::now();
    if !state.visibility_animation.is_animating(now) {
        set_hover_target(state, item, now);
    }
}

pub(super) fn focus_window(id: u64) -> Task<Message> {
    Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                niri::IpcClient::from_environment().focus_window(id)
            })
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result)
        },
        Message::IpcActionFinished,
    )
}

pub(super) fn close_window(state: &mut PickerSpike, id: u64) -> Task<Message> {
    let close_picker = state.context_target.is_some();
    state.context_target = None;
    let action = Task::perform(
        async move {
            tokio::task::spawn_blocking(move || {
                niri::IpcClient::from_environment().close_window(id)
            })
            .await
            .map_err(|error| error.to_string())
            .and_then(|result| result)
        },
        Message::IpcActionFinished,
    );
    if close_picker {
        state.picker_open = false;
        state.settings_open = false;
        if let Some(surface_id) = state.surface_id {
            return Task::batch([
                action,
                Task::done(input_region_message(surface_id, state, state.dock_visible)),
            ]);
        }
    }
    action
}

pub(super) fn handle_niri_update(
    state: &mut PickerSpike,
    update: niri::IpcUpdate,
) -> Task<Message> {
    match &update.kind {
        niri::IpcUpdateKind::Connected => eprintln!("Niri IPC connected"),
        niri::IpcUpdateKind::Event(kind)
            if *DEBUG_NIRI_EVENTS
                .get_or_init(|| std::env::var_os("NIRI_DOCK_DEBUG_IPC").is_some()) =>
        {
            eprintln!(
                "Niri IPC event {kind} received in {:?}",
                update.received_at.elapsed()
            );
        }
        niri::IpcUpdateKind::Event(_) => {}
        niri::IpcUpdateKind::Malformed(error) => {
            eprintln!("Niri IPC malformed event: {error}")
        }
        niri::IpcUpdateKind::Disconnected(error) => {
            eprintln!("Niri IPC disconnected: {error}")
        }
    }
    if let Some(next_state) = update.state {
        let overview_changed = state.niri_state.overview_open != next_state.overview_open;
        state.niri_state = next_state;
        rebuild_dock_derived(state);
        if overview_changed && let Some(id) = state.surface_id {
            return Task::done(input_region_message(
                id,
                state,
                state.dock_visible || state.niri_state.overview_open,
            ));
        }
    }
    Task::none()
}

pub(super) fn dock_wheel(state: &PickerSpike, id: iced::window::Id, delta: f32) -> Task<Message> {
    if state.surface_id == Some(id) && delta.abs() > f32::EPSILON {
        return Task::done(Message::DockScrollTo(
            (state.dock_scroll_offset - delta).max(0.0),
        ));
    }
    Task::none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::new_pointer_filter;
    use crate::config::Config;
    use std::time::Duration;

    #[test]
    fn launch_guard_blocks_and_expires_after_six_seconds() {
        let mut state = PickerSpike::new(Config::default(), None, new_pointer_filter());
        state
            .launch_started
            .insert("firefox.desktop".to_owned(), Instant::now());
        assert!(state.is_launching("firefox.desktop"));
        assert!(state.has_active_launch(Instant::now()));

        state.launch_started.insert(
            "firefox.desktop".to_owned(),
            Instant::now() - LAUNCH_GUARD - Duration::from_millis(1),
        );
        assert!(!state.is_launching("firefox.desktop"));
        launch_guard_tick(&mut state);
        assert!(state.launch_started.is_empty());
    }
}
