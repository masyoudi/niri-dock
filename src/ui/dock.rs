use super::color_picker::color_picker_view;
use super::picker::picker_view;
use super::popups::{context_menu_view, context_popup_rect};
use super::theme::*;
use super::widgets::*;
use crate::*;
use iced::Radians;
use iced::widget::{button, column, container, row, scrollable, stack, text};
use std::sync::OnceLock;

static APPS_GRID_ICON: OnceLock<iced::widget::svg::Handle> = OnceLock::new();

fn apps_grid_icon() -> iced::widget::svg::Handle {
    APPS_GRID_ICON
        .get_or_init(|| {
            iced::widget::svg::Handle::from_memory(include_bytes!("../../assets/apps-grid.svg"))
        })
        .clone()
}

const SCROLLBAR_COLOR: Color = Color::from_rgb(0.39, 0.45, 0.53);
const SCROLLBAR_HOVER_COLOR: Color = Color::from_rgb(0.35, 0.67, 0.88);
const SCROLLBAR_BAND: f32 = 8.0;
const SCROLLBAR_MARGIN: f32 = 1.0;
const SCROLLBAR_WIDTH: f32 = SCROLLBAR_BAND - 2.0 * SCROLLBAR_MARGIN;
const SCROLLBAR_THICKNESS: f32 = 5.0;

