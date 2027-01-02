use super::state::start_visibility_transition;
use super::{Message, PickerSpike};
use crate::ipc::DockCommand;
use crate::layout::{
    dock_geometry_task, input_region_message, pin_drop_slot, pointer_is_in_trigger,
    pointer_is_over_pill, popup_input_region_message, popup_point_to_dock, popup_x_shift,
    popup_y_shift,
};
use crate::ui::{color_picker_rect, context_popup_rect, picker_popup_rect};
use crate::{COLOR_PICKER_HEIGHT, COLOR_PICKER_WIDTH};
use iced::Task;
use iced::time::Instant;
use iced::widget::operation;
use std::time::Duration;

pub(super) fn shell_created(state: &mut PickerSpike, id: iced::window::Id) -> Task<Message> {
    if state.popup_surface_id == Some(id) {
        state.popup_surface_ready = true;
        let region = Task::done(popup_input_region_message(id, state));
        if let Some(focus) = state.pending_popup_focus.take() {
            return Task::batch([region, operation::focus(focus)]);
        }
        return region;
    }
    if state.surface_id.is_none() {
        state.surface_id = Some(id);
        return Task::done(input_region_message(id, state, state.dock_visible));
    }
    if state.surface_id != Some(id) {
        return Task::done(Message::RemoveWindow(id));
    }
    Task::none()
}

pub(super) fn window_closed(state: &mut PickerSpike, id: iced::window::Id) {
    if state.popup_surface_id == Some(id) {
        state.popup_surface_id = None;
        state.popup_surface_ready = false;
        state.pending_popup_focus = None;
        state.popup_pointer_position = None;
        if state.pointer_surface == Some(id) {
            state.pointer_surface = None;
        }
    }
    if state.surface_id == Some(id) {
        state.surface_id = None;
    }
}

pub(super) fn pointer_entered(state: &mut PickerSpike, id: iced::window::Id) -> Task<Message> {
    state.pointer_surface = Some(id);
    if state.popup_surface_id == Some(id) {
        return Task::none();
    }
    if state.surface_id.is_none() {
        state.surface_id = Some(id);
    }
    if state.surface_id != Some(id) {
        return Task::none();
    }
    if state.niri_state.overview_open {
        state.pointer_inside_dock = true;
        return Task::done(input_region_message(id, state, true));
    }
    if !state.dock_visible && !state.auto_hide {
        return Task::none();
    }
    if !state.auto_hide || state.forced_visible {
        state.pointer_inside_dock = true;
        return Task::done(input_region_message(id, state, true));
    }
    if state.dock_visible {
        state.pointer_inside_dock = true;
        state.hide_generation = state.hide_generation.wrapping_add(1);
        if state.auto_hide && !state.visibility_animation.value() {
            start_visibility_transition(state, 1.0);
        }
        return Task::none();
    }
    // While hidden, the input region only contains the bottom trigger.
    // Treat the enter itself as trigger contact so a stationary pointer
    // shows the dock without waiting for a separate motion event.
    state.pointer_inside_trigger = true;
    state.show_generation = state.show_generation.wrapping_add(1);
    let generation = state.show_generation;
    let delay = u64::from(state.config.behavior.show_delay_ms);
    Task::batch([
        Task::done(input_region_message(id, state, false)),
        Task::perform(
            async move {
                tokio::time::sleep(Duration::from_millis(delay)).await;
                (generation, id)
            },
            |(generation, id)| Message::ShowAfterDelay { generation, id },
        ),
    ])
}

pub(super) fn pointer_left(state: &mut PickerSpike, id: iced::window::Id) -> Task<Message> {
    if state.pointer_surface == Some(id) {
        state.pointer_surface = None;
    }
    if state.popup_surface_id == Some(id) || state.surface_id != Some(id) {
        return Task::none();
    }
    if !state.auto_hide || state.forced_visible || state.niri_state.overview_open {
        return Task::none();
    }
    if !state.dock_visible {
        state.pointer_inside_trigger = false;
        state.show_generation = state.show_generation.wrapping_add(1);
        return Task::none();
    }
    state.pointer_inside_dock = false;
    state.pointer_inside_trigger = false;
    if state.picker_open || state.settings_open || state.drag_source.is_some() {
        return Task::none();
    }
    schedule_hide(state, id)
}

