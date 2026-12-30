use crate::app::{Message, PickerSpike};
use crate::config::{DockConfig, dock_items_width, dock_pill_height};
use crate::unpinned_running_window_indices;
use crate::{COLOR_PICKER_SURFACE_EXTRA_HEIGHT, POPUP_SURFACE_EXTRA_HEIGHT, namespace};
use iced::Task;
use iced::widget::operation;
use iced_exwlshell::actions::RegionActionCB;
use iced_exwlshell::reexport::{
    Anchor, KeyboardInteractivity, Layer, LayerSize, Margin, NewLayerShellSettings, OutputOption,
};

pub(crate) fn dock_input_width(state: &PickerSpike) -> u16 {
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

pub(crate) fn dock_surface_height(state: &PickerSpike) -> u32 {
    dock_pill_height(&state.config.dock).saturating_add(u32::from(state.config.dock.inset_px))
}

pub(crate) fn popup_surface_height(state: &PickerSpike) -> u32 {
    dock_surface_height(state)
        .saturating_add(POPUP_SURFACE_EXTRA_HEIGHT)
        .saturating_add(COLOR_PICKER_SURFACE_EXTRA_HEIGHT)
}

pub(crate) fn popup_blocks_input(state: &PickerSpike) -> bool {
    state.picker_open
        || state.settings_open
        || state.color_picker.is_some()
        || state.context_target.is_some()
}

pub(crate) fn popup_surface_needed(state: &PickerSpike) -> bool {
    popup_blocks_input(state) || state.drag_source.is_some()
}

pub(crate) fn popup_keyboard_interactivity(state: &PickerSpike) -> KeyboardInteractivity {
    if popup_blocks_input(state) {
        KeyboardInteractivity::Exclusive
    } else {
        KeyboardInteractivity::None
    }
}

pub(crate) fn popup_layer_settings(state: &PickerSpike) -> NewLayerShellSettings {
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

pub(crate) fn focus_popup_widget(state: &mut PickerSpike, id: &'static str) -> Task<Message> {
    if state.popup_surface_ready {
        operation::focus(id)
    } else {
        state.pending_popup_focus = Some(id);
        Task::none()
    }
}

pub(crate) fn dock_geometry_height(state: &PickerSpike) -> u32 {
    effective_surface_height(state.surface_height, dock_surface_height(state))
}

pub(crate) fn popup_geometry_height(state: &PickerSpike) -> u32 {
    popup_surface_height(state)
}

fn effective_surface_height(measured: u32, requested: u32) -> u32 {
    if measured == 0 { requested } else { measured }
}

pub(crate) fn dock_height_from_config(dock: &DockConfig) -> u32 {
    dock_pill_height(dock)
}

pub(crate) fn pointer_is_over_pill(state: &PickerSpike, x: f32, y: f32) -> bool {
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

pub(crate) fn edge_trigger_height(state: &PickerSpike) -> u32 {
    u32::from(state.config.behavior.trigger_thickness_px)
        .max(u32::from(state.config.dock.inset_px).saturating_add(1))
}

pub(crate) fn pointer_is_in_trigger(state: &PickerSpike, y: f32) -> bool {
    pointer_is_in_trigger_at(y, dock_geometry_height(state), edge_trigger_height(state))
}

fn pointer_is_in_trigger_at(y: f32, surface_height: u32, trigger_height: u32) -> bool {
    let surface_height = surface_height as f32;
    y >= (surface_height - trigger_height as f32).max(0.0) && y <= surface_height
}

pub(crate) fn pointer_over_dock_area(state: &PickerSpike) -> (bool, bool) {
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

pub(crate) fn pin_drop_slot(state: &PickerSpike, x: f32, y: f32) -> Option<usize> {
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

pub(crate) fn dock_geometry_task(state: &PickerSpike, id: iced::window::Id) -> Task<Message> {
    Task::batch([
        Task::done(input_region_message(id, state, state.dock_visible)),
        Task::done(Message::ExclusiveZoneChange {
            id,
            zone_size: dock_exclusive_zone(state),
        }),
    ])
}

pub(crate) fn input_region_message(
    id: iced::window::Id,
    state: &PickerSpike,
    dock_visible: bool,
) -> Message {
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

pub(crate) fn popup_input_region_message(id: iced::window::Id, state: &PickerSpike) -> Message {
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