fn dock_scrollbar_style(
    theme: &iced::Theme,
    status: scrollable::Status,
    vertical: bool,
) -> scrollable::Style {
    use scrollable::{Rail, Scroller};

    let emphasized = match status {
        scrollable::Status::Hovered {
            is_horizontal_scrollbar_hovered,
            is_vertical_scrollbar_hovered,
            ..
        } => {
            if vertical {
                is_vertical_scrollbar_hovered
            } else {
                is_horizontal_scrollbar_hovered
            }
        }
        scrollable::Status::Dragged {
            is_horizontal_scrollbar_dragged,
            is_vertical_scrollbar_dragged,
            ..
        } => {
            if vertical {
                is_vertical_scrollbar_dragged
            } else {
                is_horizontal_scrollbar_dragged
            }
        }
        _ => false,
    };
    let mut style = scrollable::default(theme, status);
    let scroller = Scroller {
        background: iced::Background::Color(if emphasized {
            SCROLLBAR_HOVER_COLOR
        } else {
            SCROLLBAR_COLOR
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
    if vertical {
        style.vertical_rail = rail;
    } else {
        style.horizontal_rail = rail;
    }
    style
}

fn dock_item_content<'a>(
    position: config::Position,
    item: Element<'a, Message>,
    indicator: Element<'a, Message>,
) -> Element<'a, Message> {
    match position {
        config::Position::Bottom => column![item, indicator]
            .align_x(Alignment::Center)
            .spacing(INDICATOR_GAP)
            .into(),
        config::Position::Top => column![indicator, item]
            .align_x(Alignment::Center)
            .spacing(INDICATOR_GAP)
            .into(),
        config::Position::Left => row![indicator, item]
            .align_y(Alignment::Center)
            .spacing(INDICATOR_GAP)
            .into(),
        config::Position::Right => row![item, indicator]
            .align_y(Alignment::Center)
            .spacing(INDICATOR_GAP)
            .into(),
    }
}

pub(crate) fn view(state: &PickerSpike) -> Element<'_, Message> {
    if !state.dock_visible
        && !state.niri_state.overview_open
        && (!state.applications_loaded || state.warmup_ready || !state.auto_hide)
    {
        let hidden_surface = container(text("")).width(Length::Fill).height(Length::Fill);
        return iced::widget::sensor::Sensor::new(hidden_surface)
            .on_resize(|size| Message::SurfaceMeasured {
                width: size.width.floor() as u32,
                height: size.height.floor() as u32,
            })
            .into();
    }

    let icon_size = f32::from(state.config.dock.icon_size);
    let position = state.config.dock.position;
    let vertical = dock_is_vertical(position);
    // Draw the full dock once invisibly at startup so lazy SVG/image
    // initialization does not stall the first show animation.
    let warming =
        state.auto_hide && !state.dock_visible && state.applications_loaded && !state.warmup_ready;
    let (mut visual_alpha, mut slide_progress) = visibility_visuals(state);
    if warming {
        visual_alpha = 0.0;
        slide_progress = 0.0;
    }
    let now = Instant::now();
    let apps_icon_size = (icon_size * 2.0 / 3.0).max(16.0);
    let apps_hover_scale = hover_scale(state, DockHoverItem::AppsGrid, now);
    let apps_icon: Element<'_, Message> = iced::widget::svg(apps_grid_icon())
        .opacity(visual_alpha)
        .width(Length::Fixed(apps_icon_size))
        .height(Length::Fixed(apps_icon_size))
        .into();
    let apps_icon = iced::widget::Float::new(apps_icon).scale(apps_hover_scale);
    let apps_icon_box = container(apps_icon)
        .width(Length::Fixed(icon_size))
        .height(Length::Fixed(icon_size))
        .align_x(Alignment::Center)
        .align_y(Alignment::Center);
    let apps_indicator_space = if vertical {
        container(text(""))
            .width(Length::Fixed(3.0))
            .height(Length::Fixed(icon_size))
    } else {
        container(text(""))
            .width(Length::Fixed(icon_size))
            .height(Length::Fixed(3.0))
    };
    let apps_content =
        dock_item_content(position, apps_icon_box.into(), apps_indicator_space.into());
    let apps_button = iced::widget::mouse_area(
        button(apps_content)
            .padding(f32::from(state.config.dock.padding))
            .style(move |theme, status| {
                application_button_style(theme, status, false, visual_alpha)
            })
            .on_press(Message::TogglePicker),
    )
    .on_enter(Message::DockItemHovered(DockHoverItem::AppsGrid))
    .on_exit(Message::DockItemHoverLeft);
    let spacing = f32::from(state.config.dock.spacing);
    let button_padding = f32::from(state.config.dock.padding);
    let separator_extent = icon_size + button_padding * 2.0 + 6.0;
    let insertion_preview = || {
        let (width, height) = if vertical {
            (separator_extent, 3.0)
        } else {
            (3.0, separator_extent)
        };
        container(text(""))
            .width(Length::Fixed(width))
            .height(Length::Fixed(height))
            .style(|_theme: &iced::Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(Color::from_rgb(0.47, 0.84, 1.0))),
                border: iced::Border {
                    radius: 2.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            })
    };
    let mut pinned: Vec<Element<'_, Message>> = vec![apps_button.into()];
    for (index, pin) in state.config.pinned.iter().enumerate() {
        if state.drag_target == Some(index) {
            pinned.push(insertion_preview().into());
        }
        let app = state
            .dock_derived
            .apps_by_desktop_file
            .get(pin.desktop_file.as_str())
            .and_then(|&app_index| state.applications.get(app_index));
        let name = app
            .map(|app| app.name.as_str())
            .unwrap_or(&pin.desktop_file);
        let icon_path = match app.and_then(app_icon_path) {
            Some(path) => Some(path),
            None => fallback_icon_path(),
        };
        let dragged = drag_is_active(state)
            && matches!(state.drag_source.as_ref(), Some(DragSource::Pin(source)) if source == &pin.desktop_file);
        let launching = state.is_launching(&pin.desktop_file);
        let item_alpha = visual_alpha
            * if dragged {
                0.34
            } else if launching {
                0.55
            } else {
                1.0
            };
        let hover_key = DockHoverItem::Pin(index);
        let hover_multiplier = hover_scale(state, hover_key, now);
        let item: Element<'_, Message> = icon_path
            .map(|path| icon_element(path, icon_size, item_alpha))
            .unwrap_or_else(|| {
                text(name)
                    .size(12)
                    .style(move |theme: &iced::Theme| iced::widget::text::Style {
                        color: Some(alpha(theme.palette().text, item_alpha)),
                    })
                    .into()
            });
        let item: Element<'_, Message> = iced::widget::Float::new(item)
            .scale(hover_multiplier)
            .into();
        let item = container(item)
            .width(Length::Fixed(icon_size))
            .height(Length::Fixed(icon_size))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center);
        let item: Element<'_, Message> = if launching {
            let launching_mark = container(text("…").size(16).style(move |theme: &iced::Theme| {
                iced::widget::text::Style {
                    color: Some(alpha(theme.palette().text, item_alpha)),
                }
            }))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center);
            stack![item, launching_mark]
                .width(Length::Fixed(icon_size))
                .height(Length::Fixed(icon_size))
                .into()
        } else {
            item.into()
        };
        let pin_window = crate::matching_window_for_pin(state, &pin.desktop_file);
        let pin_window_id = pin_window.map(|window| window.id.0);
        let running = pin_window.is_some();
        let focused = pin_window.is_some_and(|window| window.is_focused);
        let (indicator_width, indicator_height, indicator_radius) = indicator_metrics(
            state.config.dock.indicator_style,
            icon_size,
            focused,
            vertical,
        );
        let indicator = container(text(""))
            .width(Length::Fixed(indicator_width))
            .height(Length::Fixed(indicator_height))
            .style(move |_theme: &iced::Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(if focused {
                    alpha(Color::from_rgb(0.47, 0.84, 1.0), item_alpha)
                } else if running {
                    alpha(Color::from_rgba(1.0, 1.0, 1.0, 0.48), item_alpha)
                } else {
                    Color::TRANSPARENT
                })),
                border: iced::Border {
                    radius: indicator_radius.into(),
                    ..Default::default()
                },
                ..Default::default()
            });
        let indicator: Element<'_, Message> = indicator.into();
        let content = dock_item_content(position, item, indicator);
        let mut pin_area = iced::widget::mouse_area(button(content).padding(button_padding).style(
            move |theme, status| application_button_style(theme, status, focused, item_alpha),
        ))
        .on_press(Message::BeginDrag(DragSource::Pin(
            pin.desktop_file.clone(),
        )))
        .on_enter(Message::DockItemHovered(hover_key))
        .on_exit(Message::DockItemHoverLeft)
        .on_right_press(Message::ShowPinMenu(pin.desktop_file.clone()));
        if let Some(window_id) = pin_window_id {
            pin_area = pin_area.on_middle_press(Message::CloseWindow(window_id));
        }
        pinned.push(pin_area.into());
    }
    if state.drag_target == Some(state.config.pinned.len()) {
        pinned.push(insertion_preview().into());
    }
    let has_running_windows = !state.dock_derived.unpinned_window_indices.is_empty();
    let mut running: Vec<Element<'_, Message>> = Vec::new();
    for &window_index in &state.dock_derived.unpinned_window_indices {
        let Some(window) = state.niri_state.windows.get(window_index) else {
            continue;
        };
        let app = state
            .dock_derived
            .window_app_indices
            .get(window_index)
            .copied()
            .flatten()
            .and_then(|app_index| state.applications.get(app_index));
        let name = app
            .map(|app| app.name.as_str())
            .or(window.app_id.as_deref())
            .unwrap_or("App");
        let resolved_fallback;
        let icon_path = match app.and_then(app_icon_path) {
            Some(path) => Some(path),
            None => {
                resolved_fallback = window.app_id.as_deref().and_then(resolve_icon);
                match resolved_fallback.as_deref() {
                    Some(path) => Some(path),
                    None => fallback_icon_path(),
                }
            }
        };
        let hover_key = DockHoverItem::Window(window.id.0);
        let hover_multiplier = hover_scale(state, hover_key, now);
        let dragged = drag_is_active(state)
            && matches!(state.drag_source.as_ref(), Some(DragSource::Running { window_id, .. }) if *window_id == window.id.0);
        let item_alpha = visual_alpha * if dragged { 0.34 } else { 1.0 };
        let item: Element<'_, Message> = icon_path
            .map(|path| icon_element(path, icon_size, item_alpha))
            .unwrap_or_else(|| {
                text(name)
                    .size(12)
                    .style(move |theme: &iced::Theme| iced::widget::text::Style {
                        color: Some(alpha(theme.palette().text, item_alpha)),
                    })
                    .into()
            });
        let item: Element<'_, Message> = iced::widget::Float::new(item)
            .scale(hover_multiplier)
            .into();
        let item = container(item)
            .width(Length::Fixed(icon_size))
            .height(Length::Fixed(icon_size))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center);
        let (indicator_width, indicator_height, indicator_radius) = indicator_metrics(
            state.config.dock.indicator_style,
            icon_size,
            window.is_focused,
            vertical,
        );
        let indicator = container(text(""))
            .width(Length::Fixed(indicator_width))
            .height(Length::Fixed(indicator_height))
            .style(move |_theme: &iced::Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(if window.is_focused {
                    alpha(Color::from_rgb(0.47, 0.84, 1.0), item_alpha)
                } else {
                    alpha(Color::from_rgba(1.0, 1.0, 1.0, 0.48), item_alpha)
                })),
                border: iced::Border {
                    radius: indicator_radius.into(),
                    ..Default::default()
                },
                ..Default::default()
            });
        let desktop_file = app.map(|app| app.desktop_file.clone());
        let indicator: Element<'_, Message> = indicator.into();
        let item: Element<'_, Message> = item.into();
        let content = dock_item_content(position, item, indicator);
        running.push(
            iced::widget::mouse_area(button(content).padding(button_padding).style(
                move |theme, status| {
                    application_button_style(theme, status, window.is_focused, item_alpha)
                },
            ))
            .on_press(Message::BeginDrag(DragSource::Running {
                desktop_file: desktop_file.clone(),
                window_id: window.id.0,
            }))
            .on_enter(Message::DockItemHovered(hover_key))
            .on_exit(Message::DockItemHoverLeft)
            .on_right_press(Message::ShowWindowMenu {
                id: window.id.0,
                desktop_file,
            })
            .on_middle_press(Message::CloseWindow(window.id.0))
            .into(),
        );
    }
    let pinned_bar: Element<'_, Message> = if vertical {
        column(pinned)
            .align_x(Alignment::Center)
            .spacing(spacing)
            .into()
    } else {
        row(pinned)
            .align_y(Alignment::Center)
            .spacing(spacing)
            .into()
    };
    let running_bar: Element<'_, Message> = if vertical {
        column(running)
            .align_x(Alignment::Center)
            .spacing(spacing)
            .into()
    } else {
        row(running)
            .align_y(Alignment::Center)
            .spacing(spacing)
            .into()
    };
    let items: Element<'_, Message> = if has_running_windows {
        let (separator_width, separator_height) = if vertical {
            (separator_extent, 1.0)
        } else {
            (1.0, separator_extent)
        };
        let separator: Element<'_, Message> = container(text(""))
            .width(Length::Fixed(separator_width))
            .height(Length::Fixed(separator_height))
            .style(|_theme: &iced::Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(Color::from_rgba(
                    0.76, 0.80, 0.88, 0.36,
                ))),
                ..Default::default()
            })
            .into();
        if vertical {
            column![pinned_bar, separator, running_bar]
                .align_x(Alignment::Center)
                .spacing(spacing)
                .into()
        } else {
            row![pinned_bar, separator, running_bar]
                .align_y(Alignment::Center)
                .spacing(spacing)
                .into()
        }
    } else {
        pinned_bar
    };
    let items = container(items).padding(if vertical {
        Padding {
            left: ITEMS_PADDING,
            right: ITEMS_PADDING,
            ..Padding::ZERO
        }
    } else {
        Padding {
            top: ITEMS_PADDING,
            bottom: ITEMS_PADDING,
            ..Padding::ZERO
        }
    });
    let custom_scrollbar = state.config.dock.scrollbar == config::ScrollbarMode::Automatic
        && matches!(position, config::Position::Left | config::Position::Top);
    let scrollbar =
        if custom_scrollbar || state.config.dock.scrollbar == config::ScrollbarMode::Hidden {
            scrollable::Scrollbar::hidden()
        } else {
            scrollable::Scrollbar::new()
                .width(SCROLLBAR_WIDTH)
                .scroller_width(SCROLLBAR_THICKNESS)
                .margin(SCROLLBAR_MARGIN)
        };
    let scroll_length =
        f32::from(dock_input_width(state).saturating_sub(crate::layout::PILL_LENGTH_CHROME as u16));
    let scrollable_content: Element<'_, Message> = if vertical {
        scrollable(items)
            .direction(scrollable::Direction::Vertical(scrollbar))
            .id("dock-scroll")
            .on_scroll(|viewport| Message::DockScrollChanged(viewport.absolute_offset().y))
            .style(|theme, status| dock_scrollbar_style(theme, status, true))
            .height(Length::Fixed(scroll_length))
            .width(if custom_scrollbar {
                Length::Fill
            } else {
                Length::Shrink
            })
            .into()
    } else {
        scrollable(items)
            .direction(scrollable::Direction::Horizontal(scrollbar))
            .id("dock-scroll")
            .on_scroll(|viewport| Message::DockScrollChanged(viewport.absolute_offset().x))
            .style(|theme, status| dock_scrollbar_style(theme, status, false))
            .width(Length::Fixed(scroll_length))
            .height(if custom_scrollbar {
                Length::Fill
            } else {
                Length::Shrink
            })
            .into()
    };
    let pill_contents: Element<'_, Message> = if custom_scrollbar {
        let cross = dock_scroll_cross_length(state);
        let overlay = iced::widget::canvas(DockScrollbar {
            vertical,
            offset: state.dock_scroll_offset,
            viewport: scroll_length,
            content: dock_row_width(state) as f32,
        })
        .width(Length::Fill)
        .height(Length::Fill);
        if vertical {
            stack![scrollable_content, overlay]
                .width(Length::Fixed(cross))
                .height(Length::Fixed(scroll_length))
                .into()
        } else {
            stack![scrollable_content, overlay]
                .width(Length::Fixed(scroll_length))
                .height(Length::Fixed(cross))
                .into()
        }
    } else {
        scrollable_content
    };
    let padded_pill_contents = container(pill_contents).padding(if vertical {
        Padding {
            top: PILL_INNER_PADDING,
            bottom: PILL_INNER_PADDING,
            ..Padding::ZERO
        }
    } else {
        Padding {
            left: PILL_INNER_PADDING,
            right: PILL_INNER_PADDING,
            ..Padding::ZERO
        }
    });
    let dock_config = &state.config.dock;
    let background_alpha = f32::from(dock_config.opacity_percent) / 100.0 * visual_alpha;
    let background_start = alpha(state.dock_background_color, background_alpha);
    let background_end = alpha(state.dock_background_end_color, background_alpha);
    let dock_background = match dock_config.background_mode {
        config::BackgroundMode::Solid => iced::Background::Color(background_start),
        config::BackgroundMode::LinearGradient => iced::Background::from(
            iced::gradient::Linear::new(Radians(
                f32::from(dock_config.background_angle_deg).to_radians(),
            ))
            .add_stop(0.0, background_start)
            .add_stop(1.0, background_end),
        ),
    };
    let border_color = alpha(state.dock_border_color, visual_alpha);
    let border_width = f32::from(dock_config.border_width);
    let use_native_border =
        dock_config.border_style == config::BorderStyle::Solid || border_width <= 0.0;
    let pill = container(padded_pill_contents)
        .style(move |theme: &iced::Theme| iced::widget::container::Style {
            background: Some(dock_background),
            text_color: Some(alpha(theme.palette().text, visual_alpha)),
            border: iced::Border {
                radius: f32::from(dock_config.corner_radius).into(),
                width: if use_native_border { border_width } else { 0.0 },
                color: border_color,
            },
            ..Default::default()
        })
        .padding(PILL_OUTER_PADDING)
        .width(Length::Shrink);
    let bordered_pill: Element<'_, Message> = if use_native_border {
        pill.into()
    } else {
        stack![
            pill,
            iced::widget::canvas(PillBorderCanvas {
                style: dock_config.border_style,
                width: border_width,
                color: border_color,
                radius: f32::from(dock_config.corner_radius),
            })
            .width(Length::Fill)
            .height(Length::Fill)
        ]
        .into()
    };
    let measured_pill =
        iced::widget::sensor::Sensor::new(bordered_pill).on_resize(|size| Message::PillMeasured {
            width: size.width.ceil() as u32,
            height: size.height.ceil() as u32,
        });
    let dock_inset = f32::from(state.config.dock.inset_px);
    let slide_sign = match position {
        config::Position::Top | config::Position::Left => -1.0,
        _ => 1.0,
    };
    let slide_offset = dock_geometry_height(state) as f32 * slide_progress * slide_sign;
    let sliding_pill = iced::widget::Float::new(measured_pill).translate(move |_, _| {
        if vertical {
            iced::Vector::new(slide_offset, 0.0)
        } else {
            iced::Vector::new(0.0, slide_offset)
        }
    });
    let right_docked = position == config::Position::Right;
    let (align_x, align_y, inset_padding) = if vertical {
        (
            if right_docked {
                Alignment::End
            } else {
                Alignment::Start
            },
            Alignment::Center,
            if right_docked {
                Padding {
                    right: dock_inset,
                    ..Padding::ZERO
                }
            } else {
                Padding {
                    left: dock_inset,
                    ..Padding::ZERO
                }
            },
        )
    } else if position == config::Position::Top {
        (
            Alignment::Center,
            Alignment::Start,
            Padding {
                top: dock_inset,
                ..Padding::ZERO
            },
        )
    } else {
        (
            Alignment::Center,
            Alignment::End,
            Padding {
                bottom: dock_inset,
                ..Padding::ZERO
            },
        )
    };
    let full_surface = container(sliding_pill)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(align_x)
        .align_y(align_y)
        .padding(inset_padding);
    let dock_surface: Element<'_, Message> = iced::widget::sensor::Sensor::new(full_surface)
        .on_resize(|size| Message::SurfaceMeasured {
            width: size.width.floor() as u32,
            height: size.height.floor() as u32,
        })
        .into();
    stack![dock_surface]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

