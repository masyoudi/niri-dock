use super::state::{
    rebuild_app_indices, rebuild_dock_derived, set_settings_color, settings_color,
    start_visibility_transition, sync_color_picker,
};
use super::visibility::schedule_hide;
use super::{
    ColorPickerState, ColorTarget, DesktopApp, Message, PickerSpike, SettingsChange,
    SettingsChoiceTarget, SettingsFocusTarget, SettingsInputTarget, SettingsSliderTarget,
};
use crate::APP_LIST_ID;
use crate::config::Config;
use crate::layout::{focus_popup_widget, input_region_message, pointer_over_dock_area};
use crate::ui::{
    PICKER_ROW_PITCH, adjust_settings_slider, hex_to_hsva, selected_settings_choice,
    settings_choice_options, settings_focus_order, settings_input_id,
};
use iced::Task;
use iced::widget::{operation, scrollable};

pub(super) fn applications_loaded(state: &mut PickerSpike, applications: Vec<DesktopApp>) {
    if state.applications_loaded && state.applications == applications {
        return;
    }
    let selected_desktop_file = state
        .filtered_application_indices
        .get(state.selected)
        .and_then(|&index| state.applications.get(index))
        .map(|app| app.desktop_file.clone());
    state.applications = applications;
    state.applications_loaded = true;
    if state.query.is_empty() {
        state.filtered_application_indices = (0..state.applications.len()).collect();
    } else {
        let query = state.query.to_lowercase();
        state.filtered_application_indices = state
            .applications
            .iter()
            .enumerate()
            .filter_map(|(index, app)| app.matches_query(&query).then_some(index))
            .collect();
    }
    let selected = selected_desktop_file.and_then(|desktop_file| {
        state
            .filtered_application_indices
            .iter()
            .position(|&index| state.applications[index].desktop_file == desktop_file)
    });
    state.selected = selected.unwrap_or_else(|| {
        state
            .selected
            .min(state.filtered_application_indices.len().saturating_sub(1))
    });
    state.hovered_application = None;
    rebuild_app_indices(state);
    rebuild_dock_derived(state);
}

pub(super) fn query_changed(state: &mut PickerSpike, query: String) -> Task<Message> {
    state.query = query;
    let query = state.query.to_lowercase();
    state.filtered_application_indices = state
        .applications
        .iter()
        .enumerate()
        .filter_map(|(index, app)| app.matches_query(&query).then_some(index))
        .collect();
    state.selected = 0;
    state.hovered_application = None;
    state.picker_scroll_offset = 0.0;
    operation::scroll_to::<Message>(APP_LIST_ID, scrollable::AbsoluteOffset { x: 0.0, y: 0.0 })
}

pub(super) fn select_application(state: &mut PickerSpike, name: String) -> Task<Message> {
    if let Some(index) = state
        .filtered_application_indices
        .iter()
        .position(|&app_index| state.applications[app_index].desktop_file == name)
    {
        state.selected = index;
        let centered_row = index.saturating_sub(4);
        return operation::scroll_to::<Message>(
            APP_LIST_ID,
            scrollable::AbsoluteOffset {
                x: 0.0,
                y: centered_row as f32 * PICKER_ROW_PITCH,
            },
        );
    }
    Task::none()
}

pub(super) fn move_selection(state: &mut PickerSpike, delta: i32) -> Task<Message> {
    if !state.picker_open || state.settings_open || state.context_target.is_some() {
        return Task::none();
    }
    let count = state.filtered_application_indices.len();
    if count > 0 {
        state.selected = (state.selected as i32 + delta).clamp(0, count as i32 - 1) as usize;
        let centered_row = state.selected.saturating_sub(4);
        return operation::scroll_to::<Message>(
            APP_LIST_ID,
            scrollable::AbsoluteOffset {
                x: 0.0,
                y: centered_row as f32 * PICKER_ROW_PITCH,
            },
        );
    }
    Task::none()
}

