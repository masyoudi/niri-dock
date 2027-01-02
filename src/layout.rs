use crate::app::{Message, PickerSpike};
use crate::config::{DockConfig, Position, dock_items_width, dock_pill_height};
use crate::unpinned_running_window_indices;
use crate::{
    COLOR_PICKER_SURFACE_EXTRA_HEIGHT, PICKER_POPUP_WIDTH, POPUP_SURFACE_EXTRA_HEIGHT, namespace,
};
use iced::Task;
use iced::widget::operation;
use iced_exwlshell::actions::RegionActionCB;
use iced_exwlshell::reexport::{
    Anchor, KeyboardInteractivity, Layer, LayerSize, Margin, NewLayerShellSettings, OutputOption,
};

pub(crate) fn dock_is_vertical(position: Position) -> bool {
    matches!(position, Position::Left | Position::Right)
}

/// Padding inside the pill around the scroll viewport.
pub(crate) const PILL_INNER_PADDING: f32 = 12.0;
/// Padding of the pill container's own border area.
pub(crate) const PILL_OUTER_PADDING: f32 = 2.0;
/// Fixed length added around the scroll viewport inside the pill on each axis.
pub(crate) const PILL_LENGTH_CHROME: u32 = 28;
/// Padding around the items row inside the scroll viewport.
pub(crate) const ITEMS_PADDING: f32 = 8.0;
/// Gap between an item and its indicator.
pub(crate) const INDICATOR_GAP: f32 = 3.0;
/// Offset from the pill edge to the first item on the cross axis.
pub(crate) const PILL_EDGE_INSET: f32 = PILL_OUTER_PADDING + PILL_INNER_PADDING;
/// Gap between the dock edge and an open popup.
pub(crate) const POPUP_GAP: f32 = 5.0;

/// Natural length of the dock content along its axis, before capping.
pub(crate) fn dock_row_width(state: &PickerSpike) -> u32 {
    let running = unpinned_running_window_indices(state).len();
    dock_items_width(
        state.config.dock.icon_size,
        state.config.dock.padding,
        state.config.dock.spacing,
        state.config.pinned.len().saturating_add(running),
        running > 0,
    )
}

pub(crate) fn dock_input_width(state: &PickerSpike) -> u16 {
    // Keep this in step with the fixed-size widgets built in `view`: the scroll
    // viewport is the smaller of the natural bar length, configured max width,
    // and the monitor extent along the dock axis minus the pill chrome.
    capped_pill_length(
        state.config.dock.position,
        state.surface_width,
        state.surface_height,
        dock_row_width(state),
        state.config.dock.max_width,
    ) as u16
}

/// Pill length along the dock axis, capped by `max_width` and by the monitor
/// extent on that axis so the pill never grows past the surface.
fn capped_pill_length(
    position: Position,
    surface_width: u32,
    surface_height: u32,
    row_width: u32,
    max_width: u16,
) -> u32 {
    let bar_extent = if dock_is_vertical(position) {
        surface_height
    } else {
        surface_width
    };
    let monitor_cap = if bar_extent > PILL_LENGTH_CHROME {
        bar_extent - PILL_LENGTH_CHROME
    } else {
        u32::MAX
    };
    let viewport = row_width.min(u32::from(max_width)).min(monitor_cap).max(1);
    viewport
        .saturating_add(PILL_LENGTH_CHROME)
        .clamp(1, u32::from(u16::MAX))
}

/// Configured thickness of the dock surface across the bar (pill + inset).
pub(crate) fn dock_surface_height(state: &PickerSpike) -> u32 {
    dock_pill_height(&state.config.dock).saturating_add(u32::from(state.config.dock.inset_px))
}

pub(crate) fn popup_surface_height(state: &PickerSpike) -> u32 {
    let extra = POPUP_SURFACE_EXTRA_HEIGHT.saturating_add(COLOR_PICKER_SURFACE_EXTRA_HEIGHT);
    if state.auto_hide {
        dock_surface_height(state).saturating_add(extra)
    } else {
        // A visible dock reserves its edge. The popup layer avoids that edge,
        // so its surface starts past the dock and needs no room for it.
        extra
    }
}