pub(crate) fn popup_view(state: &PickerSpike) -> Element<'_, Message> {
    let mut layers = stack![container(text("")).width(Length::Fill).height(Length::Fill)];
    if state.picker_open || state.settings_open {
        let picker_overlay = if state.context_target.is_some() {
            let (left, top, _, _) = context_popup_rect(state);
            container(context_menu_view(state))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Start)
                .align_y(Alignment::Start)
                .padding(Padding {
                    left,
                    top,
                    ..Padding::ZERO
                })
        } else {
            let (picker_left, picker_top, _, _) = picker_popup_rect(state);
            container(picker_view(state))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Start)
                .align_y(Alignment::Start)
                .padding(Padding {
                    left: picker_left,
                    top: picker_top,
                    ..Padding::ZERO
                })
        };
        layers = layers.push(picker_overlay);
    }
    if let Some(picker) = state.color_picker.as_ref() {
        let (left, top) = color_picker_rect(state);
        let color_overlay = container(color_picker_view(picker))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Start)
            .align_y(Alignment::Start)
            .padding(Padding {
                left,
                top,
                ..Padding::ZERO
            });
        layers = layers.push(color_overlay);
    }
    if let Some(ghost) = drag_ghost_view(state) {
        layers = layers.push(ghost);
    }
    layers.width(Length::Fill).height(Length::Fill).into()
}

