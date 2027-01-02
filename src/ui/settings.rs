use super::color_picker::settings_color_row;
use super::pick_list::AccessiblePickList;
use super::theme::*;
use crate::config::Position;
use crate::*;
use iced::widget::{button, column, container, row, scrollable, slider, text, text_input};

pub(crate) fn settings_view(state: &PickerSpike) -> Element<'_, Message> {
    let draft = &state.settings_draft;
    let mut fields = column![text("Dock appearance").size(16)].spacing(8);
    fields = fields
        .push(settings_choice_row(
            "Position",
            SettingsChoiceTarget::Position,
            state,
        ))
        .push(settings_color_row(
            "Background",
            ColorTarget::Background,
            &draft.dock.background_color,
        ))
        .push(settings_choice_row(
            "Background mode",
            SettingsChoiceTarget::BackgroundMode,
            state,
        ));
    if draft.dock.background_mode == BackgroundMode::LinearGradient {
        fields = fields
            .push(settings_color_row(
                "Gradient end",
                ColorTarget::GradientEnd,
                &draft.dock.background_end_color,
            ))
            .push(settings_slider_row(
                state,
                SettingsSliderTarget::GradientAngle,
                "Gradient angle",
                f32::from(draft.dock.background_angle_deg),
                0.0,
                359.0,
                |v| SettingsChange::GradientAngle(v as u16),
            ));
    }
    fields = fields
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::BorderWidth,
            "Border width",
            f32::from(draft.dock.border_width),
            0.0,
            16.0,
            |v| SettingsChange::BorderWidth(v as u8),
        ))
        .push(settings_choice_row(
            "Border style",
            SettingsChoiceTarget::BorderStyle,
            state,
        ))
        .push(settings_color_row(
            "Border color",
            ColorTarget::Border,
            &draft.dock.border_color,
        ))
        .push(text("Dock sizing and behavior").size(16))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::Opacity,
            "Opacity (%)",
            f32::from(draft.dock.opacity_percent),
            0.0,
            100.0,
            |v| SettingsChange::Opacity(v as u8),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::IconSize,
            "Icon size",
            f32::from(draft.dock.icon_size),
            16.0,
            256.0,
            |v| SettingsChange::IconSize(v as u16),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::Radius,
            "Radius",
            f32::from(draft.dock.corner_radius),
            0.0,
            128.0,
            |v| SettingsChange::Radius(v as u16),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::Spacing,
            "Spacing",
            f32::from(draft.dock.spacing),
            0.0,
            128.0,
            |v| SettingsChange::Spacing(v as u16),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::Padding,
            "Padding",
            f32::from(draft.dock.padding),
            0.0,
            128.0,
            |v| SettingsChange::Padding(v as u16),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::Inset,
            "Inset",
            f32::from(draft.dock.inset_px),
            0.0,
            48.0,
            |v| SettingsChange::Inset(v as u8),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::MaximumWidth,
            "Maximum width",
            f32::from(draft.dock.max_width),
            320.0,
            8_192.0,
            |v| SettingsChange::MaxWidth(v as u16),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::HoverScale,
            "Hover scale (%)",
            f32::from(draft.dock.hover_scale_percent),
            100.0,
            150.0,
            |v| SettingsChange::HoverScale(v as u8),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::HoverDuration,
            "Hover duration (ms)",
            f32::from(draft.dock.hover_animation_ms),
            0.0,
            1_000.0,
            |v| SettingsChange::HoverDuration(v as u16),
        ))
        .push(settings_choice_row(
            "Scrollbar",
            SettingsChoiceTarget::Scrollbar,
            state,
        ))
        .push(settings_choice_row(
            "Indicator",
            SettingsChoiceTarget::Indicator,
            state,
        ))
        .push(settings_choice_row(
            "Visibility",
            SettingsChoiceTarget::Visibility,
            state,
        ))
        .push(settings_choice_row(
            "Animation",
            SettingsChoiceTarget::Animation,
            state,
        ))
        .push(settings_choice_row(
            "Workspaces",
            SettingsChoiceTarget::Workspaces,
            state,
        ))
        .push(settings_choice_row(
            "Renderer",
            SettingsChoiceTarget::RendererBackend,
            state,
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::ShowDelay,
            "Show delay (ms)",
            f32::from(draft.behavior.show_delay_ms),
            0.0,
            10_000.0,
            |v| SettingsChange::ShowDelay(v as u16),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::HideDelay,
            "Hide delay (ms)",
            f32::from(draft.behavior.hide_delay_ms),
            0.0,
            60_000.0,
            |v| SettingsChange::HideDelay(v as u16),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::AnimationDuration,
            "Animation duration",
            f32::from(draft.behavior.animation_duration_ms),
            0.0,
            10_000.0,
            |v| SettingsChange::AnimationDuration(v as u16),
        ))
        .push(settings_slider_row(
            state,
            SettingsSliderTarget::TriggerThickness,
            "Trigger thickness",
            f32::from(draft.behavior.trigger_thickness_px),
            1.0,
            64.0,
            |v| SettingsChange::TriggerThickness(v as u8),
        ))
        .push(
            row![
                text("Monitor connector")
                    .size(12)
                    .width(Length::Fixed(100.0)),
                text_input("Automatic", draft.behavior.monitor.as_deref().unwrap_or(""))
                    .id("settings-monitor-connector")
                    .on_input(|value| Message::EditSettings(SettingsChange::Monitor(
                        if value.trim().is_empty() {
                            None
                        } else {
                            Some(value)
                        }
                    )))
                    .size(11)
                    .padding([6, 8])
                    .style(popup_text_input_style)
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );

    let status = state
        .settings_status
        .as_deref()
        .unwrap_or("Settings apply only after you choose Apply and Save.");
    let settings_list = scrollable(container(fields).width(Length::Fill).padding(Padding {
        top: 14.0,
        right: 14.0,
        bottom: 10.0,
        left: 14.0,
    }))
    .direction(scrollable::Direction::Vertical(popup_scrollbar()))
    .height(Length::Fill)
    .width(Length::Fill)
    .style(popup_scrollbar_style);
    let settings_footer = container(
        column![
            container(text(""))
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(|_theme: &iced::Theme| iced::widget::container::Style {
                    background: Some(iced::Background::Color(popup_border_color())),
                    ..Default::default()
                }),
            row![
                button(text("Reset defaults").size(11))
                    .on_press(Message::ResetSettings)
                    .padding([5, 8])
                    .style(popup_button_style),
                iced::widget::Space::new().width(Length::Fill),
                button(text("Apply and save").size(11))
                    .on_press(Message::ApplySettings)
                    .padding([5, 9])
                    .style(popup_tab_style(true)),
            ]
            .spacing(8),
            text(status).size(11),
            text(settings_config_label()).size(9),
        ]
        .spacing(8),
    )
    .width(Length::Fill)
    .padding(Padding {
        top: 8.0,
        right: 14.0,
        bottom: 14.0,
        left: 14.0,
    });
    let settings_content = column![settings_list, settings_footer]
        .spacing(0)
        .height(Length::Fill)
        .width(Length::Fill);
    settings_content.into()
}

