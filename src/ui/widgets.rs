use crate::*;

pub(crate) fn popup_surface_color() -> Color {
    Color::from_rgb(0.105, 0.125, 0.155)
}

pub(crate) fn popup_inset_color() -> Color {
    Color::from_rgb(0.075, 0.09, 0.115)
}

pub(crate) fn popup_control_color() -> Color {
    Color::from_rgb(0.12, 0.145, 0.18)
}

pub(crate) fn popup_hover_color() -> Color {
    Color::from_rgb(0.15, 0.18, 0.23)
}

pub(crate) fn popup_selected_color() -> Color {
    Color::from_rgb(0.082, 0.220, 0.286)
}

pub(crate) fn popup_accent_color() -> Color {
    Color::from_rgb(0.031, 0.471, 0.651)
}

pub(crate) fn popup_accent_pressed_color() -> Color {
    Color::from_rgb(0.020, 0.365, 0.525)
}

pub(crate) fn popup_accent_border_color() -> Color {
    Color::from_rgb(0.333, 0.831, 0.949)
}

pub(crate) fn popup_border_color() -> Color {
    Color::from_rgb(0.24, 0.30, 0.37)
}

pub(crate) fn popup_text_color() -> Color {
    Color::from_rgb(0.89, 0.92, 0.96)
}

pub(crate) fn popup_muted_text_color() -> Color {
    Color::from_rgb(0.62, 0.69, 0.76)
}
pub(crate) fn picker_anchor_left(state: &PickerSpike) -> f32 {
    let surface_width = if state.surface_width > 0 {
        state.surface_width
    } else {
        u32::from(dock_input_width(state))
    } as f32;
    let pill_width = if state.pill_width > 0 {
        state.pill_width
    } else {
        u32::from(dock_input_width(state))
    } as f32;
    let pill_left = ((surface_width - pill_width) / 2.0).max(0.0);
    let icon_size = f32::from(state.config.dock.icon_size);
    let button_padding = f32::from(state.config.dock.padding);
    let grid_center = pill_left + 2.0 + 12.0 + button_padding + icon_size / 2.0;
    (grid_center - 180.0).clamp(0.0, (surface_width - 360.0).max(0.0))
}

pub(crate) fn color_picker_rect(state: &PickerSpike) -> (f32, f32) {
    let surface_height = geometry_surface_height(state) as f32;
    let popup_top = (surface_height
        - dock_height_from_config(&state.config.dock) as f32
        - f32::from(state.config.dock.inset_px)
        - 468.0)
        .max(0.0);
    let popup_left = picker_anchor_left(state);
    let anchor = state
        .color_picker
        .as_ref()
        .and_then(|picker| picker.anchor)
        .unwrap_or((popup_left + 180.0, popup_top + 230.0));
    let left = (anchor.0 - COLOR_PICKER_WIDTH / 2.0)
        .clamp(popup_left, popup_left + 360.0 - COLOR_PICKER_WIDTH);
    let top = (anchor.1 - COLOR_PICKER_HEIGHT - 8.0)
        .clamp(0.0, (surface_height - COLOR_PICKER_HEIGHT).max(0.0));
    (left, top)
}