fn dock_scroll_cross_length(state: &PickerSpike) -> f32 {
    let icon_size = f32::from(state.config.dock.icon_size);
    let padding = f32::from(state.config.dock.padding);
    let vertical = dock_is_vertical(state.config.dock.position);
    let (width, height, _) =
        indicator_metrics(state.config.dock.indicator_style, icon_size, true, vertical);
    // Cross-axis extent of the indicator (height for horizontal docks, width
    // for vertical docks).
    let indicator_thickness = if vertical { width } else { height };
    icon_size + INDICATOR_GAP + indicator_thickness + padding * 2.0 + ITEMS_PADDING * 2.0
}

#[derive(Default)]
struct DockScrollbarState {
    dragging: Option<f32>,
    hovered: bool,
}

struct DockScrollbar {
    vertical: bool,
    offset: f32,
    viewport: f32,
    content: f32,
}

struct DockScrollbarMetrics {
    scroller_start: f32,
    scroller_len: f32,
    max_scroll: f32,
}

impl DockScrollbar {
    const BAR_BAND: f32 = SCROLLBAR_BAND;
    const BAR_THICKNESS: f32 = SCROLLBAR_THICKNESS;
    const BAR_INSET: f32 = (SCROLLBAR_BAND - SCROLLBAR_THICKNESS) / 2.0;