fn popup_surface_width(state: &PickerSpike) -> u32 {
    let popup_width = (POPUP_GAP + PICKER_POPUP_WIDTH) as u32;
    // When the dock reserves its edge, the popup layer avoids that edge too,
    // so its surface starts past the dock thickness and no longer needs room
    // for the dock itself. An auto-hidden dock reserves nothing.
    if state.auto_hide {
        dock_surface_height(state).saturating_add(popup_width)
    } else {
        popup_width
    }
}

pub(crate) fn popup_geometry_width(state: &PickerSpike) -> u32 {
    match state.config.dock.position {
        Position::Left | Position::Right => popup_surface_width(state),
        _ => state.surface_width,
    }
}

pub(crate) fn popup_layer_size(state: &PickerSpike) -> LayerSize {
    match state.config.dock.position {
        Position::Left | Position::Right => {
            LayerSize::fill_height(popup_surface_width(state).max(1))
        }
        _ => LayerSize::fill_width(popup_surface_height(state)),
    }
}

pub(crate) fn popup_surface_metric(state: &PickerSpike) -> u32 {
    match state.config.dock.position {
        Position::Left | Position::Right => popup_surface_width(state),
        _ => popup_surface_height(state),
    }
}

pub(crate) fn dock_anchor(position: Position) -> Anchor {
    match position {
        Position::Top => Anchor::Top,
        Position::Left => Anchor::Left,
        Position::Right => Anchor::Right,
        Position::Bottom => Anchor::Bottom,
    }
}

pub(crate) fn dock_layer_size(position: Position, thickness: u32) -> LayerSize {
    let thickness = thickness.max(1);
    match position {
        Position::Left | Position::Right => LayerSize::fill_height(thickness),
        Position::Bottom | Position::Top => LayerSize::fill_width(thickness),
    }
}

