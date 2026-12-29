use super::widgets::*;
use crate::*;
use iced::advanced::Renderer as _;
use iced::widget::{button, column, container, row, scrollable, slider, text, text_input};

pub(crate) fn settings_view(state: &PickerSpike) -> Element<'_, Message> {
    let draft = &state.settings_draft;
    let mut fields = column![text("Dock appearance").size(16)].spacing(8);
    fields = fields
        .push(settings_color_row(
            "Background",
            ColorTarget::Background,
            &draft.dock.background_color,
        ))
        .push(settings_choice_row(
            "Background mode",
            SettingsChoiceTarget::BackgroundMode,
            state,
            vec![
                (
                    "Solid",
                    SettingsChange::BackgroundMode(BackgroundMode::Solid),
                    draft.dock.background_mode == BackgroundMode::Solid,
                ),
                (
                    "Gradient",
                    SettingsChange::BackgroundMode(BackgroundMode::LinearGradient),
                    draft.dock.background_mode == BackgroundMode::LinearGradient,
                ),
            ],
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
            vec![
                (
                    "Solid",
                    SettingsChange::BorderStyle(BorderStyle::Solid),
                    draft.dock.border_style == BorderStyle::Solid,
                ),
                (
                    "Dashed",
                    SettingsChange::BorderStyle(BorderStyle::Dashed),
                    draft.dock.border_style == BorderStyle::Dashed,
                ),
                (
                    "Dotted",
                    SettingsChange::BorderStyle(BorderStyle::Dotted),
                    draft.dock.border_style == BorderStyle::Dotted,
                ),
                (
                    "Double",
                    SettingsChange::BorderStyle(BorderStyle::Double),
                    draft.dock.border_style == BorderStyle::Double,
                ),
            ],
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
            vec![
                (
                    "Hidden",
                    SettingsChange::Scrollbar(ScrollbarMode::Hidden),
                    draft.dock.scrollbar == ScrollbarMode::Hidden,
                ),
                (
                    "Automatic",
                    SettingsChange::Scrollbar(ScrollbarMode::Automatic),
                    draft.dock.scrollbar == ScrollbarMode::Automatic,
                ),
            ],
        ))
        .push(settings_choice_row(
            "Indicator",
            SettingsChoiceTarget::Indicator,
            state,
            vec![
                (
                    "Dot",
                    SettingsChange::Indicator(IndicatorStyle::Dot),
                    draft.dock.indicator_style == IndicatorStyle::Dot,
                ),
                (
                    "Pill",
                    SettingsChange::Indicator(IndicatorStyle::Pill),
                    draft.dock.indicator_style == IndicatorStyle::Pill,
                ),
                (
                    "Bordered",
                    SettingsChange::Indicator(IndicatorStyle::Bordered),
                    draft.dock.indicator_style == IndicatorStyle::Bordered,
                ),
            ],
        ))
        .push(settings_choice_row(
            "Visibility",
            SettingsChoiceTarget::Visibility,
            state,
            vec![
                (
                    "Auto-hide",
                    SettingsChange::Visibility(VisibilityMode::AutoHide),
                    draft.behavior.visibility == VisibilityMode::AutoHide,
                ),
                (
                    "Always visible",
                    SettingsChange::Visibility(VisibilityMode::AlwaysVisible),
                    draft.behavior.visibility == VisibilityMode::AlwaysVisible,
                ),
            ],
        ))
        .push(settings_choice_row(
            "Animation",
            SettingsChoiceTarget::Animation,
            state,
            vec![
                (
                    "Fade",
                    SettingsChange::Animation(AnimationStyle::Fade),
                    draft.behavior.animation_style == AnimationStyle::Fade,
                ),
                (
                    "Slide",
                    SettingsChange::Animation(AnimationStyle::Slide),
                    draft.behavior.animation_style == AnimationStyle::Slide,
                ),
                (
                    "Fade + slide",
                    SettingsChange::Animation(AnimationStyle::FadeSlide),
                    draft.behavior.animation_style == AnimationStyle::FadeSlide,
                ),
                (
                    "Scale + fade",
                    SettingsChange::Animation(AnimationStyle::ScaleFade),
                    draft.behavior.animation_style == AnimationStyle::ScaleFade,
                ),
            ],
        ))
        .push(settings_choice_row(
            "Workspaces",
            SettingsChoiceTarget::Workspaces,
            state,
            vec![
                (
                    "Active",
                    SettingsChange::Workspace(WorkspaceMode::ActiveWorkspace),
                    draft.behavior.workspace_mode == WorkspaceMode::ActiveWorkspace,
                ),
                (
                    "All",
                    SettingsChange::Workspace(WorkspaceMode::AllWorkspaces),
                    draft.behavior.workspace_mode == WorkspaceMode::AllWorkspaces,
                ),
            ],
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
            text(format!("Config: {}", config_path_display())).size(9),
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

pub(crate) fn settings_choice_options(
    target: SettingsChoiceTarget,
) -> Vec<(&'static str, SettingsChange)> {
    match target {
        SettingsChoiceTarget::BackgroundMode => vec![
            (
                "Solid",
                SettingsChange::BackgroundMode(BackgroundMode::Solid),
            ),
            (
                "Gradient",
                SettingsChange::BackgroundMode(BackgroundMode::LinearGradient),
            ),
        ],
        SettingsChoiceTarget::BorderStyle => vec![
            ("Solid", SettingsChange::BorderStyle(BorderStyle::Solid)),
            ("Dashed", SettingsChange::BorderStyle(BorderStyle::Dashed)),
            ("Dotted", SettingsChange::BorderStyle(BorderStyle::Dotted)),
            ("Double", SettingsChange::BorderStyle(BorderStyle::Double)),
        ],
        SettingsChoiceTarget::Scrollbar => vec![
            ("Hidden", SettingsChange::Scrollbar(ScrollbarMode::Hidden)),
            (
                "Automatic",
                SettingsChange::Scrollbar(ScrollbarMode::Automatic),
            ),
        ],
        SettingsChoiceTarget::Indicator => vec![
            ("Dot", SettingsChange::Indicator(IndicatorStyle::Dot)),
            ("Pill", SettingsChange::Indicator(IndicatorStyle::Pill)),
            (
                "Bordered",
                SettingsChange::Indicator(IndicatorStyle::Bordered),
            ),
        ],
        SettingsChoiceTarget::Visibility => vec![
            (
                "Auto-hide",
                SettingsChange::Visibility(VisibilityMode::AutoHide),
            ),
            (
                "Always visible",
                SettingsChange::Visibility(VisibilityMode::AlwaysVisible),
            ),
        ],
        SettingsChoiceTarget::Animation => vec![
            ("Fade", SettingsChange::Animation(AnimationStyle::Fade)),
            ("Slide", SettingsChange::Animation(AnimationStyle::Slide)),
            (
                "Fade + slide",
                SettingsChange::Animation(AnimationStyle::FadeSlide),
            ),
            (
                "Scale + fade",
                SettingsChange::Animation(AnimationStyle::ScaleFade),
            ),
        ],
        SettingsChoiceTarget::Workspaces => vec![
            (
                "Active",
                SettingsChange::Workspace(WorkspaceMode::ActiveWorkspace),
            ),
            (
                "All",
                SettingsChange::Workspace(WorkspaceMode::AllWorkspaces),
            ),
        ],
    }
}

pub(crate) fn selected_settings_choice(draft: &Config, target: SettingsChoiceTarget) -> usize {
    match target {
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
            AnimationStyle::FadeSlide => 2,
            AnimationStyle::ScaleFade => 3,
        },
        SettingsChoiceTarget::Workspaces => {
            usize::from(draft.behavior.workspace_mode == WorkspaceMode::AllWorkspaces)
        }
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
    choices: Vec<(&'static str, SettingsChange, bool)>,
) -> Element<'static, Message> {
    let options: Vec<_> = choices
        .iter()
        .map(|(label, change, _)| SettingsChoiceOption {
            label,
            change: change.clone(),
        })
        .collect();
    let selected = choices
        .iter()
        .find(|(_, _, selected)| *selected)
        .map(|(label, change, _)| SettingsChoiceOption {
            label,
            change: change.clone(),
        });
    let keyboard_open = state.open_settings_choice == Some(target);
    let highlighted = state.settings_choice_cursor;
    let native = iced::widget::pick_list(options.clone(), selected, |option| {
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

struct AccessiblePickList<'a> {
    content: Element<'a, Message>,
    options: Vec<SettingsChoiceOption>,
    keyboard_open: bool,
    highlighted: usize,
    menu_class: iced::widget::overlay::menu::StyleFn<'static, iced::Theme>,
}

#[derive(Default)]
struct AccessiblePickListState {
    menu: iced::widget::overlay::menu::State,
    hovered_option: Option<usize>,
}

impl<'a> AccessiblePickList<'a> {
    fn new(
        content: impl Into<Element<'a, Message>>,
        options: Vec<SettingsChoiceOption>,
        keyboard_open: bool,
        highlighted: usize,
    ) -> Self {
        Self {
            content: content.into(),
            options,
            keyboard_open,
            highlighted,
            menu_class: Box::new(popup_pick_list_menu_style),
        }
    }
}

impl iced::advanced::Widget<Message, iced::Theme, iced::Renderer> for AccessiblePickList<'_> {
    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        iced::advanced::widget::tree::Tag::of::<AccessiblePickListState>()
    }

    fn state(&self) -> iced::advanced::widget::tree::State {
        iced::advanced::widget::tree::State::new(AccessiblePickListState::default())
    }

    fn children(&self) -> Vec<iced::advanced::widget::Tree> {
        vec![iced::advanced::widget::Tree::new(self.content.as_widget())]
    }

    fn diff(&self, tree: &mut iced::advanced::widget::Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> iced::Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        renderer: &iced::Renderer,
        limits: &iced::advanced::layout::Limits,
    ) -> iced::advanced::layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn update(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        event: &iced::Event,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        viewport: &iced::Rectangle,
    ) {
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &iced::advanced::widget::Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &iced::Rectangle,
    ) {
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'_>,
        cursor: iced::advanced::mouse::Cursor,
        viewport: &iced::Rectangle,
        renderer: &iced::Renderer,
    ) -> iced::advanced::mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn operate(
        &mut self,
        tree: &mut iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &iced::Rectangle,
        translation: iced::Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        if self.keyboard_open {
            let state = tree.state.downcast_mut::<AccessiblePickListState>();
            state.hovered_option = Some(self.highlighted.min(self.options.len().saturating_sub(1)));
            let bounds = layout.bounds();
            let menu = iced::widget::overlay::menu::Menu::new(
                &mut state.menu,
                &self.options,
                &mut state.hovered_option,
                |option| Message::ChooseSettingsChoice(option.change),
                None,
                &self.menu_class,
            )
            .width(bounds.width)
            .padding([4, 4])
            .text_size(11);
            Some(menu.overlay(
                layout.position() + translation,
                *viewport,
                bounds.height,
                Length::Shrink,
            ))
        } else {
            self.content.as_widget_mut().overlay(
                &mut tree.children[0],
                layout,
                renderer,
                viewport,
                translation,
            )
        }
    }
}

impl<'a> From<AccessiblePickList<'a>> for Element<'a, Message> {
    fn from(widget: AccessiblePickList<'a>) -> Self {
        Element::new(widget)
    }
}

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
            iced::advanced::mouse::Interaction::Pointer
        } else {
            iced::advanced::mouse::Interaction::None
        }
    }
}