pub(super) fn activate_selection(state: &PickerSpike) -> Task<Message> {
    if !state.picker_open || state.settings_open || state.context_target.is_some() {
        return Task::none();
    }
    if let Some(app) = state
        .filtered_application_indices
        .get(state.selected)
        .and_then(|&index| state.applications.get(index))
    {
        return Task::done(Message::LaunchPickerApplication(app.desktop_file.clone()));
    }
    Task::none()
}

pub(super) fn toggle_picker(state: &mut PickerSpike) -> Task<Message> {
    state.color_picker = None;
    let was_open = state.picker_open || state.settings_open;
    state.picker_open = !was_open;
    state.settings_open = false;
    state.context_target = None;
    state.context_anchor = None;
    state.dock_visible = true;
    state.hide_generation = state.hide_generation.wrapping_add(1);
    if !was_open {
        let (inside_dock, inside_trigger) = pointer_over_dock_area(state);
        state.pointer_inside_dock = inside_dock;
        state.pointer_inside_trigger = inside_trigger;
        start_visibility_transition(state, 1.0);
        let focus = focus_popup_widget(state, "picker-search");
        if let Some(id) = state.surface_id {
            return Task::batch([Task::done(input_region_message(id, state, true)), focus]);
        }
        return focus;
    }
    let (inside_dock, inside_trigger) = pointer_over_dock_area(state);
    state.pointer_inside_dock = inside_dock;
    state.pointer_inside_trigger = inside_trigger;
    if !state.picker_open
        && state.auto_hide
        && !state.forced_visible
        && !state.pointer_inside_dock
        && !state.pointer_inside_trigger
        && let Some(id) = state.surface_id
    {
        return Task::batch([
            Task::done(input_region_message(id, state, true)),
            schedule_hide(state, id),
        ]);
    }
    if let Some(id) = state.surface_id {
        return Task::done(input_region_message(id, state, true));
    }
    Task::none()
}

pub(super) fn close_picker(state: &mut PickerSpike) -> Task<Message> {
    if state.picker_open || state.settings_open {
        state.picker_open = false;
        state.settings_open = false;
        state.color_picker = None;
        state.context_target = None;
        state.context_anchor = None;
        let (inside_dock, inside_trigger) = pointer_over_dock_area(state);
        state.pointer_inside_dock = inside_dock;
        state.pointer_inside_trigger = inside_trigger;
        if let Some(id) = state.surface_id {
            let geometry = Task::done(input_region_message(id, state, state.dock_visible));
            return if state.auto_hide
                && !state.forced_visible
                && !state.pointer_inside_dock
                && !state.pointer_inside_trigger
            {
                Task::batch([geometry, schedule_hide(state, id)])
            } else {
                geometry
            };
        }
    }
    Task::none()
}

pub(super) fn escape_pressed(state: &mut PickerSpike) -> Task<Message> {
    if state.settings_open && state.open_settings_choice.is_some() {
        state.open_settings_choice = None;
        Task::none()
    } else {
        Task::done(Message::ClosePicker)
    }
}

pub(super) fn show_applications(state: &mut PickerSpike) -> Task<Message> {
    state.color_picker = None;
    state.settings_open = false;
    state.picker_open = true;
    state.context_target = None;
    state.context_anchor = None;
    focus_popup_widget(state, "picker-search")
}

pub(super) fn show_settings(state: &mut PickerSpike) -> Task<Message> {
    state.settings_open = true;
    state.picker_open = true;
    state.settings_draft = state.config.clone();
    state.color_picker = None;
    state.settings_focus = Some(SettingsFocusTarget::Input(
        SettingsInputTarget::BackgroundColor,
    ));
    state.open_settings_choice = None;
    state.context_target = None;
    state.context_anchor = None;
    state.hide_generation = state.hide_generation.wrapping_add(1);
    state.dock_visible = true;
    let focus = focus_popup_widget(state, "settings-background-color");
    if let Some(id) = state.surface_id {
        return Task::batch([Task::done(input_region_message(id, state, true)), focus]);
    }
    focus
}

pub(super) fn reset_settings(state: &mut PickerSpike) {
    state.settings_draft = Config::default();
    state.settings_status =
        Some("Defaults loaded. Apply and Save to keep these settings.".to_owned());
    state.color_picker = None;
}