pub(super) fn settings_slider_row(
    state: &PickerSpike,
    target: SettingsSliderTarget,
    label: &'static str,
    value: f32,
    min: f32,
    max: f32,
    make_change: impl Fn(f32) -> SettingsChange + 'static,
) -> Element<'static, Message> {
    let focused = state.settings_focus == Some(SettingsFocusTarget::Slider(target));
    row![
        text(label)
            .size(12)
            .width(Length::Fixed(100.0))
            .color(if focused {
                popup_accent_border_color()
            } else {
                popup_text_color()
            }),
        container(
            iced::widget::mouse_area(slider(
                min..=max,
                value,
                move |value| Message::EditSettings(make_change(value.round()))
            ))
            .on_enter(Message::SettingsSliderHovered(target))
        )
        .width(Length::Fill),
        text(format!("{value:.0}"))
            .size(11)
            .width(Length::Fixed(34.0)),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

pub(crate) fn settings_focus_order(draft: &Config) -> Vec<SettingsFocusTarget> {
    let mut order = vec![
        SettingsFocusTarget::Choice(SettingsChoiceTarget::Position),
        SettingsFocusTarget::Input(SettingsInputTarget::BackgroundColor),
        SettingsFocusTarget::Choice(SettingsChoiceTarget::BackgroundMode),
    ];
    if draft.dock.background_mode == BackgroundMode::LinearGradient {
        order.extend([
            SettingsFocusTarget::Input(SettingsInputTarget::GradientEndColor),
            SettingsFocusTarget::Slider(SettingsSliderTarget::GradientAngle),
        ]);
    }
    order.extend([
        SettingsFocusTarget::Slider(SettingsSliderTarget::BorderWidth),
        SettingsFocusTarget::Choice(SettingsChoiceTarget::BorderStyle),
        SettingsFocusTarget::Input(SettingsInputTarget::BorderColor),
        SettingsFocusTarget::Slider(SettingsSliderTarget::Opacity),
        SettingsFocusTarget::Slider(SettingsSliderTarget::IconSize),
        SettingsFocusTarget::Slider(SettingsSliderTarget::Radius),
        SettingsFocusTarget::Slider(SettingsSliderTarget::Spacing),
        SettingsFocusTarget::Slider(SettingsSliderTarget::Padding),
        SettingsFocusTarget::Slider(SettingsSliderTarget::Inset),
        SettingsFocusTarget::Slider(SettingsSliderTarget::MaximumWidth),
        SettingsFocusTarget::Slider(SettingsSliderTarget::HoverScale),
        SettingsFocusTarget::Slider(SettingsSliderTarget::HoverDuration),
        SettingsFocusTarget::Choice(SettingsChoiceTarget::Scrollbar),
        SettingsFocusTarget::Choice(SettingsChoiceTarget::Indicator),
        SettingsFocusTarget::Choice(SettingsChoiceTarget::Visibility),
        SettingsFocusTarget::Choice(SettingsChoiceTarget::Animation),
        SettingsFocusTarget::Choice(SettingsChoiceTarget::Workspaces),
        SettingsFocusTarget::Choice(SettingsChoiceTarget::RendererBackend),
        SettingsFocusTarget::Slider(SettingsSliderTarget::ShowDelay),
        SettingsFocusTarget::Slider(SettingsSliderTarget::HideDelay),
        SettingsFocusTarget::Slider(SettingsSliderTarget::AnimationDuration),
        SettingsFocusTarget::Slider(SettingsSliderTarget::TriggerThickness),
        SettingsFocusTarget::Input(SettingsInputTarget::MonitorConnector),
    ]);
    order
}

pub(crate) fn settings_input_id(target: SettingsInputTarget) -> &'static str {
    match target {
        SettingsInputTarget::BackgroundColor => "settings-background-color",
        SettingsInputTarget::GradientEndColor => "settings-gradient-end-color",
        SettingsInputTarget::BorderColor => "settings-border-color",
        SettingsInputTarget::MonitorConnector => "settings-monitor-connector",
    }
}