impl<'a> From<ColorPickerSwatch> for Element<'a, Message> {
    fn from(widget: ColorPickerSwatch) -> Self {
        Element::new(widget)
    }
}

pub(super) fn color_setting_change(target: ColorTarget, value: String) -> SettingsChange {
    match target {
        ColorTarget::Background => SettingsChange::BackgroundColor(value),
        ColorTarget::GradientEnd => SettingsChange::GradientEndColor(value),
        ColorTarget::Border => SettingsChange::BorderColor(value),
    }
}

pub(crate) fn color_picker_view(picker: &ColorPickerState) -> Element<'_, Message> {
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

pub(crate) struct PillBorderCanvas {
    pub(super) style: BorderStyle,
    pub(super) width: f32,
    pub(super) color: Color,
    pub(super) radius: f32,
}

impl iced::widget::canvas::Program<Message> for PillBorderCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry> {
        use iced::widget::canvas::{Frame, LineCap, LineDash, LineJoin, Path, Stroke};
        use iced::{Point, Size};

        if self.width <= 0.0 {
            return Vec::new();
        }
        let mut frame = Frame::new(renderer, bounds.size());
        let (stroke_width, offsets): (f32, Vec<f32>) = if self.style == BorderStyle::Double {
            let stroke = (self.width / 3.0).max(0.5);
            (stroke, vec![stroke / 2.0, self.width - stroke / 2.0])
        } else {
            (self.width, vec![self.width / 2.0])
        };
        let dash = match self.style {
            BorderStyle::Dashed => vec![stroke_width * 3.0, stroke_width * 2.0],
            BorderStyle::Dotted => vec![stroke_width * 0.01, stroke_width * 2.0],
            _ => Vec::new(),
        };
        for inset in offsets {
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
                    segments: &dash,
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
        vec![frame.into_geometry()]
    }
}