pub(super) fn pointer_moved(
    state: &mut PickerSpike,
    id: iced::window::Id,
    x: f32,
    y: f32,
) -> Task<Message> {
    state.pointer_surface = Some(id);
    if state.popup_surface_id == Some(id) {
        state.popup_pointer_position = Some((x, y));
        return Task::none();
    }
    if state.surface_id.is_some() && state.surface_id != Some(id) {
        return Task::none();
    }
    if state.surface_id.is_none() {
        state.surface_id = Some(id);
    }
    state.pointer_position = Some((x, y));
    if state.drag_source.is_some() {
        state.drag_target = pin_drop_slot(state, x, y);
    }
    if state.forced_visible {
        return Task::none();
    }
    if state.auto_hide && !state.dock_visible && !state.niri_state.overview_open {
        let in_trigger = pointer_is_in_trigger(state, x, y);
        if in_trigger && !state.pointer_inside_trigger {
            state.pointer_inside_trigger = true;
            state.show_generation = state.show_generation.wrapping_add(1);
            let generation = state.show_generation;
            let delay = u64::from(state.config.behavior.show_delay_ms);
            return Task::perform(
                async move {
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    (generation, id)
                },
                |(generation, id)| Message::ShowAfterDelay { generation, id },
            );
        } else if !in_trigger && state.pointer_inside_trigger {
            state.pointer_inside_trigger = false;
            state.show_generation = state.show_generation.wrapping_add(1);
        }
    } else if state.auto_hide && (state.dock_visible || state.niri_state.overview_open) {
        let in_pill = pointer_is_over_pill(state, x, y);
        let in_trigger = pointer_is_in_trigger(state, x, y);
        if in_pill || in_trigger {
            state.pointer_inside_dock = true;
            state.pointer_inside_trigger = in_trigger;
            state.hide_generation = state.hide_generation.wrapping_add(1);
            if !state.visibility_animation.value() {
                start_visibility_transition(state, 1.0);
            }
        } else if state.pointer_inside_dock || state.pointer_inside_trigger {
            state.pointer_inside_dock = false;
            state.pointer_inside_trigger = false;
            if !state.picker_open && !state.settings_open && state.drag_source.is_none() {
                return schedule_hide(state, id);
            }
        }
    }
    Task::none()
}

pub(super) fn show_after_delay(
    state: &mut PickerSpike,
    generation: u64,
    id: iced::window::Id,
) -> Task<Message> {
    if state.auto_hide
        && !state.dock_visible
        && state.pointer_inside_trigger
        && state.show_generation == generation
        && state.surface_id == Some(id)
        && !state.niri_state.overview_open
    {
        state.dock_visible = true;
        state.pointer_inside_dock = state
            .pointer_position
            .is_some_and(|(x, y)| pointer_is_over_pill(state, x, y));
        start_visibility_transition(state, 1.0);
        state.hide_generation = state.hide_generation.wrapping_add(1);
        let mut tasks = vec![Task::done(input_region_message(id, state, true))];
        if !state.pointer_inside_dock && !state.pointer_inside_trigger {
            let hide_generation = state.hide_generation;
            let hide_delay = u64::from(state.config.behavior.hide_delay_ms);
            tasks.push(Task::perform(
                async move {
                    tokio::time::sleep(Duration::from_millis(hide_delay)).await;
                    (hide_generation, id)
                },
                |(generation, id)| Message::HideAfterDelay { generation, id },
            ));
        }
        return Task::batch(tasks);
    }
    Task::none()
}

pub(super) fn hide_after_delay(
    state: &mut PickerSpike,
    generation: u64,
    id: iced::window::Id,
) -> Task<Message> {
    if state.auto_hide
        && !state.forced_visible
        && !state.picker_open
        && !state.settings_open
        && !state.pointer_inside_dock
        && !state.pointer_inside_trigger
        && state.drag_source.is_none()
        && state.hide_generation == generation
        && state.surface_id == Some(id)
        && !state.niri_state.overview_open
    {
        start_visibility_transition(state, 0.0);
        if !state.visibility_animation.is_animating(Instant::now()) {
            state.dock_visible = false;
            state.pointer_inside_dock = false;
            state.pointer_inside_trigger = false;
            return Task::done(input_region_message(id, state, false));
        }
    }
    Task::none()
}

pub(super) fn animation_tick(state: &mut PickerSpike, now: Instant) -> Task<Message> {
    use crate::layout::dock_geometry_task;

    let mut task = Task::none();
    let old_progress = state.visibility_progress;
    state.visibility_progress = state.visibility_animation.interpolate(0.0, 1.0, now);
    if state.visibility_progress != old_progress
        && state.auto_hide
        && let Some(id) = state.surface_id
    {
        task = dock_geometry_task(state, id);
    }
    if !state.visibility_animation.is_animating(now)
        && !state.visibility_animation.value()
        && state.dock_visible
        && !state.forced_visible
        && !state.niri_state.overview_open
    {
        state.dock_visible = false;
        state.pointer_inside_dock = false;
        state.pointer_inside_trigger = false;
        if let Some(id) = state.surface_id {
            task = Task::done(input_region_message(id, state, false));
        }
    }
    state
        .hover_animations
        .retain(|_, animation| animation.is_animating(now));
    task
}

