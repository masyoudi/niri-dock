use super::theme::*;
use super::widgets::*;
use crate::*;
use iced::advanced::Renderer as _;
use iced::widget::{button, column, container, row, slider, text, text_input};

pub(super) fn settings_color_row<'a>(
    label: &'static str,
    target: ColorTarget,
    value: &'a str,
) -> Element<'a, Message> {
    let color = config_color(value);
    let input_id = match target {
        ColorTarget::Background => "settings-background-color",
        ColorTarget::GradientEnd => "settings-gradient-end-color",
        ColorTarget::Border => "settings-border-color",
    };
    let input_target = target;
    let field = text_input("#RRGGBB or #RRGGBBAA", value)
        .id(input_id)
        .on_input(move |value| Message::EditSettings(color_setting_change(input_target, value)))
        .size(11)
        .padding([6, 8])
        .style(popup_text_input_style);
    let color_button: Element<'a, Message> = ColorPickerSwatch { target, color }.into();
    row![
        text(label).size(12).width(Length::Fixed(100.0)),
        field,
        color_button
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

struct ColorPickerSwatch {
    target: ColorTarget,
    color: Color,
}

impl iced::advanced::Widget<Message, iced::Theme, iced::Renderer> for ColorPickerSwatch {
    fn size(&self) -> iced::Size<Length> {
        iced::Size::new(Length::Fixed(30.0), Length::Fixed(30.0))
    }

    fn layout(
        &mut self,
        _tree: &mut iced::advanced::widget::Tree,
        _renderer: &iced::Renderer,
        limits: &iced::advanced::layout::Limits,
    ) -> iced::advanced::layout::Node {
        iced::advanced::layout::Node::new(limits.resolve(
            Length::Fixed(30.0),
            Length::Fixed(30.0),
            iced::Size::new(30.0, 30.0),
        ))
    }

    fn update(
        &mut self,
        _tree: &mut iced::advanced::widget::Tree,
        event: &iced::Event,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        _viewport: &iced::Rectangle,
    ) {
        if matches!(
            event,
            iced::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left))
        ) && cursor.is_over(layout.bounds())
        {
            let bounds = layout.bounds();
            shell.publish(Message::OpenColorPickerAt {
                target: self.target,
                anchor: (bounds.center_x(), bounds.y),
            });
            shell.capture_event();
        }
    }

    fn draw(
        &self,
        _tree: &iced::advanced::widget::Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        _cursor: iced::advanced::mouse::Cursor,
        _viewport: &iced::Rectangle,
    ) {
        renderer.fill_quad(
            iced::advanced::renderer::Quad {
                bounds: layout.bounds().shrink(2.0),
                border: iced::Border {
                    radius: 5.0.into(),
                    width: 1.0,
                    color: Color::from_rgba(1.0, 1.0, 1.0, 0.35),
                },
                ..Default::default()
            },
            iced::Background::Color(self.color),
        );
    }

    fn mouse_interaction(
        &self,
        _tree: &iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        _viewport: &iced::Rectangle,
        _renderer: &iced::Renderer,
    ) -> iced::advanced::mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            iced::mouse::Interaction::Pointer
        } else {
            iced::mouse::Interaction::None
        }
    }
}

impl<'a> From<ColorPickerSwatch> for Element<'a, Message> {
    fn from(widget: ColorPickerSwatch) -> Self {
        Element::new(widget)
    }
}

fn color_setting_change(target: ColorTarget, value: String) -> SettingsChange {
    match target {
        ColorTarget::Background => SettingsChange::BackgroundColor(value),
        ColorTarget::GradientEnd => SettingsChange::GradientEndColor(value),
        ColorTarget::Border => SettingsChange::BorderColor(value),
    }
}