impl iced::widget::canvas::Program<Message> for SaturationValueCanvas {
    type State = bool;

    fn update(
        &self,
        dragging: &mut Self::State,
        event: &iced::widget::canvas::Event,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> Option<iced::widget::canvas::Action<Message>> {
        use iced::widget::canvas::{Action, Event};

        match event {
            Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) => {
                let position = cursor.position_in(bounds)?;
                *dragging = true;
                Some(
                    Action::publish(Message::ColorSvChanged {
                        saturation: (position.x / bounds.width.max(1.0)).clamp(0.0, 1.0),
                        value: (1.0 - position.y / bounds.height.max(1.0)).clamp(0.0, 1.0),
                    })
                    .and_capture(),
                )
            }
            Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left))
                if *dragging =>
            {
                *dragging = false;
                Some(Action::capture())
            }
            Event::Mouse(iced::mouse::Event::CursorMoved { .. }) if *dragging => {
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
        _dragging: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<iced::widget::canvas::Geometry> {
        use iced::widget::canvas::{self, Frame, Path};
        use iced::{Point, Size};

        let size = bounds.size();
        let mut frame = Frame::new(renderer, size);
        let hue_color = config_color(&hsva_to_hex(self.hue, 1.0, 1.0, 1.0));
        frame.fill_rectangle(Point::ORIGIN, size, hue_color);
        let white = canvas::gradient::Linear::new(Point::ORIGIN, Point::new(size.width, 0.0))
            .add_stop(0.0, Color::WHITE)
            .add_stop(1.0, Color::TRANSPARENT);
        frame.fill_rectangle(Point::ORIGIN, size, white);
        let black = canvas::gradient::Linear::new(Point::ORIGIN, Point::new(0.0, size.height))
            .add_stop(0.0, Color::TRANSPARENT)
            .add_stop(1.0, Color::BLACK);
        frame.fill_rectangle(Point::ORIGIN, size, black);
        let x = self.saturation * size.width;
        let y = (1.0 - self.value) * size.height;
        frame.fill(&Path::circle(Point::new(x, y), 7.0), Color::WHITE);
        frame.fill(&Path::circle(Point::new(x, y), 4.0), Color::BLACK);
        frame.stroke_rectangle(
            Point::ORIGIN,
            Size::new(size.width, size.height),
            iced::widget::canvas::Stroke::default()
                .with_color(Color::from_rgba(1.0, 1.0, 1.0, 0.65)),
        );
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _dragging: &Self::State,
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