fn settings_config_label() -> &'static str {
    static CONFIG_LABEL: OnceLock<String> = OnceLock::new();
    CONFIG_LABEL.get_or_init(|| format!("Config: {}", config_path_display()))
}

const POSITION_OPTIONS: &[SettingsChoiceOption] = &[
    SettingsChoiceOption {
        label: "Top",
        change: SettingsChange::Position(Position::Top),
    },
    SettingsChoiceOption {
        label: "Left",
        change: SettingsChange::Position(Position::Left),
    },
    SettingsChoiceOption {
        label: "Right",
        change: SettingsChange::Position(Position::Right),
    },
    SettingsChoiceOption {
        label: "Bottom",
        change: SettingsChange::Position(Position::Bottom),
    },
];

const BACKGROUND_MODE_OPTIONS: &[SettingsChoiceOption] = &[
    SettingsChoiceOption {
        label: "Solid",
        change: SettingsChange::BackgroundMode(BackgroundMode::Solid),
    },
    SettingsChoiceOption {
        label: "Gradient",
        change: SettingsChange::BackgroundMode(BackgroundMode::LinearGradient),
    },
];

const BORDER_STYLE_OPTIONS: &[SettingsChoiceOption] = &[
    SettingsChoiceOption {
        label: "Solid",
        change: SettingsChange::BorderStyle(BorderStyle::Solid),
    },
    SettingsChoiceOption {
        label: "Dashed",
        change: SettingsChange::BorderStyle(BorderStyle::Dashed),
    },
    SettingsChoiceOption {
        label: "Dotted",
        change: SettingsChange::BorderStyle(BorderStyle::Dotted),
    },
    SettingsChoiceOption {
        label: "Double",
        change: SettingsChange::BorderStyle(BorderStyle::Double),
    },
];

