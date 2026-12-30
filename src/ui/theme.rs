use super::widgets::alpha;
use iced::Color;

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