pub(super) fn color_picker_view(picker: &ColorPickerState) -> Element<'_, Message> {
    let swatch_color = config_color(&picker.hex_input);
    container(
        column![
            row![
                text("Choose color").size(14),
                iced::widget::Space::new().width(Length::Fill),
                button(text("Done").size(11))
                    .on_press(Message::CloseColorPicker)
                    .padding([5, 8])
                    .style(popup_button_style)
            ]
            .align_y(Alignment::Center),
            row![
                container(text(" "))
                    .width(Length::Fixed(24.0))
                    .height(Length::Fixed(24.0))
                    .style(move |_theme: &iced::Theme| iced::widget::container::Style {
                        background: Some(iced::Background::Color(swatch_color)),
                        border: iced::Border {
                            radius: 6.0.into(),
                            width: 1.0,
                            color: Color::from_rgba(1.0, 1.0, 1.0, 0.24)
                        },
                        ..Default::default()
                    }),
                text_input("#RRGGBB or #RRGGBBAA", &picker.hex_input)
                    .id("color-picker-hex")
                    .on_input(Message::ColorHexChanged)
                    .size(11)
                    .padding([6, 8])
                    .style(popup_text_input_style)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            iced::widget::canvas(SaturationValueCanvas {
                hue: picker.hue,
                saturation: picker.saturation,
                value: picker.value
            })
            .width(Length::Fill)
            .height(Length::Fixed(132.0)),
            row![
                text("Hue").size(11).width(Length::Fixed(40.0)),
                slider(0.0..=360.0, picker.hue, Message::ColorHueChanged).height(14.0),
                text(format!("{:.0}°", picker.hue))
                    .size(10)
                    .width(Length::Fixed(28.0))
            ]
            .align_y(Alignment::Center),
            row![
                text("Alpha").size(11).width(Length::Fixed(40.0)),
                slider(0.0..=1.0, picker.alpha, Message::ColorAlphaChanged).height(14.0),
                text(format!("{:.0}%", picker.alpha * 100.0))
                    .size(10)
                    .width(Length::Fixed(28.0))
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(9),
    )
    .width(Length::Fixed(COLOR_PICKER_WIDTH))
    .height(Length::Fixed(COLOR_PICKER_HEIGHT))
    .padding(14)
    .style(|_theme: &iced::Theme| iced::widget::container::Style {
        background: Some(iced::Background::Color(popup_inset_color())),
        border: iced::Border {
            radius: 12.0.into(),
            width: 1.0,
            color: popup_border_color(),
        },
        ..Default::default()
    })
    .into()
}

struct SaturationValueCanvas {
    hue: f32,
    saturation: f32,
    value: f32,
}

#[derive(Default)]
struct SaturationValueCanvasState {
    dragging: bool,
    gradient_cache: iced::widget::canvas::Cache,
    last_hue_bits: std::cell::Cell<Option<u32>>,
}

impl iced::widget::canvas::Program<Message> for SaturationValueCanvas {
    type State = SaturationValueCanvasState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &iced::widget::canvas::Event,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> Option<iced::widget::canvas::Action<Message>> {
        use iced::widget::canvas::{Action, Event};

        match event {
            Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) => {
                let position = cursor.position_in(bounds)?;
                state.dragging = true;
                Some(
                    Action::publish(Message::ColorSvChanged {
                        saturation: (position.x / bounds.width.max(1.0)).clamp(0.0, 1.0),
                        value: (1.0 - position.y / bounds.height.max(1.0)).clamp(0.0, 1.0),
                    })
                    .and_capture(),
                )
            }
            Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))
                if state.dragging =>
            {
                state.dragging = false;
                Some(Action::capture())
            }
            Event::Mouse(iced::mouse::Event::CursorMoved { .. }) if state.dragging => {
                let position = cursor.position()?;
                let x = (position.x - bounds.x).clamp(0.0, bounds.width.max(1.0));
                let y = (position.y - bounds.y).clamp(0.0, bounds.height.max(1.0));
                Some(
                    Action::publish(Message::ColorSvChanged {
                        saturation: (x / bounds.width.max(1.0)).clamp(0.0, 1.0),
                        value: (1.0 - y / bounds.height.max(1.0)).clamp(0.0, 1.0),
                    })
                    .and_capture(),
                )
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
        use iced::widget::canvas::{self, Frame, Path};
        use iced::{Point, Size};

        let size = bounds.size();
        let hue_bits = self.hue.to_bits();
        if state.last_hue_bits.get() != Some(hue_bits) {
            state.gradient_cache.clear();
            state.last_hue_bits.set(Some(hue_bits));
        }
        let gradient = state.gradient_cache.draw(renderer, size, |frame| {
            let hue_color = hsva_to_color(self.hue, 1.0, 1.0, 1.0);
            frame.fill_rectangle(Point::ORIGIN, size, hue_color);
            let white = canvas::gradient::Linear::new(Point::ORIGIN, Point::new(size.width, 0.0))
                .add_stop(0.0, Color::WHITE)
                .add_stop(1.0, Color::TRANSPARENT);
            frame.fill_rectangle(Point::ORIGIN, size, white);
            let black = canvas::gradient::Linear::new(Point::ORIGIN, Point::new(0.0, size.height))
                .add_stop(0.0, Color::TRANSPARENT)
                .add_stop(1.0, Color::BLACK);
            frame.fill_rectangle(Point::ORIGIN, size, black);
            frame.stroke_rectangle(
                Point::ORIGIN,
                Size::new(size.width, size.height),
                iced::widget::canvas::Stroke::default()
                    .with_color(Color::from_rgba(1.0, 1.0, 1.0, 0.65)),
            );
        });
        let mut marker = Frame::new(renderer, size);
        let x = self.saturation * size.width;
        let y = (1.0 - self.value) * size.height;
        marker.fill(&Path::circle(Point::new(x, y), 7.0), Color::WHITE);
        marker.fill(&Path::circle(Point::new(x, y), 4.0), Color::BLACK);
        vec![gradient, marker.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> iced::mouse::Interaction {
        if cursor.is_over(bounds) {
            iced::mouse::Interaction::Crosshair
        } else {
            iced::mouse::Interaction::default()
        }
    }
}

pub(crate) fn hex_to_hsva(hex: &str) -> Option<(f32, f32, f32, f32)> {
    let hex = hex.strip_prefix('#')?;
    if hex.len() != 6 && hex.len() != 8 {
        return None;
    }
    if !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let red = u8::from_str_radix(&hex[0..2], 16).ok()? as f32 / 255.0;
    let green = u8::from_str_radix(&hex[2..4], 16).ok()? as f32 / 255.0;
    let blue = u8::from_str_radix(&hex[4..6], 16).ok()? as f32 / 255.0;
    let alpha = if hex.len() == 8 {
        u8::from_str_radix(&hex[6..8], 16).ok()? as f32 / 255.0
    } else {
        1.0
    };
    let maximum = red.max(green).max(blue);
    let minimum = red.min(green).min(blue);
    let delta = maximum - minimum;
    let hue = if delta == 0.0 {
        0.0
    } else if maximum == red {
        60.0 * (((green - blue) / delta) % 6.0)
    } else if maximum == green {
        60.0 * ((blue - red) / delta + 2.0)
    } else {
        60.0 * ((red - green) / delta + 4.0)
    };
    Some((
        hue.rem_euclid(360.0),
        if maximum == 0.0 { 0.0 } else { delta / maximum },
        maximum,
        alpha,
    ))
}

fn hsva_to_color(hue: f32, saturation: f32, value: f32, alpha: f32) -> Color {
    let chroma = value * saturation;
    let x = chroma * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let m = value - chroma;
    let (red, green, blue) = match hue {
        h if h < 60.0 => (chroma, x, 0.0),
        h if h < 120.0 => (x, chroma, 0.0),
        h if h < 180.0 => (0.0, chroma, x),
        h if h < 240.0 => (0.0, x, chroma),
        h if h < 300.0 => (x, 0.0, chroma),
        _ => (chroma, 0.0, x),
    };
    Color::from_rgba(
        (red + m).clamp(0.0, 1.0),
        (green + m).clamp(0.0, 1.0),
        (blue + m).clamp(0.0, 1.0),
        alpha.clamp(0.0, 1.0),
    )
}

pub(crate) fn hsva_to_hex(hue: f32, saturation: f32, value: f32, alpha: f32) -> String {
    let color = hsva_to_color(hue, saturation, value, alpha);
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
    let (red, green, blue, alpha) = (
        channel(color.r),
        channel(color.g),
        channel(color.b),
        channel(color.a),
    );
    if alpha == u8::MAX {
        format!("#{red:02x}{green:02x}{blue:02x}")
    } else {
        format!("#{red:02x}{green:02x}{blue:02x}{alpha:02x}")
    }
}
