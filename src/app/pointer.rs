use super::{Message, PickerSpike};
use crate::config::Position;
use crate::layout::{
    dock_geometry_height, dock_pill_rect, edge_trigger_height, popup_point_to_dock, popup_x_shift,
    popup_y_shift,
};
use iced::Subscription;
use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct PointerFilter {
    position: Position,
    dock_surface: Option<iced::window::Id>,
    popup_surface: Option<iced::window::Id>,
    drag_active: bool,
    pill_left: f32,
    pill_right: f32,
    pill_top: f32,
    pill_bottom: f32,
    trigger_top: f32,
    dock_height: f32,
    popup_shift_x: f32,
    popup_shift_y: f32,
}

pub(crate) type SharedPointerFilter = Arc<Mutex<PointerFilter>>;

pub(crate) fn new_pointer_filter() -> SharedPointerFilter {
    Arc::new(Mutex::new(PointerFilter::default()))
}

pub(crate) fn redraw_scope(
    message: &Message,
    shared_filter: &SharedPointerFilter,
) -> iced_exwlshell::redraw::Scope {
    use iced_exwlshell::redraw::Scope;

    let filter = *shared_filter
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let dock = || filter.dock_surface.map_or(Scope::All, Scope::Window);
    let popup = || filter.popup_surface.map_or(Scope::None, Scope::Window);

    match message {
        Message::IpcActionFinished(_) => Scope::None,
        Message::NiriUpdate(update) if update.state.is_none() => Scope::None,
        Message::PointerEntered(id) | Message::PointerLeft(id) => {
            if filter.popup_surface == Some(*id) {
                Scope::None
            } else {
                dock()
            }
        }
        Message::PointerMoved { .. } => {
            if filter.drag_active {
                Scope::All
            } else {
                Scope::None
            }
        }
        Message::ShowAfterDelay { .. }
        | Message::HideAfterDelay { .. }
        | Message::AnimationTick(_)
        | Message::DockItemHovered(_)
        | Message::DockItemHoverLeft
        | Message::DockScrollChanged(_)
        | Message::DockScrollTo(_)
        | Message::DockWheel { .. } => dock(),
        Message::QueryChanged(_)
        | Message::SelectApplication(_)
        | Message::ApplicationItemHovered(_)
        | Message::ApplicationItemHoverLeft(_)
        | Message::ShowApplications
        | Message::ShowSettings
        | Message::FocusNext
        | Message::FocusPrevious
        | Message::MoveSettingsFocus(_)
        | Message::FocusSettingsChoice(_)
        | Message::OpenFocusedSettingsChoice
        | Message::MoveSettingsChoice(_)
        | Message::ActivateSettingsChoice
        | Message::ChooseSettingsChoice(_)
        | Message::SettingsSliderHovered(_)
        | Message::AdjustSettingsSlider(_)
        | Message::MoveSelection(_)
        | Message::EditSettings(_)
        | Message::ResetSettings
        | Message::ColorHueChanged(_)
        | Message::ColorSvChanged { .. }
        | Message::ColorAlphaChanged(_)
        | Message::ColorHexChanged(_)
        | Message::PickerScrollChanged { .. } => popup(),
        _ => Scope::All,
    }
}

impl PointerFilter {
    fn zone(&self, window: iced::window::Id, x: f32, y: f32) -> (bool, bool) {
        let (x, y) = if Some(window) == self.dock_surface {
            (x, y)
        } else if Some(window) == self.popup_surface {
            popup_point_to_dock(x, y, self.popup_shift_x, self.popup_shift_y)
        } else {
            return (false, false);
        };
        let in_pill = x >= self.pill_left
            && x < self.pill_right
            && y >= self.pill_top
            && y < self.pill_bottom;
        let in_trigger = match self.position {
            Position::Top => y >= 0.0 && y <= self.trigger_top,
            Position::Bottom => y >= self.trigger_top && y <= self.dock_height,
            Position::Left => x >= 0.0 && x <= self.trigger_top,
            Position::Right => x >= self.trigger_top && x <= self.dock_height,
        };
        (in_pill, in_trigger)
    }

