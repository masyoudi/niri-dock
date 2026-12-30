use super::widgets::{
    popup_border_color, popup_button_style, popup_destructive_button_style, popup_surface_color,
};
use crate::*;
use iced::widget::{button, column, container, text};

pub(super) fn context_menu_view(state: &PickerSpike) -> Element<'_, Message> {
    let (title, actions): (String, Element<'_, Message>) = match state.context_target.as_ref() {
        Some(ContextTarget::Pin(desktop_file)) => {
            let name = state
                .dock_derived
                .apps_by_desktop_file
                .get(desktop_file.as_str())
                .and_then(|&app_index| state.applications.get(app_index))
                .map(|app| app.name.as_str())
                .unwrap_or(desktop_file)
                .to_owned();
            let actions = column![
                context_action_button(
                    "New window",
                    Message::LaunchNewWindow(desktop_file.clone()),
                    false,
                ),
                context_action_button("Unpin", Message::TogglePin(desktop_file.clone()), false,),
            ]
            .spacing(4)
            .into();
            (name, actions)
        }
        Some(ContextTarget::Window { id, desktop_file }) => {
            let app = desktop_file.as_ref().and_then(|desktop_file| {
                state
                    .dock_derived
                    .apps_by_desktop_file
                    .get(desktop_file.as_str())
                    .and_then(|&app_index| state.applications.get(app_index))
            });
            let title = app
                .map(|app| app.name.clone())
                .unwrap_or_else(|| desktop_file.clone().unwrap_or_else(|| "Window".to_owned()));
            let mut actions = column![].spacing(4);
            if let Some(desktop_file) = desktop_file {
                actions = actions.push(context_action_button(
                    "New window",
                    Message::LaunchNewWindow(desktop_file.clone()),
                    false,
                ));
            }
            actions = actions.push(context_action_button(
                "Close window",
                Message::CloseWindow(*id),
                true,
            ));
            (title, actions.into())
        }
        None => (String::new(), column![].into()),
    };
    popup_frame(
        container(
            column![
                container(text(title).size(15))
                    .width(Length::Fill)
                    .align_x(Alignment::Center),
                actions
            ]
            .spacing(8),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(14),
        280.0,
        140.0,
    )
}

fn context_action_button(
    label: &'static str,
    message: Message,
    destructive: bool,
) -> Element<'static, Message> {
    let label = container(text(label).size(13))
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::Center);
    let button = button(label)
        .width(Length::Fill)
        .height(Length::Fixed(38.0))
        .padding([6, 10]);
    if destructive {
        button
            .style(popup_destructive_button_style)
            .on_press(message)
            .into()
    } else {
        button.style(popup_button_style).on_press(message).into()
    }
}

pub(super) fn popup_frame<'a>(
    content: impl Into<Element<'a, Message>>,
    width: f32,
    height: f32,
) -> Element<'a, Message> {
    container(content)
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .style(|theme: &iced::Theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(popup_surface_color())),
            text_color: Some(theme.palette().text),
            border: iced::Border {
                radius: 16.0.into(),
                width: 1.0,
                color: popup_border_color(),
            },
            ..Default::default()
        })
        .into()
}

pub(crate) fn context_popup_rect(state: &PickerSpike) -> (f32, f32, f32, f32) {
    let width = 280.0;
    let height = 140.0;
    let surface_width = state.surface_width as f32;
    let surface_height = popup_geometry_height(state) as f32;
    let dock_top = surface_height
        - dock_height_from_config(&state.config.dock) as f32
        - f32::from(state.config.dock.inset_px);
    let fallback_anchor = (picker_anchor_left(state) + 180.0, dock_top);
    let (anchor_x, _) = state.context_anchor.unwrap_or(fallback_anchor);
    anchored_popup_rect(
        surface_width,
        surface_height,
        anchor_x,
        dock_top,
        width,
        height,
        5.0,
    )
}

fn anchored_popup_rect(
    surface_width: f32,
    surface_height: f32,
    anchor_x: f32,
    anchor_y: f32,
    width: f32,
    height: f32,
    gap: f32,
) -> (f32, f32, f32, f32) {
    let left = (anchor_x - width / 2.0).clamp(0.0, (surface_width - width).max(0.0));
    let top = (anchor_y - height - gap).clamp(0.0, (surface_height - height).max(0.0));
    (left, top, width, height)
}

pub(crate) fn context_item_anchor(state: &PickerSpike, target: &ContextTarget) -> (f32, f32) {
    let surface_width = state.surface_width as f32;
    let dock_left = (surface_width - state.pill_width as f32).max(0.0) / 2.0;
    let dock_top = popup_geometry_height(state) as f32
        - state.pill_height as f32
        - f32::from(state.config.dock.inset_px);
    let icon_size = f32::from(state.config.dock.icon_size);
    let padding = f32::from(state.config.dock.padding);
    let spacing = f32::from(state.config.dock.spacing);
    let item_width = icon_size + padding * 2.0;
    let apps_width = icon_size + padding * 2.0;
    let x = match target {
        ContextTarget::Pin(desktop_file) => state
            .config
            .pinned
            .iter()
            .position(|pin| pin.desktop_file == *desktop_file)
            .map(|index| {
                let first_pin_left = dock_left + 14.0 + apps_width + spacing;
                first_pin_left + index as f32 * (item_width + spacing) + item_width / 2.0
                    - state.dock_scroll_offset
            }),
        ContextTarget::Window { id, .. } => {
            let running = crate::unpinned_running_window_indices(state);
            running
                .iter()
                .position(|&window_index| {
                    state
                        .niri_state
                        .windows
                        .get(window_index)
                        .is_some_and(|window| window.id.0 == *id)
                })
                .map(|index| {
                    let running_left = dock_left
                        + 14.0
                        + apps_width
                        + state.config.pinned.len() as f32 * (item_width + spacing)
                        + spacing * 2.0
                        + 1.0;
                    running_left + index as f32 * (item_width + spacing) + item_width / 2.0
                        - state.dock_scroll_offset
                })
        }
    };
    let fallback_x = state
        .pointer_position
        .map(|(x, _)| x)
        .unwrap_or(dock_left + state.pill_width as f32 / 2.0);
    let x = x.unwrap_or(fallback_x).clamp(0.0, surface_width);
    (x, dock_top)
}

#[cfg(test)]
mod tests {
    use super::anchored_popup_rect;

    #[test]
    fn popup_rect_stays_inside_surface_and_above_its_anchor() {
        assert_eq!(
            anchored_popup_rect(800.0, 600.0, 400.0, 500.0, 280.0, 140.0, 5.0),
            (260.0, 355.0, 280.0, 140.0)
        );
        assert_eq!(
            anchored_popup_rect(800.0, 600.0, 10.0, 20.0, 280.0, 140.0, 5.0),
            (0.0, 0.0, 280.0, 140.0)
        );
        assert_eq!(
            anchored_popup_rect(200.0, 80.0, 100.0, 40.0, 280.0, 140.0, 5.0),
            (0.0, 0.0, 280.0, 140.0)
        );
    }
}