const SCROLLBAR_OPTIONS: &[SettingsChoiceOption] = &[
    SettingsChoiceOption {
        label: "Hidden",
        change: SettingsChange::Scrollbar(ScrollbarMode::Hidden),
    },
    SettingsChoiceOption {
        label: "Automatic",
        change: SettingsChange::Scrollbar(ScrollbarMode::Automatic),
    },
];

const INDICATOR_OPTIONS: &[SettingsChoiceOption] = &[
    SettingsChoiceOption {
        label: "Dot",
        change: SettingsChange::Indicator(IndicatorStyle::Dot),
    },
    SettingsChoiceOption {
        label: "Pill",
        change: SettingsChange::Indicator(IndicatorStyle::Pill),
    },
    SettingsChoiceOption {
        label: "Bordered",
        change: SettingsChange::Indicator(IndicatorStyle::Bordered),
    },
];

const VISIBILITY_OPTIONS: &[SettingsChoiceOption] = &[
    SettingsChoiceOption {
        label: "Auto-hide",
        change: SettingsChange::Visibility(VisibilityMode::AutoHide),
    },
    SettingsChoiceOption {
        label: "Always visible",
        change: SettingsChange::Visibility(VisibilityMode::AlwaysVisible),
    },
];

const ANIMATION_OPTIONS: &[SettingsChoiceOption] = &[
    SettingsChoiceOption {
        label: "Fade",
        change: SettingsChange::Animation(AnimationStyle::Fade),
    },
    SettingsChoiceOption {
        label: "Slide",
        change: SettingsChange::Animation(AnimationStyle::Slide),
    },
];

const WORKSPACE_OPTIONS: &[SettingsChoiceOption] = &[
    SettingsChoiceOption {
        label: "Active",
        change: SettingsChange::Workspace(WorkspaceMode::ActiveWorkspace),
    },
    SettingsChoiceOption {
        label: "All",
        change: SettingsChange::Workspace(WorkspaceMode::AllWorkspaces),
    },
];

const RENDERER_BACKEND_OPTIONS: &[SettingsChoiceOption] = &[
    SettingsChoiceOption {
        label: "Vulkan",
        change: SettingsChange::RendererBackend(RendererBackend::Vulkan),
    },
    SettingsChoiceOption {
        label: "OpenGL (EGL)",
        change: SettingsChange::RendererBackend(RendererBackend::Gl),
    },
    SettingsChoiceOption {
        label: "Auto (Vulkan/GL)",
        change: SettingsChange::RendererBackend(RendererBackend::Auto),
    },
];