    fn should_emit_move(
        &self,
        window: iced::window::Id,
        last_zone: Option<(bool, bool)>,
        zone: (bool, bool),
    ) -> bool {
        (self.drag_active && self.dock_surface == Some(window)) || last_zone != Some(zone)
    }
}

fn pointer_filter(state: &PickerSpike) -> PointerFilter {
    let dock_height = dock_geometry_height(state) as f32;
    let (pill_left, pill_top, pill_width, pill_height) = dock_pill_rect(state);
    let position = state.config.dock.position;
    let trigger = edge_trigger_height(state) as f32;
    let trigger_top = match position {
        Position::Top | Position::Left => trigger,
        Position::Bottom | Position::Right => (dock_height - trigger).max(0.0),
    };
    PointerFilter {
        position,
        dock_surface: state.surface_id,
        popup_surface: state.popup_surface_id,
        drag_active: state.drag_source.is_some(),
        pill_left,
        pill_right: pill_left + pill_width,
        pill_top,
        pill_bottom: pill_top + pill_height,
        trigger_top,
        dock_height,
        popup_shift_x: popup_x_shift(state),
        popup_shift_y: popup_y_shift(state),
    }
}

pub(super) fn sync_pointer_filter(state: &PickerSpike) {
    *state
        .pointer_filter
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = pointer_filter(state);
}

struct PointerEvents(Arc<Mutex<PointerFilter>>);

impl iced::advanced::subscription::Recipe for PointerEvents {
    type Output = Message;

    fn hash(&self, state: &mut iced::advanced::subscription::Hasher) {
        std::any::TypeId::of::<Self>().hash(state);
    }

    fn stream(
        self: Box<Self>,
        input: iced::advanced::subscription::EventStream,
    ) -> iced::futures::stream::BoxStream<'static, Message> {
        use iced::futures::{StreamExt, future};

        let shared_filter = self.0;
        let mut last_sent: HashMap<iced::window::Id, (bool, bool)> = HashMap::new();
        let mut last_cursor: HashMap<iced::window::Id, (f32, f32)> = HashMap::new();
        Box::pin(input.filter_map(move |event| {
            let message = match event {
                iced::advanced::subscription::Event::Interaction {
                    window,
                    event,
                    status,
                } => match event {
                    iced::Event::Mouse(iced::mouse::Event::CursorEntered) => {
                        last_sent.remove(&window);
                        Some(Message::PointerEntered(window))
                    }
                    iced::Event::Mouse(iced::mouse::Event::CursorLeft) => {
                        last_sent.remove(&window);
                        last_cursor.remove(&window);
                        Some(Message::PointerLeft(window))
                    }
                    iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                        let (x, y) = (position.x, position.y);
                        last_cursor.insert(window, (x, y));
                        let filter = *shared_filter
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner());
                        let zone = filter.zone(window, x, y);
                        let last_zone = last_sent.get(&window).copied();
                        if filter.should_emit_move(window, last_zone, zone) {
                            last_sent.insert(window, zone);
                            Some(Message::PointerMoved { id: window, x, y })
                        } else {
                            None
                        }
                    }
                    iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                        iced::mouse::Button::Left,
                    )) => Some(Message::OutsideClick {
                        id: window,
                        status,
                        position: last_cursor.get(&window).copied(),
                    }),
                    iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                        iced::mouse::Button::Left,
                    )) => Some(Message::EndDrag {
                        id: window,
                        position: last_cursor.get(&window).copied(),
                    }),
                    iced::Event::Mouse(iced::mouse::Event::WheelScrolled { delta })
                        if status == iced::event::Status::Ignored =>
                    {
                        let (x, y) = match delta {
                            iced::mouse::ScrollDelta::Lines { x, y } => (x * 60.0, y * 60.0),
                            iced::mouse::ScrollDelta::Pixels { x, y } => (x, y),
                        };
                        (x.abs() <= f32::EPSILON && y.abs() > f32::EPSILON).then_some(
                            Message::DockWheel {
                                id: window,
                                delta: -y,
                            },
                        )
                    }
                    _ => None,
                },
                iced::advanced::subscription::Event::SystemThemeChanged(_) => None,
            };
            future::ready(message)
        }))
    }
}