pub(crate) fn application_button_style(
    theme: &iced::Theme,
    status: iced::widget::button::Status,
    focused: bool,
    opacity: f32,
) -> iced::widget::button::Style {
    let background = if focused {
        Some(Color::from_rgba(
            0.47,
            0.84,
            1.0,
            0.12 * opacity.clamp(0.0, 1.0),
        ))
    } else if matches!(
        status,
        iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed
    ) {
        Some(Color::from_rgba(
            1.0,
            1.0,
            1.0,
            0.08 * opacity.clamp(0.0, 1.0),
        ))
    } else {
        None
    };
    iced::widget::button::Style {
        text_color: alpha(theme.palette().text, opacity),
        background: background.map(iced::Background::Color),
        border: iced::Border {
            radius: 9.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub(crate) fn popup_button_style(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    let (background, border) = match status {
        iced::widget::button::Status::Hovered => (popup_hover_color(), popup_border_color()),
        iced::widget::button::Status::Pressed => {
            (popup_selected_color(), popup_accent_border_color())
        }
        iced::widget::button::Status::Disabled => (
            Color::from_rgb(0.14, 0.16, 0.19),
            Color::from_rgb(0.2, 0.23, 0.27),
        ),
        iced::widget::button::Status::Active => (popup_control_color(), popup_border_color()),
    };
    iced::widget::button::Style {
        text_color: popup_text_color(),
        background: Some(iced::Background::Color(background)),
        border: iced::Border {
            radius: 8.0.into(),
            width: 1.0,
            color: border,
        },
        ..Default::default()
    }
}

pub(crate) fn popup_destructive_button_style(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    let (background, border, text) = match status {
        iced::widget::button::Status::Hovered => (
            Color::from_rgb(0.28, 0.12, 0.15),
            Color::from_rgb(0.72, 0.32, 0.38),
            Color::from_rgb(1.0, 0.87, 0.88),
        ),
        iced::widget::button::Status::Pressed => (
            Color::from_rgb(0.36, 0.13, 0.17),
            Color::from_rgb(0.82, 0.38, 0.43),
            Color::WHITE,
        ),
        iced::widget::button::Status::Disabled => (
            popup_control_color(),
            popup_border_color(),
            popup_muted_text_color(),
        ),
        iced::widget::button::Status::Active => (
            popup_control_color(),
            popup_border_color(),
            popup_text_color(),
        ),
    };
    iced::widget::button::Style {
        text_color: text,
        background: Some(iced::Background::Color(background)),
        border: iced::Border {
            radius: 8.0.into(),
            width: 1.0,
            color: border,
        },
        ..Default::default()
    }
}

pub(crate) fn popup_app_row_style(selected: bool, hovered: bool) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: (selected || hovered).then_some(iced::Background::Color(if selected {
            popup_selected_color()
        } else {
            popup_hover_color()
        })),
        border: iced::Border {
            radius: 9.0.into(),
            width: if selected { 1.0 } else { 0.0 },
            color: popup_accent_border_color(),
        },
        ..Default::default()
    }
}

pub(crate) fn popup_app_select_button_style(
    _theme: &iced::Theme,
    _status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    iced::widget::button::Style {
        text_color: popup_text_color(),
        background: None,
        border: iced::Border::default(),
        ..Default::default()
    }
}

pub(crate) fn popup_ghost_button_style(
    _theme: &iced::Theme,
    status: iced::widget::button::Status,
) -> iced::widget::button::Style {
    iced::widget::button::Style {
        text_color: popup_muted_text_color(),
        background: (status == iced::widget::button::Status::Hovered
            || status == iced::widget::button::Status::Pressed)
            .then_some(iced::Background::Color(
                if status == iced::widget::button::Status::Pressed {
                    Color::from_rgba(0.30, 0.68, 0.82, 0.20)
                } else {
                    Color::from_rgba(0.30, 0.68, 0.82, 0.12)
                },
            )),
        border: iced::Border {
            radius: 7.0.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

pub(crate) fn popup_tab_style(
    active: bool,
) -> impl Fn(&iced::Theme, iced::widget::button::Status) -> iced::widget::button::Style {
    move |_theme, current_status| {
        if active {
            let background = if current_status == iced::widget::button::Status::Pressed {
                iced::Background::Color(popup_accent_pressed_color())
            } else {
                iced::Background::Color(popup_accent_color())
            };
            iced::widget::button::Style {
                text_color: Color::WHITE,
                background: Some(background),
                border: iced::Border {
                    radius: 8.0.into(),
                    width: 1.0,
                    color: Color::from_rgba(0.333, 0.831, 0.949, 0.38),
                },
                ..Default::default()
            }
        } else {
            let mut style = popup_button_style(_theme, current_status);
            style.background = Some(iced::Background::Color(
                if current_status == iced::widget::button::Status::Hovered {
                    popup_hover_color()
                } else {
                    Color::TRANSPARENT
                },
            ));
            style.border = iced::Border {
                radius: 8.0.into(),
                ..Default::default()
            };
            style
        }
    }
}

pub(crate) fn popup_tooltip_style(_theme: &iced::Theme) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(iced::Background::Color(popup_inset_color())),
        text_color: Some(popup_text_color()),
        border: iced::Border {
            radius: 7.0.into(),
            width: 1.0,
            color: popup_border_color(),
        },
        ..Default::default()
    }
}

pub(crate) fn popup_text_input_style(
    _theme: &iced::Theme,
    status: iced::widget::text_input::Status,
) -> iced::widget::text_input::Style {
    let focused = matches!(status, iced::widget::text_input::Status::Focused { .. });
    iced::widget::text_input::Style {
        background: iced::Background::Color(popup_control_color()),
        border: iced::Border {
            radius: 8.0.into(),
            width: if focused { 1.5 } else { 1.0 },
            color: if focused {
                popup_accent_border_color()
            } else {
                popup_border_color()
            },
        },
        icon: popup_muted_text_color(),
        placeholder: popup_muted_text_color(),
        value: popup_text_color(),
        selection: popup_accent_color(),
    }
}

pub(crate) fn popup_pick_list_style(
    _theme: &iced::Theme,
    status: iced::widget::pick_list::Status,
) -> iced::widget::pick_list::Style {
    let hovered = matches!(
        status,
        iced::widget::pick_list::Status::Hovered
            | iced::widget::pick_list::Status::Opened { is_hovered: true }
    );
    iced::widget::pick_list::Style {
        text_color: popup_text_color(),
        placeholder_color: popup_muted_text_color(),
        handle_color: popup_muted_text_color(),
        background: iced::Background::Color(if hovered {
            popup_hover_color()
        } else {
            popup_control_color()
        }),
        border: iced::Border {
            radius: 8.0.into(),
            width: 1.0,
            color: if hovered {
                popup_accent_border_color()
            } else {
                popup_border_color()
            },
        },
    }
}

pub(crate) fn popup_pick_list_menu_style(_theme: &iced::Theme) -> iced::overlay::menu::Style {
    iced::overlay::menu::Style {
        background: iced::Background::Color(popup_inset_color()),
        border: iced::Border {
            radius: 8.0.into(),
            width: 1.0,
            color: popup_border_color(),
        },
        text_color: popup_text_color(),
        selected_text_color: Color::WHITE,
        selected_background: iced::Background::Color(popup_accent_color()),
        shadow: iced::Shadow::default(),
    }
}

pub(crate) fn popup_scrollbar_style(
    theme: &iced::Theme,
    status: iced::widget::scrollable::Status,
) -> iced::widget::scrollable::Style {
    use iced::widget::scrollable::{Rail, Scroller};

    let emphasized = matches!(
        status,
        iced::widget::scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered: true,
            ..
        } | iced::widget::scrollable::Status::Dragged {
            is_vertical_scrollbar_dragged: true,
            ..
        }
    );
    let mut style = iced::widget::scrollable::default(theme, status);
    let scroller = Scroller {
        background: iced::Background::Color(if emphasized {
            popup_accent_border_color()
        } else {
            popup_muted_text_color()
        }),
        border: iced::Border {
            radius: 999.0.into(),
            width: 0.0,
            color: Color::TRANSPARENT,
        },
    };
    let rail = Rail {
        background: None,
        border: iced::Border::default(),
        scroller,
    };
    style.vertical_rail = rail;
    style.horizontal_rail = rail;
    style
}

pub(crate) fn popup_scrollbar() -> iced::widget::scrollable::Scrollbar {
    iced::widget::scrollable::Scrollbar::new()
        .width(6.0)
        .scroller_width(5.0)
        .margin(1.0)
}

pub(crate) fn drag_is_active(state: &PickerSpike) -> bool {
    state.drag_source.is_some()
        && state
            .pointer_position
            .zip(state.drag_start)
            .is_some_and(|((x, y), (sx, sy))| (x - sx).hypot(y - sy) >= 8.0)
}

pub(crate) fn drag_ghost_view(state: &PickerSpike) -> Option<Element<'_, Message>> {
    let source = state.drag_source.as_ref()?;
    if !drag_is_active(state) {
        return None;
    }
    let (x, y) = state.pointer_position?;
    let desktop_file = match source {
        DragSource::Pin(desktop_file) => Some(desktop_file),
        DragSource::Running { desktop_file, .. } => desktop_file.as_ref(),
    };
    let app = desktop_file
        .and_then(|desktop_file| {
            state
                .applications
                .iter()
                .find(|app| app.desktop_file == *desktop_file)
        })
        .or_else(|| match source {
            DragSource::Running { window_id, .. } => state
                .niri_state
                .windows
                .iter()
                .find(|window| window.id.0 == *window_id)
                .and_then(|window| window.app_id.as_deref())
                .and_then(|app_id| {
                    state
                        .applications
                        .iter()
                        .find(|app| app.matches_app_id(app_id))
                }),
            DragSource::Pin(_) => None,
        });
    let icon_path = app
        .and_then(app_icon_path)
        .or_else(|| match source {
            DragSource::Running { window_id, .. } => state
                .niri_state
                .windows
                .iter()
                .find(|window| window.id.0 == *window_id)
                .and_then(|window| window.app_id.as_deref())
                .and_then(resolve_icon),
            DragSource::Pin(_) => None,
        })
        .or_else(|| resolve_icon("application-x-executable"));
    let icon: Element<'_, Message> = icon_path
        .as_ref()
        .map(|path| icon_element(path, 34.0, 0.78))
        .unwrap_or_else(|| {
            text(app.map(|app| app.name.as_str()).unwrap_or("App"))
                .size(12)
                .into()
        });
    let card = container(icon)
        .width(Length::Fixed(50.0))
        .height(Length::Fixed(50.0))
        .padding(8)
        .style(|_theme: &iced::Theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(Color::from_rgba(
                0.035, 0.07, 0.12, 0.86,
            ))),
            border: iced::Border {
                radius: 14.0.into(),
                width: 1.0,
                color: Color::from_rgba(0.47, 0.84, 1.0, 0.72),
            },
            ..Default::default()
        });
    let left = (x - 25.0).clamp(0.0, (state.surface_width as f32 - 50.0).max(0.0));
    let top = (y - 25.0).clamp(0.0, (state.surface_height as f32 - 50.0).max(0.0));
    Some(
        container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Start)
            .align_y(Alignment::Start)
            .padding(Padding {
                left,
                top,
                ..Padding::ZERO
            })
            .into(),
    )
}