pub(crate) fn settings_choice_options(
    target: SettingsChoiceTarget,
) -> &'static [SettingsChoiceOption] {
    match target {
        SettingsChoiceTarget::Position => POSITION_OPTIONS,
        SettingsChoiceTarget::BackgroundMode => BACKGROUND_MODE_OPTIONS,
        SettingsChoiceTarget::BorderStyle => BORDER_STYLE_OPTIONS,
        SettingsChoiceTarget::Scrollbar => SCROLLBAR_OPTIONS,
        SettingsChoiceTarget::Indicator => INDICATOR_OPTIONS,
        SettingsChoiceTarget::Visibility => VISIBILITY_OPTIONS,
        SettingsChoiceTarget::Animation => ANIMATION_OPTIONS,
        SettingsChoiceTarget::Workspaces => WORKSPACE_OPTIONS,
        SettingsChoiceTarget::RendererBackend => RENDERER_BACKEND_OPTIONS,
    }
}

pub(crate) fn selected_settings_choice(draft: &Config, target: SettingsChoiceTarget) -> usize {
    match target {
        SettingsChoiceTarget::Position => match draft.dock.position {
            Position::Top => 0,
            Position::Left => 1,
            Position::Right => 2,
            Position::Bottom => 3,
        },
        SettingsChoiceTarget::BackgroundMode => {
            usize::from(draft.dock.background_mode == BackgroundMode::LinearGradient)
        }
        SettingsChoiceTarget::BorderStyle => match draft.dock.border_style {
            BorderStyle::Solid => 0,
            BorderStyle::Dashed => 1,
            BorderStyle::Dotted => 2,
            BorderStyle::Double => 3,
        },
        SettingsChoiceTarget::Scrollbar => {
            usize::from(draft.dock.scrollbar == ScrollbarMode::Automatic)
        }
        SettingsChoiceTarget::Indicator => match draft.dock.indicator_style {
            IndicatorStyle::Dot => 0,
            IndicatorStyle::Pill => 1,
            IndicatorStyle::Bordered => 2,
        },
        SettingsChoiceTarget::Visibility => {
            usize::from(draft.behavior.visibility == VisibilityMode::AlwaysVisible)
        }
        SettingsChoiceTarget::Animation => match draft.behavior.animation_style {
            AnimationStyle::Fade => 0,
            AnimationStyle::Slide => 1,
        },
        SettingsChoiceTarget::Workspaces => {
            usize::from(draft.behavior.workspace_mode == WorkspaceMode::AllWorkspaces)
        }
        SettingsChoiceTarget::RendererBackend => match draft.behavior.renderer_backend {
            RendererBackend::Vulkan => 0,
            RendererBackend::Gl => 1,
            RendererBackend::Auto => 2,
        },
    }
}

pub(crate) fn adjust_settings_slider(
    draft: &Config,
    target: SettingsSliderTarget,
    direction: i32,
) -> SettingsChange {
    macro_rules! next {
        ($value:expr, $step:expr, $min:expr, $max:expr) => {
            (($value as f32 + direction as f32 * $step).clamp($min, $max)).round()
        };
    }
    match target {
        SettingsSliderTarget::GradientAngle => {
            SettingsChange::GradientAngle(
                next!(draft.dock.background_angle_deg, 1.0, 0.0, 359.0) as u16
            )
        }
        SettingsSliderTarget::BorderWidth => {
            SettingsChange::BorderWidth(next!(draft.dock.border_width, 1.0, 0.0, 16.0) as u8)
        }
        SettingsSliderTarget::Opacity => {
            SettingsChange::Opacity(next!(draft.dock.opacity_percent, 1.0, 0.0, 100.0) as u8)
        }
        SettingsSliderTarget::IconSize => {
            SettingsChange::IconSize(next!(draft.dock.icon_size, 1.0, 16.0, 256.0) as u16)
        }
        SettingsSliderTarget::Radius => {
            SettingsChange::Radius(next!(draft.dock.corner_radius, 1.0, 0.0, 128.0) as u16)
        }
        SettingsSliderTarget::Spacing => {
            SettingsChange::Spacing(next!(draft.dock.spacing, 1.0, 0.0, 128.0) as u16)
        }
        SettingsSliderTarget::Padding => {
            SettingsChange::Padding(next!(draft.dock.padding, 1.0, 0.0, 128.0) as u16)
        }
        SettingsSliderTarget::Inset => {
            SettingsChange::Inset(next!(draft.dock.inset_px, 1.0, 0.0, 48.0) as u8)
        }
        SettingsSliderTarget::MaximumWidth => {
            SettingsChange::MaxWidth(next!(draft.dock.max_width, 32.0, 320.0, 8192.0) as u16)
        }
        SettingsSliderTarget::HoverScale => {
            SettingsChange::HoverScale(
                next!(draft.dock.hover_scale_percent, 1.0, 100.0, 150.0) as u8
            )
        }
        SettingsSliderTarget::HoverDuration => {
            SettingsChange::HoverDuration(
                next!(draft.dock.hover_animation_ms, 10.0, 0.0, 1000.0) as u16
            )
        }
        SettingsSliderTarget::ShowDelay => {
            SettingsChange::ShowDelay(next!(draft.behavior.show_delay_ms, 10.0, 0.0, 10000.0) as u16)
        }
        SettingsSliderTarget::HideDelay => {
            SettingsChange::HideDelay(next!(draft.behavior.hide_delay_ms, 10.0, 0.0, 60000.0) as u16)
        }
        SettingsSliderTarget::AnimationDuration => SettingsChange::AnimationDuration(next!(
            draft.behavior.animation_duration_ms,
            10.0,
            0.0,
            10000.0
        )
            as u16),
        SettingsSliderTarget::TriggerThickness => SettingsChange::TriggerThickness(next!(
            draft.behavior.trigger_thickness_px,
            1.0,
            1.0,
            64.0
        ) as u8),
    }
}