pub(super) fn open_color_picker_at(
    state: &mut PickerSpike,
    target: ColorTarget,
    anchor: (f32, f32),
) -> Task<Message> {
    if state
        .color_picker
        .as_ref()
        .is_some_and(|picker| picker.target == target)
    {
        state.color_picker = None;
        return Task::none();
    }
    let hex = settings_color(&state.settings_draft, target).to_owned();
    let (hue, saturation, value, alpha) = hex_to_hsva(&hex).unwrap_or((0.0, 0.0, 1.0, 1.0));
    state.color_picker = Some(ColorPickerState {
        target,
        anchor: Some(anchor),
        hue,
        saturation,
        value,
        alpha,
        hex_input: hex,
    });
    focus_popup_widget(state, "color-picker-hex")
}

pub(super) fn color_hue_changed(state: &mut PickerSpike, value: f32) {
    if let Some(picker) = &mut state.color_picker {
        picker.hue = value.clamp(0.0, 360.0);
    }
    sync_color_picker(state);
}

pub(super) fn color_sv_changed(state: &mut PickerSpike, saturation: f32, value: f32) {
    if let Some(picker) = &mut state.color_picker {
        picker.saturation = saturation.clamp(0.0, 1.0);
        picker.value = value.clamp(0.0, 1.0);
    }
    sync_color_picker(state);
}

pub(super) fn color_alpha_changed(state: &mut PickerSpike, value: f32) {
    if let Some(picker) = &mut state.color_picker {
        picker.alpha = value.clamp(0.0, 1.0);
    }
    sync_color_picker(state);
}

pub(super) fn color_hex_changed(state: &mut PickerSpike, value: String) {
    if let Some(picker) = &mut state.color_picker {
        picker.hex_input = value.clone();
        if let Some((hue, saturation, brightness, alpha)) = hex_to_hsva(&value) {
            picker.hue = hue;
            picker.saturation = saturation;
            picker.value = brightness;
            picker.alpha = alpha;
        }
        set_settings_color(&mut state.settings_draft, picker.target, value);
        state.settings_status = None;
    }
}

pub(super) fn move_settings_focus(state: &mut PickerSpike, direction: i32) -> Task<Message> {
    let order = settings_focus_order(&state.settings_draft);
    if !order.is_empty() {
        let current = state
            .settings_focus
            .and_then(|focused| order.iter().position(|target| *target == focused))
            .unwrap_or(0);
        let next = (current as i32 + direction).rem_euclid(order.len() as i32) as usize;
        let target = order[next];
        state.settings_focus = Some(target);
        state.open_settings_choice = None;

        if let SettingsFocusTarget::Input(input) = target {
            return focus_popup_widget(state, settings_input_id(input));
        }
        return iced_runtime::task::widget(iced::advanced::widget::operation::focusable::unfocus());
    }
    Task::none()
}

pub(super) fn focus_settings_choice(
    state: &mut PickerSpike,
    target: SettingsChoiceTarget,
) -> Task<Message> {
    state.settings_focus = Some(SettingsFocusTarget::Choice(target));
    state.open_settings_choice = None;
    iced_runtime::task::widget(iced::advanced::widget::operation::focusable::unfocus())
}

pub(super) fn open_focused_settings_choice(state: &mut PickerSpike) -> Task<Message> {
    if let Some(SettingsFocusTarget::Choice(target)) = state.settings_focus {
        if state.open_settings_choice == Some(target) {
            state.open_settings_choice = None;
        } else {
            state.open_settings_choice = Some(target);
            state.settings_choice_cursor = selected_settings_choice(&state.settings_draft, target);
        }
        return iced_runtime::task::widget(iced::advanced::widget::operation::focusable::unfocus());
    }
    Task::none()
}