pub(super) fn outside_click(
    state: &mut PickerSpike,
    id: iced::window::Id,
    status: iced::event::Status,
    position: Option<(f32, f32)>,
) -> Task<Message> {
    let popup_click = state.popup_surface_id == Some(id);
    if let Some(pos) = position {
        if popup_click {
            state.popup_pointer_position = Some(pos);
        } else if state.surface_id == Some(id) {
            state.pointer_position = Some(pos);
            if state.drag_source.is_some() {
                state.drag_start = Some(pos);
            }
        }
    }
    let pointer_position = position.or(if popup_click {
        state.popup_pointer_position
    } else {
        state.pointer_position
    });
    if state.picker_open || state.settings_open {
        if popup_click {
            if state.color_picker.is_some() && status == iced::event::Status::Captured {
                return Task::none();
            }
            if let Some((x, y)) = pointer_position {
                let (dock_x, dock_y) =
                    popup_point_to_dock(x, y, popup_x_shift(state), popup_y_shift(state));
                let inside_dock = pointer_is_over_pill(state, dock_x, dock_y);
                let (popup_left, popup_top, popup_width, popup_height) =
                    if state.context_target.is_some() {
                        context_popup_rect(state)
                    } else {
                        picker_popup_rect(state)
                    };
                let inside_popup = x >= popup_left
                    && x <= popup_left + popup_width
                    && y >= popup_top
                    && y <= popup_top + popup_height;
                if state.color_picker.is_some() {
                    let (picker_left, picker_top) = color_picker_rect(state);
                    let inside_color_picker = x >= picker_left
                        && x <= picker_left + COLOR_PICKER_WIDTH
                        && y >= picker_top
                        && y <= picker_top + COLOR_PICKER_HEIGHT + 10.0;
                    if !inside_color_picker {
                        state.color_picker = None;
                        if !inside_dock && !inside_popup {
                            return Task::done(Message::ClosePicker);
                        }
                    }
                }
                if !inside_dock && !inside_popup {
                    return Task::done(Message::ClosePicker);
                }
            }
        } else if state.surface_id == Some(id)
            && let Some((x, y)) = pointer_position
            && !pointer_is_over_pill(state, x, y)
        {
            if state.color_picker.is_some() {
                state.color_picker = None;
            }
            return Task::done(Message::ClosePicker);
        }
    }
    Task::none()
}

pub(super) fn pill_measured(state: &mut PickerSpike, width: u32, height: u32) -> Task<Message> {
    if state.applications_loaded {
        state.warmup_ready = true;
    }
    if state.pill_width != width || state.pill_height != height {
        state.pill_width = width;
        state.pill_height = height;
        let mut tasks = Vec::new();
        if let Some(id) = state.surface_id {
            tasks.push(Task::done(input_region_message(
                id,
                state,
                state.dock_visible,
            )));
        }
        if let Some(id) = state.popup_surface_id
            && state.popup_surface_ready
        {
            tasks.push(Task::done(popup_input_region_message(id, state)));
        }
        if !tasks.is_empty() {
            return Task::batch(tasks);
        }
    }
    Task::none()
}

pub(super) fn surface_measured(state: &mut PickerSpike, width: u32, height: u32) -> Task<Message> {
    let changed = state.surface_width != width || state.surface_height != height;
    state.surface_width = width;
    state.surface_height = height;
    if changed {
        let mut tasks = Vec::new();
        if let Some(id) = state.surface_id {
            tasks.push(Task::done(input_region_message(
                id,
                state,
                state.dock_visible,
            )));
        }
        if let Some(id) = state.popup_surface_id
            && state.popup_surface_ready
        {
            tasks.push(Task::done(popup_input_region_message(id, state)));
        }
        if !tasks.is_empty() {
            return Task::batch(tasks);
        }
    }
    Task::none()
}

pub(super) fn schedule_hide(state: &mut PickerSpike, id: iced::window::Id) -> Task<Message> {
    if state.forced_visible {
        return Task::none();
    }
    state.hide_generation = state.hide_generation.wrapping_add(1);
    let generation = state.hide_generation;
    let delay = u64::from(state.config.behavior.hide_delay_ms);
    Task::perform(
        async move {
            tokio::time::sleep(Duration::from_millis(delay)).await;
            (generation, id)
        },
        |(generation, id)| Message::HideAfterDelay { generation, id },
    )
}

pub(super) fn dock_command(state: &mut PickerSpike, command: DockCommand) -> Task<Message> {
    match command {
        DockCommand::Show => set_forced_visibility(state, true),
        DockCommand::Hide => set_forced_visibility(state, false),
        DockCommand::Toggle => set_forced_visibility(state, !state.dock_visible),
    }
}

