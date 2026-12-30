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

fn dock_scrollbar_style(theme: &iced::Theme, status: scrollable::Status) -> scrollable::Style {
    use scrollable::{Rail, Scroller};

    let emphasized = matches!(
        status,
        scrollable::Status::Hovered {
            is_horizontal_scrollbar_hovered: true,
            ..
        } | scrollable::Status::Dragged {
            is_horizontal_scrollbar_dragged: true,
            ..
        }
    );
    let mut style = scrollable::default(theme, status);
    let scroller = Scroller {
        background: iced::Background::Color(if emphasized {
            Color::from_rgb(0.35, 0.67, 0.88)
        } else {
            Color::from_rgb(0.39, 0.45, 0.53)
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
    style.horizontal_rail = rail;
    style
}

pub(crate) fn view(state: &PickerSpike) -> Element<'_, Message> {
    if state.auto_hide
        && !state.dock_visible
        && !state.niri_state.overview_open
        && (!state.applications_loaded || state.warmup_ready)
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
    let apps_indicator_space = container(text(""))
        .width(Length::Fixed(icon_size))
        .height(Length::Fixed(3.0));
    let apps_button = iced::widget::mouse_area(
        button(
            column![apps_icon_box, apps_indicator_space]
                .align_x(Alignment::Center)
                .spacing(3),
        )
        .padding(f32::from(state.config.dock.padding))
        .style(move |theme, status| application_button_style(theme, status, false, visual_alpha))
        .on_press(Message::TogglePicker),
    )
    .on_enter(Message::DockItemHovered(DockHoverItem::AppsGrid))
    .on_exit(Message::DockItemHoverLeft);
    let spacing = f32::from(state.config.dock.spacing);
    let button_padding = f32::from(state.config.dock.padding);
    let insertion_preview = || {
        container(text(""))
            .width(Length::Fixed(3.0))
            .height(Length::Fixed(icon_size + button_padding * 2.0 + 6.0))
            .style(|_theme: &iced::Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(Color::from_rgb(0.47, 0.84, 1.0))),
                border: iced::Border {
                    radius: 2.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            })
    };
    let mut pinned = state.config.pinned.iter().enumerate().fold(row![apps_button].spacing(spacing), |bar, (index, pin)| {
        let bar = if state.drag_target == Some(index) { bar.push(insertion_preview()) } else { bar };
        let app = state
            .dock_derived
            .apps_by_desktop_file
            .get(pin.desktop_file.as_str())
            .and_then(|&app_index| state.applications.get(app_index));
        let name = app.map(|app| app.name.as_str()).unwrap_or(&pin.desktop_file);
        let icon_path = match app.and_then(app_icon_path) {
            Some(path) => Some(path),
            None => fallback_icon_path(),
        };
        let dragged = drag_is_active(state)
            && matches!(state.drag_source.as_ref(), Some(DragSource::Pin(source)) if source == &pin.desktop_file);
        let item_alpha = visual_alpha * if dragged { 0.34 } else { 1.0 };
        let hover_key = DockHoverItem::Pin(index);
        let hover_multiplier = hover_scale(state, hover_key, now);
        let item: Element<'_, Message> = icon_path
            .map(|path| icon_element(path, icon_size, item_alpha))
            .unwrap_or_else(|| text(name).size(12).style(move |theme: &iced::Theme| iced::widget::text::Style { color: Some(alpha(theme.palette().text, item_alpha)) }).into());
        let item: Element<'_, Message> = iced::widget::Float::new(item).scale(hover_multiplier).into();
        let item = container(item)
            .width(Length::Fixed(icon_size))
            .height(Length::Fixed(icon_size))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center);
        let pin_window = crate::matching_window_for_pin(state, &pin.desktop_file);
        let running = pin_window.is_some();
        let focused = pin_window.is_some_and(|window| window.is_focused);
        let (indicator_width, indicator_height, indicator_radius) = indicator_metrics(state.config.dock.indicator_style, icon_size, focused);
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
                border: iced::Border { radius: indicator_radius.into(), ..Default::default() },
                ..Default::default()
            });
        let content = column![item, indicator].align_x(Alignment::Center).spacing(3);
        bar.push(iced::widget::mouse_area(button(content).padding(button_padding).style(move |theme, status| application_button_style(theme, status, focused, item_alpha)))
            .on_press(Message::BeginDrag(DragSource::Pin(pin.desktop_file.clone())))
            .on_enter(Message::DockItemHovered(hover_key))
            .on_exit(Message::DockItemHoverLeft)
            .on_right_press(Message::ShowPinMenu(pin.desktop_file.clone())))
    });
    if state.drag_target == Some(state.config.pinned.len()) {
        pinned = pinned.push(insertion_preview());
    }
    let has_running_windows = !state.dock_derived.unpinned_window_indices.is_empty();
    let running = state
        .dock_derived
        .unpinned_window_indices
        .iter()
        .fold(row![].spacing(spacing), |bar, &window_index| {
            let Some(window) = state.niri_state.windows.get(window_index) else {
                return bar;
            };
            let app = state
                .dock_derived
                .window_app_indices
                .get(window_index)
                .copied()
                .flatten()
                .and_then(|app_index| state.applications.get(app_index));
        let name = app.map(|app| app.name.as_str()).or(window.app_id.as_deref()).unwrap_or("App");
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
            .unwrap_or_else(|| text(name).size(12).style(move |theme: &iced::Theme| iced::widget::text::Style { color: Some(alpha(theme.palette().text, item_alpha)) }).into());
        let item: Element<'_, Message> = iced::widget::Float::new(item).scale(hover_multiplier).into();
        let item = container(item)
            .width(Length::Fixed(icon_size))
            .height(Length::Fixed(icon_size))
            .align_x(Alignment::Center)
            .align_y(Alignment::Center);
        let (indicator_width, indicator_height, indicator_radius) = indicator_metrics(state.config.dock.indicator_style, icon_size, window.is_focused);
        let indicator = container(text(""))
            .width(Length::Fixed(indicator_width))
            .height(Length::Fixed(indicator_height))
            .style(move |_theme: &iced::Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(if window.is_focused {
                    alpha(Color::from_rgb(0.47, 0.84, 1.0), item_alpha)
                } else {
                    alpha(Color::from_rgba(1.0, 1.0, 1.0, 0.48), item_alpha)
                })),
                border: iced::Border { radius: indicator_radius.into(), ..Default::default() },
                ..Default::default()
            });
        let desktop_file = app.map(|app| app.desktop_file.clone());
        bar.push(iced::widget::mouse_area(button(column![item, indicator].align_x(Alignment::Center).spacing(3))
            .padding(button_padding)
            .style(move |theme, status| application_button_style(theme, status, window.is_focused, item_alpha)))
            .on_press(Message::BeginDrag(DragSource::Running { desktop_file: desktop_file.clone(), window_id: window.id.0 }))
            .on_enter(Message::DockItemHovered(hover_key))
            .on_exit(Message::DockItemHoverLeft)
            .on_right_press(Message::ShowWindowMenu { id: window.id.0, desktop_file }))
    });
    let items = if has_running_windows {
        let separator: Element<'_, Message> = container(text(""))
            .width(Length::Fixed(1.0))
            .height(Length::Fixed(icon_size + button_padding * 2.0 + 6.0))
            .style(|_theme: &iced::Theme| iced::widget::container::Style {
                background: Some(iced::Background::Color(Color::from_rgba(
                    0.76, 0.80, 0.88, 0.36,
                ))),
                ..Default::default()
            })
            .into();
        row![pinned, separator, running]
            .align_y(Alignment::Center)
            .spacing(spacing)
    } else {
        row![pinned].align_y(Alignment::Center).spacing(spacing)
    };
    let items = container(items).width(Length::Shrink).padding(Padding {
        top: 8.0,
        bottom: 8.0,
        ..Padding::ZERO
    });
    let horizontal_scrollbar = if state.config.dock.scrollbar == config::ScrollbarMode::Hidden {
        scrollable::Scrollbar::hidden()
    } else {
        scrollable::Scrollbar::new()
            .width(6.0)
            .scroller_width(5.0)
            .margin(1.0)
    };
    let pill_contents = scrollable(items)
        .direction(scrollable::Direction::Horizontal(horizontal_scrollbar))
        .id("dock-scroll")
        .on_scroll(|viewport| Message::DockScrollChanged(viewport.absolute_offset().x))
        .style(dock_scrollbar_style)
        .width(Length::Fixed(f32::from(
            dock_input_width(state).saturating_sub(26),
        )));
    let padded_pill_contents = container(pill_contents).padding(Padding {
        left: 12.0,
        right: 12.0,
        ..Padding::ZERO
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
        .padding(2)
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
    let slide_offset = dock_geometry_height(state) as f32 * slide_progress;
    let sliding_pill = iced::widget::Float::new(measured_pill)
        .translate(move |_, _| iced::Vector::new(0.0, slide_offset));
    let full_surface = container(sliding_pill)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Center)
        .align_y(Alignment::End)
        .padding(Padding {
            bottom: dock_inset,
            ..Padding::ZERO
        });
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
            let picker_left = picker_anchor_left(state);
            container(picker_view(state))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Start)
                .align_y(Alignment::End)
                .padding(Padding {
                    left: picker_left,
                    bottom: dock_height_from_config(&state.config.dock) as f32
                        + f32::from(state.config.dock.inset_px)
                        + 5.0,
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