pub(super) fn pointer_events(state: &PickerSpike) -> Subscription<Message> {
    iced::advanced::subscription::from_recipe(PointerEvents(Arc::clone(&state.pointer_filter)))
}

#[cfg(test)]
mod tests {
    use super::PointerFilter;
    use crate::config::Position;

    fn sample_filter(
        dock_surface: iced::window::Id,
        popup_surface: iced::window::Id,
        drag_active: bool,
    ) -> PointerFilter {
        PointerFilter {
            position: Position::Bottom,
            dock_surface: Some(dock_surface),
            popup_surface: Some(popup_surface),
            drag_active,
            pill_left: 400.0,
            pill_right: 800.0,
            pill_top: 10.0,
            pill_bottom: 70.0,
            trigger_top: 66.0,
            dock_height: 78.0,
            popup_shift_x: 0.0,
            popup_shift_y: -776.0,
        }
    }

    #[test]
    fn pointer_filter_maps_dock_and_popup_zones() {
        let dock = iced::window::Id::unique();
        let popup = iced::window::Id::unique();
        let filter = sample_filter(dock, popup, false);

        assert_eq!(filter.zone(dock, 500.0, 40.0), (true, false));
        assert_eq!(filter.zone(dock, 500.0, 68.0), (true, true));
        assert_eq!(filter.zone(dock, 100.0, 72.0), (false, true));
        assert_eq!(filter.zone(dock, 100.0, 20.0), (false, false));

        // Popup coordinates map back through the popup y shift.
        let popup_y = 816.0;
        assert_eq!(filter.zone(popup, 500.0, popup_y), (true, false));
        assert_eq!(filter.zone(popup, 500.0, 200.0), (false, false));
    }

    #[test]
    fn pointer_filter_is_axis_aware_for_every_position() {
        let dock = iced::window::Id::unique();
        let popup = iced::window::Id::unique();
        let base = sample_filter(dock, popup, false);

        let left = PointerFilter {
            position: Position::Left,
            pill_left: 8.0,
            pill_right: 83.0,
            pill_top: 288.0,
            pill_bottom: 741.0,
            trigger_top: 12.0,
            dock_height: 82.0,
            ..base
        };
        assert_eq!(left.zone(dock, 40.0, 500.0), (true, false));
        assert_eq!(left.zone(dock, 5.0, 500.0), (false, true));
        assert_eq!(left.zone(dock, 40.0, 100.0), (false, false));

        let right = PointerFilter {
            position: Position::Right,
            pill_left: 0.0,
            pill_right: 75.0,
            trigger_top: 70.0,
            ..left
        };
        assert_eq!(right.zone(dock, 40.0, 500.0), (true, false));
        assert_eq!(right.zone(dock, 77.0, 500.0), (false, true));
        assert_eq!(right.zone(dock, 20.0, 100.0), (false, false));

        let top = PointerFilter {
            position: Position::Top,
            pill_left: 596.0,
            pill_right: 1049.0,
            pill_top: 8.0,
            pill_bottom: 82.0,
            trigger_top: 12.0,
            dock_height: 82.0,
            ..base
        };
        assert_eq!(top.zone(dock, 800.0, 40.0), (true, false));
        assert_eq!(top.zone(dock, 800.0, 5.0), (false, true));
        assert_eq!(top.zone(dock, 100.0, 40.0), (false, false));
    }

    #[test]
    fn pointer_filter_emits_only_on_zone_change_unless_dragging_dock() {
        let dock = iced::window::Id::unique();
        let popup = iced::window::Id::unique();
        let idle = sample_filter(dock, popup, false);

        assert!(idle.should_emit_move(dock, None, (true, false)));
        assert!(!idle.should_emit_move(dock, Some((true, false)), (true, false)));
        assert!(idle.should_emit_move(dock, Some((true, false)), (false, false)));
        assert!(!idle.should_emit_move(popup, Some((false, false)), (false, false)));

        let dragging = sample_filter(dock, popup, true);
        assert!(dragging.should_emit_move(dock, Some((true, false)), (true, false)));
        assert!(!dragging.should_emit_move(popup, Some((false, false)), (false, false)));
    }
}