pub(super) fn settings_choice_row(
    label: &'static str,
    target: SettingsChoiceTarget,
    state: &PickerSpike,
) -> Element<'static, Message> {
    let options = settings_choice_options(target);
    let selected = options.get(selected_settings_choice(&state.settings_draft, target));
    let keyboard_open = state.open_settings_choice == Some(target);
    let highlighted = state.settings_choice_cursor;
    let native = iced::widget::pick_list(options, selected, |option| {
        Message::ChooseSettingsChoice(option.change)
    })
    .width(Length::Fill)
    .padding([6, 8])
    .text_size(11)
    .style(popup_pick_list_style)
    .menu_style(popup_pick_list_menu_style)
    .on_open(Message::FocusSettingsChoice(target));
    let field: Element<'static, Message> =
        AccessiblePickList::new(native, options, keyboard_open, highlighted).into();
    let is_focused = state.settings_focus == Some(SettingsFocusTarget::Choice(target));
    row![
        text(label).size(12).width(Length::Fixed(100.0)),
        container(field)
            .width(Length::Fill)
            .style(move |_theme: &iced::Theme| iced::widget::container::Style {
                border: iced::Border {
                    radius: 8.0.into(),
                    width: if is_focused { 1.0 } else { 0.0 },
                    color: popup_accent_border_color()
                },
                ..Default::default()
            })
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

#[cfg(test)]
mod tests {
    use super::{settings_focus_order, settings_input_id};
    use crate::config::BackgroundMode;
    use crate::{Config, SettingsChoiceTarget, SettingsFocusTarget, SettingsInputTarget};

    #[test]
    fn settings_focus_targets_are_typed_and_follow_visible_controls() {
        let mut config = Config::default();
        let gradient = settings_focus_order(&config);
        assert!(gradient.contains(&SettingsFocusTarget::Input(
            SettingsInputTarget::GradientEndColor
        )));
        assert!(gradient.contains(&SettingsFocusTarget::Choice(
            SettingsChoiceTarget::BackgroundMode
        )));

        config.dock.background_mode = BackgroundMode::Solid;
        let solid = settings_focus_order(&config);
        assert!(!solid.contains(&SettingsFocusTarget::Input(
            SettingsInputTarget::GradientEndColor
        )));
        assert!(!solid.contains(&SettingsFocusTarget::Slider(
            crate::SettingsSliderTarget::GradientAngle
        )));
        assert_eq!(
            settings_input_id(SettingsInputTarget::MonitorConnector),
            "settings-monitor-connector"
        );
    }
}