    fn track_span(&self, bounds: iced::Rectangle) -> (f32, f32) {
        if self.vertical {
            (bounds.y, bounds.height)
        } else {
            (bounds.x, bounds.width)
        }
    }

    fn metrics(&self, bounds: iced::Rectangle) -> Option<DockScrollbarMetrics> {
        let max_scroll = self.content - self.viewport;
        let (track_start, track_len) = self.track_span(bounds);
        if max_scroll <= 0.0 || track_len <= 0.0 {
            return None;
        }
        let scroller_len = (track_len * self.viewport / self.content)
            .max(2.0)
            .min(track_len);
        let usable = track_len - scroller_len;
        let fraction = (self.offset / max_scroll).clamp(0.0, 1.0);
        Some(DockScrollbarMetrics {
            scroller_start: track_start + fraction * usable,
            scroller_len,
            max_scroll,
        })
    }

    fn in_band(&self, bounds: iced::Rectangle, position: iced::Point) -> bool {
        let (axis, cross, axis_start, axis_len, cross_start) = if self.vertical {
            (position.y, position.x, bounds.y, bounds.height, bounds.x)
        } else {
            (position.x, position.y, bounds.x, bounds.width, bounds.y)
        };
        (axis_start..=axis_start + axis_len).contains(&axis)
            && (cross_start..=cross_start + Self::BAR_BAND).contains(&cross)
    }