fn set_forced_visibility(state: &mut PickerSpike, visible: bool) -> Task<Message> {
    if visible {
        state.forced_visible = true;
        state.forced_hidden = false;
        state.dock_visible = true;
        state.hide_generation = state.hide_generation.wrapping_add(1);
        start_visibility_transition(state, 1.0);
        return state
            .surface_id
            .map_or_else(Task::none, |id| dock_geometry_task(state, id));
    }

    state.forced_visible = false;
    state.picker_open = false;
    state.settings_open = false;
    state.context_target = None;
    state.context_anchor = None;
    state.color_picker = None;
    state.pointer_inside_dock = false;
    state.pointer_inside_trigger = false;
    state.hide_generation = state.hide_generation.wrapping_add(1);
    state.show_generation = state.show_generation.wrapping_add(1);
    if state.auto_hide {
        start_visibility_transition(state, 0.0);
        if !state.visibility_animation.is_animating(Instant::now()) {
            state.dock_visible = false;
        }
    } else {
        state.forced_hidden = true;
        state.dock_visible = false;
    }
    state
        .surface_id
        .map_or_else(Task::none, |id| dock_geometry_task(state, id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::new_pointer_filter;
    use crate::config::{Config, Position, VisibilityMode};

    fn state_at(
        position: Position,
        surface_w: u32,
        surface_h: u32,
        pill_w: u32,
        pill_h: u32,
    ) -> (PickerSpike, iced::window::Id) {
        let mut config = Config::default();
        config.dock.position = position;
        config.behavior.visibility = VisibilityMode::AutoHide;
        let mut state = PickerSpike::new(config, None, new_pointer_filter());
        let id = iced::window::Id::unique();
        state.surface_id = Some(id);
        state.auto_hide = true;
        state.dock_visible = false;
        state.surface_width = surface_w;
        state.surface_height = surface_h;
        state.pill_width = pill_w;
        state.pill_height = pill_h;
        (state, id)
    }

    #[test]
    fn trigger_shows_dock_for_all_positions() {
        let cases = [
            (Position::Bottom, 1646, 82, 453, 74, 800.0, 77.0),
            (Position::Top, 1646, 82, 453, 74, 800.0, 5.0),
            (Position::Left, 82, 1029, 75, 453, 5.0, 500.0),
            (Position::Right, 82, 1029, 75, 453, 77.0, 500.0),
        ];
        for (position, sw, sh, pw, ph, x, y) in cases {
            let (mut state, id) = state_at(position, sw, sh, pw, ph);
            assert!(pointer_is_in_trigger(&state, x, y), "{position:?} trigger");
            let _ = pointer_entered(&mut state, id);
            assert!(state.pointer_inside_trigger, "{position:?} inside trigger");
            let generation = state.show_generation;
            let _ = pointer_moved(&mut state, id, x, y);
            assert_eq!(
                state.show_generation, generation,
                "{position:?} generation kept"
            );
            let _ = show_after_delay(&mut state, generation, id);
            assert!(state.dock_visible, "{position:?} dock visible after show");
        }
    }

    #[test]
    fn show_command_forces_visible_until_hide_command() {
        let mut state = PickerSpike::new(Config::default(), None, new_pointer_filter());
        state.auto_hide = true;
        state.dock_visible = false;
        state.config.behavior.animation_duration_ms = 0;

        let _ = dock_command(&mut state, DockCommand::Show);
        assert!(state.forced_visible);
        assert!(state.dock_visible);

        let _ = dock_command(&mut state, DockCommand::Hide);
        assert!(!state.forced_visible);
        assert!(!state.dock_visible);
    }

    #[test]
    fn hide_command_hides_always_visible_dock_until_show() {
        let mut state = PickerSpike::new(Config::default(), None, new_pointer_filter());
        state.auto_hide = false;
        state.dock_visible = true;

        let _ = dock_command(&mut state, DockCommand::Hide);
        assert!(state.forced_hidden);
        assert!(!state.dock_visible);

        let _ = dock_command(&mut state, DockCommand::Show);
        assert!(!state.forced_hidden);
        assert!(state.forced_visible);
        assert!(state.dock_visible);
    }

    #[test]
    fn hide_command_closes_open_popups() {
        let mut state = PickerSpike::new(Config::default(), None, new_pointer_filter());
        state.picker_open = true;
        state.settings_open = true;
        state.context_target = Some(crate::app::ContextTarget::Pin("firefox.desktop".to_owned()));
        state.config.behavior.animation_duration_ms = 0;

        let _ = dock_command(&mut state, DockCommand::Hide);

        assert!(!state.picker_open);
        assert!(!state.settings_open);
        assert!(state.context_target.is_none());
    }
}