pub(crate) fn alpha(color: Color, opacity: f32) -> Color {
    Color::from_rgba(color.r, color.g, color.b, color.a * opacity.clamp(0.0, 1.0))
}

pub(crate) fn config_color(value: &str) -> Color {
    let Some(hex) = value.strip_prefix('#') else {
        return Color::BLACK;
    };
    let read = |start: usize| u8::from_str_radix(hex.get(start..start + 2)?, 16).ok();
    let Some((red, green, blue)) = read(0)
        .zip(read(2))
        .zip(read(4))
        .map(|((r, g), b)| (r, g, b))
    else {
        return Color::BLACK;
    };
    let opacity = if hex.len() == 8 {
        read(6).unwrap_or(255) as f32 / 255.0
    } else {
        1.0
    };
    Color::from_rgba(
        red as f32 / 255.0,
        green as f32 / 255.0,
        blue as f32 / 255.0,
        opacity,
    )
}

pub(crate) fn indicator_metrics(
    style: config::IndicatorStyle,
    icon_size: f32,
    focused: bool,
) -> (f32, f32, f32) {
    match style {
        config::IndicatorStyle::Dot => (
            if focused { 6.0 } else { 5.0 },
            if focused { 6.0 } else { 5.0 },
            99.0,
        ),
        config::IndicatorStyle::Pill => (if focused { 13.0 } else { 8.0 }, 3.0, 99.0),
        config::IndicatorStyle::Bordered => (icon_size, 3.0, 0.0),
    }
}