    fn axis(&self, point: iced::Point) -> f32 {
        if self.vertical { point.y } else { point.x }
    }

    fn offset_for(
        &self,
        bounds: iced::Rectangle,
        metrics: &DockScrollbarMetrics,
        axis: f32,
        grab: f32,
    ) -> f32 {
        let (track_start, track_len) = self.track_span(bounds);
        let usable = (track_len - metrics.scroller_len).max(1.0);
        (((axis - track_start - grab) / usable).clamp(0.0, 1.0) * metrics.max_scroll).max(0.0)
    }
}

impl iced::widget::canvas::Program<Message> for DockScrollbar {
    type State = DockScrollbarState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &iced::Event,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> Option<iced::widget::canvas::Action<Message>> {
        use iced::mouse::{Button, Event as MouseEvent};

        let Some(metrics) = self.metrics(bounds) else {
            state.dragging = None;
            state.hovered = false;
            return None;
        };
        let scroll_to = |offset| {
            iced::widget::canvas::Action::publish(Message::DockScrollTo(offset)).and_capture()
        };
        let position = cursor.position();
        let over_band = position.is_some_and(|point| self.in_band(bounds, point));
        match event {
            iced::Event::Mouse(MouseEvent::CursorMoved { .. }) => {
                if let Some(grab) = state.dragging {
                    let position = position?;
                    let offset = self.offset_for(bounds, &metrics, self.axis(position), grab);
                    return Some(scroll_to(offset));
                }
                if state.hovered != over_band {
                    state.hovered = over_band;
                    return Some(iced::widget::canvas::Action::request_redraw());
                }
                None
            }
            iced::Event::Mouse(MouseEvent::ButtonPressed(Button::Left)) if over_band => {
                let position = position?;
                let axis = self.axis(position);
                let scroller_end = metrics.scroller_start + metrics.scroller_len;
                let grab = if axis >= metrics.scroller_start && axis <= scroller_end {
                    axis - metrics.scroller_start
                } else {
                    metrics.scroller_len / 2.0
                };
                state.dragging = Some(grab);
                state.hovered = true;
                Some(scroll_to(self.offset_for(bounds, &metrics, axis, grab)))
            }
            iced::Event::Mouse(MouseEvent::ButtonReleased(Button::Left))
                if state.dragging.is_some() =>
            {
                state.dragging = None;
                Some(iced::widget::canvas::Action::capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry> {
        let Some(metrics) = self.metrics(bounds) else {
            return Vec::new();
        };
        let color = if state.hovered || state.dragging.is_some() {
            SCROLLBAR_HOVER_COLOR
        } else {
            SCROLLBAR_COLOR
        };
        let (x, y, width, height) = if self.vertical {
            (
                Self::BAR_INSET,
                metrics.scroller_start - bounds.y,
                Self::BAR_THICKNESS,
                metrics.scroller_len,
            )
        } else {
            (
                metrics.scroller_start - bounds.x,
                Self::BAR_INSET,
                metrics.scroller_len,
                Self::BAR_THICKNESS,
            )
        };
        let mut frame = iced::widget::canvas::Frame::new(renderer, bounds.size());
        let path = iced::widget::canvas::Path::rounded_rectangle(
            iced::Point::new(x, y),
            iced::Size::new(width, height),
            999.0.into(),
        );
        frame.fill(&path, color);
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> iced::mouse::Interaction {
        if state.dragging.is_some() {
            iced::mouse::Interaction::Grabbing
        } else if cursor
            .position()
            .is_some_and(|point| self.in_band(bounds, point))
        {
            iced::mouse::Interaction::Grab
        } else {
            iced::mouse::Interaction::None
        }
    }
}

struct PillBorderCanvas {
    style: BorderStyle,
    width: f32,
    color: Color,
    radius: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct PillBorderCacheKey {
    style: BorderStyle,
    width: u32,
    color: [u32; 4],
    radius: u32,
}

impl PillBorderCacheKey {
    fn from_canvas(canvas: &PillBorderCanvas) -> Self {
        Self {
            style: canvas.style,
            width: canvas.width.to_bits(),
            color: [
                canvas.color.r.to_bits(),
                canvas.color.g.to_bits(),
                canvas.color.b.to_bits(),
                canvas.color.a.to_bits(),
            ],
            radius: canvas.radius.to_bits(),
        }
    }
}

#[derive(Default)]
struct PillBorderCanvasState {
    cache: iced::widget::canvas::Cache,
    last_key: std::cell::Cell<Option<PillBorderCacheKey>>,
}

impl iced::widget::canvas::Program<Message> for PillBorderCanvas {
    type State = PillBorderCanvasState;

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry> {
        use iced::widget::canvas::{LineCap, LineDash, LineJoin, Path, Stroke};
        use iced::{Point, Size};

        if self.width <= 0.0 {
            return Vec::new();
        }
        let key = PillBorderCacheKey::from_canvas(self);
        if state.last_key.get() != Some(key) {
            state.cache.clear();
            state.last_key.set(Some(key));
        }
        let geometry = state.cache.draw(renderer, bounds.size(), |frame| {
            let (stroke_width, offsets, offset_len) = if self.style == BorderStyle::Double {
                let stroke = (self.width / 3.0).max(0.5);
                (stroke, [stroke / 2.0, self.width - stroke / 2.0], 2)
            } else {
                (self.width, [self.width / 2.0, 0.0], 1)
            };
            let dash = match self.style {
                BorderStyle::Dashed => [stroke_width * 3.0, stroke_width * 2.0],
                BorderStyle::Dotted => [stroke_width * 0.01, stroke_width * 2.0],
                _ => [0.0, 0.0],
            };
            let dash_slice = match self.style {
                BorderStyle::Dashed | BorderStyle::Dotted => &dash[..],
                _ => &[],
            };
            for &inset in &offsets[..offset_len] {
                let size = Size::new(
                    (bounds.width - inset * 2.0).max(0.0),
                    (bounds.height - inset * 2.0).max(0.0),
                );
                if size.width <= 0.0 || size.height <= 0.0 {
                    continue;
                }
                let path = Path::rounded_rectangle(
                    Point::new(inset, inset),
                    size,
                    (self.radius - inset).max(0.0).into(),
                );
                let stroke = Stroke {
                    line_dash: LineDash {
                        segments: dash_slice,
                        offset: 0,
                    },
                    line_cap: if self.style == BorderStyle::Dotted {
                        LineCap::Round
                    } else {
                        LineCap::Butt
                    },
                    line_join: LineJoin::Round,
                    ..Stroke::default()
                        .with_color(self.color)
                        .with_width(stroke_width)
                };
                frame.stroke(&path, stroke);
            }
        });
        vec![geometry]
    }
}

#[cfg(test)]
mod tests {
    use super::DockScrollbar;

    fn bar(vertical: bool, offset: f32, viewport: f32, content: f32) -> DockScrollbar {
        DockScrollbar {
            vertical,
            offset,
            viewport,
            content,
        }
    }

    #[test]
    fn scrollbar_metrics_map_offset_to_the_track() {
        let bounds = iced::Rectangle {
            x: 10.0,
            y: 20.0,
            width: 50.0,
            height: 400.0,
        };
        let metrics = bar(true, 0.0, 200.0, 800.0)
            .metrics(bounds)
            .expect("overflowing content has a scroller");
        assert_eq!(metrics.scroller_len, 100.0);
        assert_eq!(metrics.scroller_start, 20.0);
        assert_eq!(metrics.max_scroll, 600.0);

        let halfway = bar(true, 300.0, 200.0, 800.0).metrics(bounds).unwrap();
        assert_eq!(halfway.scroller_start, 170.0);
        let at_end = bar(true, 600.0, 200.0, 800.0).metrics(bounds).unwrap();
        assert_eq!(at_end.scroller_start, 320.0);
        assert!(bar(true, 0.0, 200.0, 200.0).metrics(bounds).is_none());

        let horizontal = iced::Rectangle {
            x: 10.0,
            y: 20.0,
            width: 400.0,
            height: 50.0,
        };
        let metrics = bar(false, 300.0, 200.0, 800.0).metrics(horizontal).unwrap();
        assert_eq!(metrics.scroller_start, 160.0);
        assert_eq!(metrics.scroller_len, 100.0);
    }

    #[test]
    fn scrollbar_drag_offset_stays_on_the_track() {
        let bounds = iced::Rectangle {
            x: 10.0,
            y: 20.0,
            width: 50.0,
            height: 400.0,
        };
        let scrollbar = bar(true, 0.0, 200.0, 800.0);
        let metrics = scrollbar.metrics(bounds).unwrap();
        assert_eq!(scrollbar.offset_for(bounds, &metrics, 20.0, 0.0), 0.0);
        assert_eq!(scrollbar.offset_for(bounds, &metrics, 70.0, 50.0), 0.0);
        assert_eq!(scrollbar.offset_for(bounds, &metrics, 370.0, 50.0), 600.0);
        assert_eq!(scrollbar.offset_for(bounds, &metrics, 1_000.0, 50.0), 600.0);
    }

    #[test]
    fn scrollbar_band_only_covers_the_outer_edge() {
        let vertical_bounds = iced::Rectangle {
            x: 10.0,
            y: 20.0,
            width: 50.0,
            height: 400.0,
        };
        let vertical = bar(true, 0.0, 200.0, 800.0);
        assert!(vertical.in_band(vertical_bounds, iced::Point::new(14.0, 100.0)));
        assert!(!vertical.in_band(vertical_bounds, iced::Point::new(25.0, 100.0)));

        let horizontal_bounds = iced::Rectangle {
            x: 10.0,
            y: 20.0,
            width: 400.0,
            height: 50.0,
        };
        let horizontal = bar(false, 0.0, 200.0, 800.0);
        assert!(horizontal.in_band(horizontal_bounds, iced::Point::new(100.0, 24.0)));
        assert!(!horizontal.in_band(horizontal_bounds, iced::Point::new(100.0, 35.0)));
    }
}