pub(super) fn move_settings_choice(state: &mut PickerSpike, direction: i32) -> Task<Message> {
    if let Some(target) = state.open_settings_choice {
        let choices = settings_choice_options(target);
        if !choices.is_empty() {
            state.settings_choice_cursor = (state.settings_choice_cursor as i32 + direction)
                .rem_euclid(choices.len() as i32)
                as usize;
        }
        Task::none()
    } else {
        Task::done(Message::OpenFocusedSettingsChoice)
    }
}

pub(super) fn activate_settings_choice(state: &mut PickerSpike) -> Task<Message> {
    if let Some(target) = state.open_settings_choice {
        if let Some(option) = settings_choice_options(target).get(state.settings_choice_cursor) {
            state.open_settings_choice = None;
            return Task::done(Message::ChooseSettingsChoice(option.change.clone()));
        }
        Task::none()
    } else {
        Task::done(Message::OpenFocusedSettingsChoice)
    }
}

pub(super) fn choose_settings_choice(state: &mut PickerSpike, change: SettingsChange) {
    if let Some(target) = state.open_settings_choice {
        state.settings_focus = Some(SettingsFocusTarget::Choice(target));
    }
    state.open_settings_choice = None;
    super::state::edit_settings_draft(state, change);
}

pub(super) fn settings_slider_hovered(
    state: &mut PickerSpike,
    target: SettingsSliderTarget,
) -> Task<Message> {
    state.settings_focus = Some(SettingsFocusTarget::Slider(target));
    iced_runtime::task::widget(iced::advanced::widget::operation::focusable::unfocus())
}

pub(super) fn adjust_slider(state: &mut PickerSpike, direction: i32) {
    if let Some(SettingsFocusTarget::Slider(target)) = state.settings_focus {
        let change = adjust_settings_slider(&state.settings_draft, target, direction);
        super::state::edit_settings_draft(state, change);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::new_pointer_filter;
    use crate::config::Config;

    fn app(desktop_file: &str, name: &str) -> DesktopApp {
        DesktopApp {
            name: name.to_owned(),
            display_name: name.to_owned(),
            search_name: name.to_lowercase(),
            desktop_file: desktop_file.to_owned(),
            search_desktop_file: desktop_file.to_lowercase(),
            icon_path: None,
            matching_app_ids: vec![
                desktop_file.to_owned(),
                desktop_file
                    .strip_suffix(".desktop")
                    .unwrap_or(desktop_file)
                    .to_owned(),
            ],
        }
    }

    #[test]
    fn catalog_refresh_preserves_selected_application() {
        let mut state = PickerSpike::new(Config::default(), None, new_pointer_filter());
        applications_loaded(
            &mut state,
            vec![app("beta.desktop", "Beta"), app("gamma.desktop", "Gamma")],
        );
        state.selected = 1;

        applications_loaded(
            &mut state,
            vec![
                app("alpha.desktop", "Alpha"),
                app("beta.desktop", "Beta"),
                app("gamma.desktop", "Gamma"),
            ],
        );

        let selected = state
            .filtered_application_indices
            .get(state.selected)
            .map(|&index| state.applications[index].desktop_file.as_str());
        assert_eq!(selected, Some("gamma.desktop"));
    }

    #[test]
    fn catalog_refresh_applies_active_query_and_updates_aliases() {
        let mut state = PickerSpike::new(Config::default(), None, new_pointer_filter());
        state.query = "alpha".to_owned();

        applications_loaded(
            &mut state,
            vec![app("alpha.desktop", "Alpha"), app("beta.desktop", "Beta")],
        );

        assert_eq!(state.filtered_application_indices, vec![0]);
        assert_eq!(state.selected, 0);
        assert!(state.dock_derived.apps_by_id.contains_key("alpha"));
        assert!(state.dock_derived.apps_by_id.contains_key("alpha.desktop"));
    }

    #[test]
    fn identical_catalog_refresh_keeps_existing_state() {
        let mut state = PickerSpike::new(Config::default(), None, new_pointer_filter());
        let applications = vec![app("alpha.desktop", "Alpha")];
        applications_loaded(&mut state, applications.clone());
        state.hovered_application = Some(0);

        applications_loaded(&mut state, applications);

        assert_eq!(state.hovered_application, Some(0));
    }
}