pub(crate) fn visibility_visuals(state: &PickerSpike) -> (f32, f32, f32) {
    let progress = state.visibility_progress.clamp(0.0, 1.0);
    match state.config.behavior.animation_style {
        config::AnimationStyle::Fade => (progress, 1.0, 0.0),
        config::AnimationStyle::Slide => (1.0, 1.0, 1.0 - progress),
        config::AnimationStyle::FadeSlide => (progress, 1.0, 1.0 - progress),
        config::AnimationStyle::ScaleFade => (progress, 0.82 + 0.18 * progress, 0.0),
    }
}

pub(crate) fn pin_matches_app_id(
    pin: &PinnedApplicationConfig,
    app: Option<&DesktopApp>,
    app_id: &str,
) -> bool {
    pin.match_app_ids
        .iter()
        .any(|known| known.eq_ignore_ascii_case(app_id))
        || app.is_some_and(|app| app.matches_app_id(app_id))
        || app_id.eq_ignore_ascii_case(&pin.desktop_file)
        || pin
            .desktop_file
            .strip_suffix(".desktop")
            .is_some_and(|stem| app_id.eq_ignore_ascii_case(stem))
}

pub(crate) fn persist_settings(state: &PickerSpike) {
    if let Err(error) = config::save_user_config(&state.config) {
        eprintln!("could not save config: {error}");
    }
}