pub(crate) fn popup_anchor(position: Position) -> Anchor {
    // Popups grow away from the dock: above a bottom dock, below a top dock,
    // and beside a left or right dock.
    dock_anchor(position)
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
        size: popup_layer_size(state),
        layer: Layer::Overlay,
        anchor: popup_anchor(state.config.dock.position),
        // Avoid other panels' exclusive zones, but reserve nothing for the popup.
        exclusive_zone: Some(0),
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

/// Compositor-measured thickness of the dock surface across the bar.
pub(crate) fn dock_geometry_height(state: &PickerSpike) -> u32 {
    let measured = if dock_is_vertical(state.config.dock.position) {
        state.surface_width
    } else {
        state.surface_height
    };
    effective_surface_height(measured, dock_surface_height(state))
}

pub(crate) fn popup_geometry_height(state: &PickerSpike) -> u32 {
    if dock_is_vertical(state.config.dock.position) && state.surface_height > 0 {
        state.surface_height
    } else {
        popup_surface_height(state)
    }
}

fn effective_surface_height(measured: u32, requested: u32) -> u32 {
    if measured == 0 { requested } else { measured }
}

pub(crate) fn dock_height_from_config(dock: &DockConfig) -> u32 {
    dock_pill_height(dock)
}

/// Pill rectangle in dock-surface coordinates.
pub(crate) fn dock_pill_rect(state: &PickerSpike) -> (f32, f32, f32, f32) {
    let position = state.config.dock.position;
    let inset = f32::from(state.config.dock.inset_px);
    let thickness = dock_geometry_height(state) as f32;
    let default_length = f32::from(dock_input_width(state));
    if dock_is_vertical(position) {
        let surface_height = if state.surface_height > 0 {
            state.surface_height as f32
        } else {
            default_length
        };
        let pill_width = if state.pill_width > 0 {
            state.pill_width as f32
        } else {
            thickness
        };
        let pill_height = if state.pill_height > 0 {
            state.pill_height as f32
        } else {
            default_length
        };
        let left = match position {
            Position::Right => (thickness - pill_width - inset).max(0.0),
            _ => inset,
        };
        let top = ((surface_height - pill_height) / 2.0).max(0.0);
        (left, top, pill_width, pill_height)
    } else {
        let surface_width = if state.surface_width > 0 {
            state.surface_width as f32
        } else {
            default_length
        };
        let pill_width = if state.pill_width > 0 {
            state.pill_width as f32
        } else {
            default_length
        };
        let pill_height = if state.pill_height > 0 {
            state.pill_height as f32
        } else {
            thickness
        };
        let left = ((surface_width - pill_width) / 2.0).max(0.0);
        let top = match position {
            Position::Top => inset,
            _ => (thickness - pill_height - inset).max(0.0),
        };
        (left, top, pill_width, pill_height)
    }
}

pub(crate) fn pointer_is_over_pill(state: &PickerSpike, x: f32, y: f32) -> bool {
    let (left, top, width, height) = dock_pill_rect(state);
    x >= left && x < left + width && y >= top && y < top + height
}

pub(crate) fn edge_trigger_height(state: &PickerSpike) -> u32 {
    u32::from(state.config.behavior.trigger_thickness_px)
        .max(u32::from(state.config.dock.inset_px).saturating_add(1))
}

pub(crate) fn pointer_is_in_trigger(state: &PickerSpike, x: f32, y: f32) -> bool {
    point_is_in_trigger(
        state.config.dock.position,
        x,
        y,
        dock_geometry_height(state),
        edge_trigger_height(state),
    )
}

fn point_is_in_trigger(
    position: Position,
    x: f32,
    y: f32,
    thickness: u32,
    trigger_height: u32,
) -> bool {
    let thickness = thickness as f32;
    let trigger = (trigger_height as f32).min(thickness);
    match position {
        Position::Top => y >= 0.0 && y <= trigger,
        Position::Left => x >= 0.0 && x <= trigger,
        Position::Right => x >= thickness - trigger && x <= thickness,
        Position::Bottom => y >= thickness - trigger && y <= thickness,
    }
}

/// Offset from popup-surface x coordinates to dock-surface x coordinates on
/// the horizontal axis, for vertical docks.
///
/// A visible vertical dock reserves its edge, and the popup layer avoids that
/// reserved edge, so the popup surface starts next to the dock. An auto-hidden
/// dock reserves nothing, so the popup surface still covers the dock area.
pub(crate) fn popup_x_shift(state: &PickerSpike) -> f32 {
    let position = state.config.dock.position;
    if !dock_is_vertical(position) {
        return 0.0;
    }
    let dock_thickness = dock_surface_height(state) as f32;
    let popup_width = popup_geometry_width(state) as f32;
    let (left, right) = if state.auto_hide {
        (0.0, dock_thickness - popup_width)
    } else {
        (dock_thickness, -popup_width)
    };
    match position {
        Position::Right => right,
        _ => left,
    }
}

/// Left edge of a popup of `width` next to a vertical dock, in popup-surface
/// coordinates.
pub(crate) fn vertical_popup_left(state: &PickerSpike, width: f32) -> f32 {
    let dock_left = match state.config.dock.position {
        Position::Right => -POPUP_GAP - width,
        _ => dock_surface_height(state) as f32 + POPUP_GAP,
    };
    (dock_left - popup_x_shift(state))
        .clamp(0.0, (popup_geometry_width(state) as f32 - width).max(0.0))
}

/// Offset from popup-surface y coordinates to dock-surface y coordinates on
/// the horizontal docks. Vertical docks share the y axis with their popup.
pub(crate) fn popup_y_shift(state: &PickerSpike) -> f32 {
    let position = state.config.dock.position;
    if dock_is_vertical(position) {
        return 0.0;
    }
    let dock_thickness = dock_surface_height(state) as f32;
    let popup_height = popup_geometry_height(state) as f32;
    let (top, bottom) = if state.auto_hide {
        (0.0, dock_thickness - popup_height)
    } else {
        (dock_thickness, -popup_height)
    };
    match position {
        Position::Top => top,
        _ => bottom,
    }
}

/// Map a point in popup-surface coordinates into dock-surface coordinates.
pub(crate) fn popup_point_to_dock(x: f32, y: f32, shift_x: f32, shift_y: f32) -> (f32, f32) {
    (x + shift_x, y + shift_y)
}

/// Map a point in dock-surface coordinates into popup-surface coordinates.
pub(crate) fn dock_point_to_popup(x: f32, y: f32, shift_x: f32, shift_y: f32) -> (f32, f32) {
    (x - shift_x, y - shift_y)
}

/// Pill rectangle in popup-surface coordinates.
pub(crate) fn dock_pill_rect_in_popup(state: &PickerSpike) -> (f32, f32, f32, f32) {
    let (left, top, width, height) = dock_pill_rect(state);
    let (left, top) = dock_point_to_popup(left, top, popup_x_shift(state), popup_y_shift(state));
    (left, top, width, height)
}

pub(crate) fn pointer_over_dock_area(state: &PickerSpike) -> (bool, bool) {
    let on_popup =
        state.popup_surface_id.is_some() && state.pointer_surface == state.popup_surface_id;
    let on_dock = state.surface_id.is_some() && state.pointer_surface == state.surface_id;
    let position = if on_popup {
        state.popup_pointer_position
    } else if on_dock {
        state.pointer_position
    } else {
        return (false, false);
    };
    let Some((x, y)) = position else {
        return (false, false);
    };
    let (x, y) = if on_popup {
        popup_point_to_dock(x, y, popup_x_shift(state), popup_y_shift(state))
    } else {
        (x, y)
    };
    (
        pointer_is_over_pill(state, x, y),
        pointer_is_in_trigger(state, x, y),
    )
}

pub(crate) fn pin_drop_slot(state: &PickerSpike, x: f32, y: f32) -> Option<usize> {
    if !pointer_is_over_pill(state, x, y) {
        return None;
    }
    let vertical = dock_is_vertical(state.config.dock.position);
    let (left, top, width, height) = dock_pill_rect(state);
    let (axis, origin, length) = if vertical {
        (y, top, height)
    } else {
        (x, left, width)
    };
    let icon_size = f32::from(state.config.dock.icon_size);
    let padding = f32::from(state.config.dock.padding);
    let pins_start =
        origin + PILL_EDGE_INSET + icon_size + padding * 2.0 + f32::from(state.config.dock.spacing);
    let pins_end = origin + length - 12.0;
    let pitch = icon_size + padding * 2.0 + f32::from(state.config.dock.spacing);
    pin_insertion_slot(
        axis,
        pins_start,
        pins_end,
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
    if !state.auto_hide {
        dock_height_from_config(&state.config.dock)
            .saturating_add(u32::from(state.config.dock.inset_px))
            .min(i32::MAX as u32) as i32
    } else if !state.dock_visible {
        0
    } else {
        let base = dock_height_from_config(&state.config.dock)
            .saturating_add(u32::from(state.config.dock.inset_px)) as f32;
        (base * state.visibility_progress).round() as i32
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

/// Clip a pill rectangle to the surface so the region never exceeds the surface bounds.
fn clamp_pill_rect(
    pill: (i32, i32, i32, i32),
    width: i32,
    height: i32,
) -> Option<(i32, i32, i32, i32)> {
    let (left, top, pill_width, pill_height) = pill;
    let w = pill_width.min(width);
    let h = pill_height.min(height);
    if w <= 0 || h <= 0 {
        return None;
    }
    let x = left.clamp(0, (width - w).max(0));
    let y = top.clamp(0, (height - h).max(0));
    Some((x, y, w, h))
}

/// Trigger strip rectangle in dock-surface coordinates.
pub(crate) fn trigger_input_rect(
    position: Position,
    width: i32,
    height: i32,
    trigger: i32,
) -> (i32, i32, i32, i32) {
    match position {
        Position::Top => (0, 0, width, height.min(trigger)),
        Position::Bottom => {
            let h = height.min(trigger);
            (0, height - h, width, h)
        }
        Position::Left => (0, 0, width.min(trigger), height),
        Position::Right => {
            let w = width.min(trigger);
            (width - w, 0, w, height)
        }
    }
}

pub(crate) fn input_region_message(
    id: iced::window::Id,
    state: &PickerSpike,
    dock_visible: bool,
) -> Message {
    let (pill_left, pill_top, pill_width, pill_height) = dock_pill_rect(state);
    let pill_left = pill_left.round() as i32;
    let pill_top = pill_top.round() as i32;
    let pill_width = pill_width.round() as i32;
    let pill_height = pill_height.round() as i32;
    let configured_trigger = edge_trigger_height(state).min(i32::MAX as u32) as i32;
    let auto_hide = state.auto_hide;
    let position = state.config.dock.position;
    Message::SetInputRegion {
        id,
        callback: RegionActionCB::new(move |region| {
            let width = region.surface_width() as i32;
            let height = region.surface_height() as i32;
            let trigger_rect = trigger_input_rect(position, width, height, configured_trigger);
            if dock_visible {
                if let Some((x, y, w, h)) = clamp_pill_rect(
                    (pill_left, pill_top, pill_width, pill_height),
                    width,
                    height,
                ) {
                    let _ = region.add(x, y, w, h);
                }
                if auto_hide {
                    let (x, y, w, h) = trigger_rect;
                    let _ = region.add(x, y, w, h);
                }
            } else if auto_hide {
                let (x, y, w, h) = trigger_rect;
                let _ = region.add(x, y, w, h);
            }
        }),
    }
}

pub(crate) fn popup_input_region_message(id: iced::window::Id, state: &PickerSpike) -> Message {
    let blocks_input = popup_blocks_input(state);
    let (pill_left, pill_top, pill_width, pill_height) = dock_pill_rect_in_popup(state);
    let pill_left = pill_left.round() as i32;
    let pill_top = pill_top.round() as i32;
    let pill_width = pill_width.round() as i32;
    let pill_height = pill_height.round() as i32;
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
            if pill_width > 0 && pill_height > 0 {
                let x0 = pill_left.max(0);
                let y0 = pill_top.max(0);
                let x1 = (pill_left + pill_width).min(width);
                let y1 = (pill_top + pill_height).min(height);
                if x1 > x0 && y1 > y0 {
                    let _ = region.subtract(x0, y0, x1 - x0, y1 - y0);
                }
            }
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        PILL_LENGTH_CHROME, capped_pill_length, clamp_pill_rect, dock_point_to_popup,
        effective_surface_height, pin_insertion_slot, point_is_in_trigger, popup_point_to_dock,
        popup_x_shift, popup_y_shift, trigger_input_rect, vertical_popup_left,
    };
    use crate::app::{PickerSpike, new_pointer_filter};
    use crate::config::{Config, Position, VisibilityMode};

    fn state_at(position: Position, always_visible: bool) -> PickerSpike {
        let mut config = Config::default();
        config.dock.position = position;
        if always_visible {
            config.behavior.visibility = VisibilityMode::AlwaysVisible;
        }
        PickerSpike::new(config, None, new_pointer_filter())
    }

    #[test]
    fn edge_trigger_uses_the_compositor_measured_surface_height() {
        let measured_height = effective_surface_height(1_029, 1_076);

        assert_eq!(measured_height, 1_029);
        assert!(point_is_in_trigger(
            Position::Bottom,
            0.0,
            1_025.0,
            measured_height,
            12
        ));
        assert!(!point_is_in_trigger(
            Position::Bottom,
            0.0,
            1_025.0,
            1_076,
            12
        ));
        assert!(point_is_in_trigger(Position::Top, 0.0, 6.0, 78, 12));
        assert!(!point_is_in_trigger(Position::Top, 0.0, 20.0, 78, 12));
        assert!(point_is_in_trigger(Position::Left, 6.0, 400.0, 78, 12));
        assert!(!point_is_in_trigger(Position::Left, 20.0, 400.0, 78, 12));
        assert!(point_is_in_trigger(Position::Right, 72.0, 400.0, 78, 12));
        assert!(!point_is_in_trigger(Position::Right, 60.0, 400.0, 78, 12));
        assert_eq!(effective_surface_height(0, 1_076), 1_076);
    }

    #[test]
    fn trigger_rect_sits_on_the_outer_edge_for_all_positions() {
        let cases = [
            (Position::Bottom, 1646, 82, (0, 70, 1646, 12)),
            (Position::Top, 1646, 82, (0, 0, 1646, 12)),
            (Position::Left, 82, 1029, (0, 0, 12, 1029)),
            (Position::Right, 82, 1029, (70, 0, 12, 1029)),
        ];
        for (position, width, height, expected) in cases {
            assert_eq!(
                trigger_input_rect(position, width, height, 12),
                expected,
                "{position:?}"
            );
        }
    }

    #[test]
    fn dock_length_never_exceeds_the_surface_for_any_position() {
        let cases = [
            (Position::Bottom, 1646, 82),
            (Position::Top, 1646, 82),
            (Position::Left, 82, 1029),
            (Position::Right, 82, 1029),
        ];
        let long_row = 100_000;
        for (position, surface_w, surface_h) in cases {
            let extent = if matches!(position, Position::Left | Position::Right) {
                surface_h
            } else {
                surface_w
            };
            let pill_length = capped_pill_length(position, surface_w, surface_h, long_row, 8192);
            assert_eq!(
                pill_length, extent,
                "{position:?}: capped length must equal the monitor extent"
            );
            assert!(pill_length - PILL_LENGTH_CHROME <= extent);
            let short = capped_pill_length(position, surface_w, surface_h, 300, 8192);
            assert_eq!(short, 300 + PILL_LENGTH_CHROME, "{position:?}");
        }
    }

    #[test]
    fn clamp_pill_rect_clips_an_oversized_pill() {
        assert_eq!(
            clamp_pill_rect((0, 0, 75, 1030), 82, 1029),
            Some((0, 0, 75, 1029))
        );
        assert_eq!(
            clamp_pill_rect((-5, -3, 30, 40), 82, 1029),
            Some((0, 0, 30, 40))
        );
        assert_eq!(
            clamp_pill_rect((100, 0, 30, 40), 82, 1029),
            Some((52, 0, 30, 40))
        );
        assert_eq!(clamp_pill_rect((0, 0, 0, 40), 82, 1029), None);
    }

    #[test]
    fn vertical_popup_shift_matches_dock_edge_and_visibility() {
        // Auto-hidden left dock reserves nothing, so the popup surface covers
        // the dock area and starts at the screen edge.
        let left_auto = state_at(Position::Left, false);
        assert_eq!(popup_x_shift(&left_auto), 0.0);
        assert_eq!(vertical_popup_left(&left_auto, 360.0), 87.0);

        // Visible left dock reserves its edge; the popup surface starts past it.
        let left_visible = state_at(Position::Left, true);
        assert_eq!(popup_x_shift(&left_visible), 82.0);
        assert_eq!(vertical_popup_left(&left_visible, 360.0), 5.0);

        // Right mirrors left.
        let right_auto = state_at(Position::Right, false);
        assert_eq!(popup_x_shift(&right_auto), 82.0 - 447.0);
        assert_eq!(vertical_popup_left(&right_auto, 360.0), 0.0);
        let right_visible = state_at(Position::Right, true);
        assert_eq!(popup_x_shift(&right_visible), -365.0);
        assert_eq!(vertical_popup_left(&right_visible, 360.0), 0.0);

        // Horizontal docks share the dock and popup origin on the x axis.
        assert_eq!(popup_x_shift(&state_at(Position::Bottom, true)), 0.0);
        assert_eq!(popup_x_shift(&state_at(Position::Top, false)), 0.0);
    }

    #[test]
    fn popup_and_dock_points_round_trip_for_every_orientation() {
        let cases = [
            (Position::Left, 0.0, 0.0),
            (Position::Left, 82.0, 0.0),
            (Position::Right, 82.0 - 447.0, 0.0),
            (Position::Right, -365.0, 0.0),
            (Position::Top, 0.0, 0.0),
            (Position::Top, 0.0, 82.0),
            (Position::Bottom, 0.0, -776.0),
        ];
        for (position, shift_x, shift_y) in cases {
            let (x, y) = dock_point_to_popup(-100.0, 50.0, shift_x, shift_y);
            assert_eq!(
                popup_point_to_dock(x, y, shift_x, shift_y),
                (-100.0, 50.0),
                "{position:?} shift ({shift_x}, {shift_y})"
            );
        }

        let (x, y) = dock_point_to_popup(300.0, 50.0, 0.0, -776.0);
        assert_eq!((x, y), (300.0, 826.0));
    }

    #[test]
    fn horizontal_popup_shift_matches_dock_edge_and_visibility() {
        // A visible top dock starts the popup past its reserved edge; an
        // auto-hidden one has both surfaces at the screen edge.
        assert_eq!(popup_y_shift(&state_at(Position::Top, true)), 82.0);
        assert_eq!(popup_y_shift(&state_at(Position::Top, false)), 0.0);

        // A bottom dock opens the popup above its inner edge in both modes.
        assert_eq!(popup_y_shift(&state_at(Position::Bottom, true)), -776.0);
        assert_eq!(popup_y_shift(&state_at(Position::Bottom, false)), -776.0);

        // Vertical docks share the y axis with their popup.
        assert_eq!(popup_y_shift(&state_at(Position::Left, true)), 0.0);
        assert_eq!(popup_y_shift(&state_at(Position::Right, false)), 0.0);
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