pub(crate) fn hover_scale(state: &PickerSpike, item: &str) -> f32 {
    if let Some(animation) = state.hover_animations.get(item) {
        animation.interpolate_with(|scale| scale, Instant::now())
    } else if state.hovered_item.as_deref() == Some(item) {
        f32::from(state.config.dock.hover_scale_percent) / 100.0
    } else {
        1.0
    }
}

pub(crate) fn dock_hover_easing(progress: f32) -> f32 {
    // Match src/app/rendering.rs: cubic-bezier(0.2, 0.8, 0.2, 1).
    // CSS defines this curve in x/time space, so solve for its parameter first.
    let progress = progress.clamp(0.0, 1.0);
    let (x1, y1, x2, y2) = (0.2_f32, 0.8_f32, 0.2_f32, 1.0_f32);
    let mut low = 0.0;
    let mut high = 1.0;
    for _ in 0..12 {
        let t = (low + high) * 0.5;
        let inverse = 1.0 - t;
        let x = 3.0 * inverse * inverse * t * x1 + 3.0 * inverse * t * t * x2 + t * t * t;
        if x < progress {
            low = t;
        } else {
            high = t;
        }
    }
    let t = (low + high) * 0.5;
    let inverse = 1.0 - t;
    3.0 * inverse * inverse * t * y1 + 3.0 * inverse * t * t * y2 + t * t * t
}

pub(crate) fn set_hover_target(state: &mut PickerSpike, target: Option<String>, now: Instant) {
    if state.hovered_item == target {
        return;
    }
    let duration = Duration::from_millis(u64::from(state.config.dock.hover_animation_ms));
    let old_scale = state
        .hovered_item
        .as_deref()
        .map(|item| (item.to_owned(), hover_scale(state, item)));
    let old = state.hovered_item.take();
    let scale_target = f32::from(state.config.dock.hover_scale_percent) / 100.0;
    if let Some(item) = old {
        let from = old_scale.map(|(_, scale)| scale).unwrap_or(1.0);
        state.hover_animations.remove(&item);
        if duration.is_zero() || (from - 1.0).abs() < f32::EPSILON {
            state.hover_animations.remove(&item);
        } else {
            state
                .hover_animations
                .insert(item, hover_animation(from, 1.0, duration, now));
        }
    }
    if let Some(item) = target {
        let from = hover_scale(state, &item);
        state.hover_animations.remove(&item);
        state.hovered_item = Some(item.clone());
        if duration.is_zero() || (from - scale_target).abs() < f32::EPSILON {
            state.hover_animations.remove(&item);
        } else {
            state
                .hover_animations
                .insert(item, hover_animation(from, scale_target, duration, now));
        }
    }
}

fn hover_animation(
    from: f32,
    to: f32,
    duration: Duration,
    now: Instant,
) -> iced::animation::Animation<f32> {
    iced::animation::Animation::new(from)
        .duration(duration)
        .easing(iced::animation::Easing::Custom(dock_hover_easing))
        .go(to, now)
}
