use super::popups::popup_frame;
use super::settings::settings_view;
use super::theme::{
    popup_app_row_style, popup_app_select_button_style, popup_ghost_button_style,
    popup_inset_color, popup_muted_text_color, popup_scrollbar, popup_scrollbar_style,
    popup_tab_style, popup_text_input_style, popup_tooltip_style,
};
use crate::app::CachedIconHandle;
use crate::*;
use iced::widget::{
    Space, button, column, container, row, scrollable, stack, text, text_input, tooltip,
};
use std::sync::OnceLock;

pub(crate) const PICKER_ROW_PITCH: f32 = 40.0;
const PICKER_OVERSCAN_ROWS: usize = 3;
static LAUNCH_ICON: OnceLock<iced::widget::svg::Handle> = OnceLock::new();
static PIN_ICON: OnceLock<iced::widget::svg::Handle> = OnceLock::new();
static SEARCH_ICON: OnceLock<iced::widget::svg::Handle> = OnceLock::new();
static FALLBACK_APP_ICON: OnceLock<Option<CachedIconHandle>> = OnceLock::new();

fn launch_icon() -> iced::widget::svg::Handle {
    LAUNCH_ICON
        .get_or_init(|| {
            iced::widget::svg::Handle::from_memory(include_bytes!("../../assets/launch.svg"))
        })
        .clone()
}

fn pin_icon() -> iced::widget::svg::Handle {
    PIN_ICON
        .get_or_init(|| {
            iced::widget::svg::Handle::from_memory(include_bytes!("../../assets/pin.svg"))
        })
        .clone()
}

fn search_icon() -> iced::widget::svg::Handle {
    SEARCH_ICON
        .get_or_init(|| {
            iced::widget::svg::Handle::from_memory(include_bytes!("../../assets/search.svg"))
        })
        .clone()
}

fn fallback_app_icon() -> Option<CachedIconHandle> {
    FALLBACK_APP_ICON
        .get_or_init(|| fallback_icon_path().map(cached_icon_handle))
        .clone()
}

pub(crate) fn ellipsize_name(name: &str, max_chars: usize) -> String {
    let mut chars = name.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{prefix}…")
    } else {
        prefix
    }
}

pub(super) fn picker_view(state: &PickerSpike) -> Element<'_, Message> {
    let tabs = container(
        row![
            button(text("Applications").size(12))
                .on_press(Message::ShowApplications)
                .padding([6, 9])
                .style(popup_tab_style(!state.settings_open)),
            button(text("Settings").size(12))
                .on_press(Message::ShowSettings)
                .padding([6, 9])
                .style(popup_tab_style(state.settings_open)),
        ]
        .spacing(3),
    )
    .width(Length::Fill)
    .padding(3)
    .style(|_theme: &iced::Theme| iced::widget::container::Style {
        background: Some(iced::Background::Color(popup_inset_color())),
        border: iced::Border {
            radius: 11.0.into(),
            ..Default::default()
        },
        ..Default::default()
    });
    let tabs_section = container(tabs).width(Length::Fill).padding(Padding {
        top: 14.0,
        right: 14.0,
        bottom: 10.0,
        left: 14.0,
    });

    let content: Element<'_, Message> = if state.settings_open {
        settings_view(state)
    } else {
        let filtered = &state.filtered_application_indices;
        let has_matches = !filtered.is_empty();
        let first = ((state.picker_scroll_offset / PICKER_ROW_PITCH).floor() as usize)
            .saturating_sub(PICKER_OVERSCAN_ROWS)
            .min(filtered.len());
        let visible = (state.picker_viewport_height / PICKER_ROW_PITCH).ceil() as usize
            + PICKER_OVERSCAN_ROWS * 2;
        let end = first.saturating_add(visible).min(filtered.len());
        let entries = filtered
            .iter()
            .enumerate()
            .skip(first)
            .take(end.saturating_sub(first))
            .fold(
                column![Space::new().height(iced::Pixels(first as f32 * PICKER_ROW_PITCH))],
                |list, (index, &app_index)| {
                    let name = &state.applications[app_index];
                    let launching = state.is_launching(&name.desktop_file);
                    let app_icon: Element<'_, Message> = app_icon_path(name)
                        .map(cached_icon_handle)
                        .or_else(fallback_app_icon)
                        .map(|handle| {
                            icon_handle_element(handle, 24.0, if launching { 0.55 } else { 1.0 })
                        })
                        .unwrap_or_else(|| text(" ").width(Length::Fixed(24.0)).into());
                    let launch_icon: Element<'_, Message> = iced::widget::svg(launch_icon())
                        .width(Length::Fixed(16.0))
                        .height(Length::Fixed(16.0))
                        .into();
                    let pin_icon: Element<'_, Message> = iced::widget::svg(pin_icon())
                        .width(Length::Fixed(16.0))
                        .height(Length::Fixed(16.0))
                        .into();
                    let is_pinned = state
                        .dock_derived
                        .matching_window_indices
                        .contains_key(name.desktop_file.as_str());
                    let launch_action: Element<'_, Message> = if launching {
                        container(text("Launching…").size(10).style(|_theme| {
                            iced::widget::text::Style {
                                color: Some(popup_muted_text_color()),
                            }
                        }))
                        .padding(Padding {
                            left: 5.0,
                            right: 5.0,
                            ..Padding::ZERO
                        })
                        .align_y(Alignment::Center)
                        .into()
                    } else {
                        tooltip(
                            button(launch_icon)
                                .on_press(Message::LaunchPickerApplication(
                                    name.desktop_file.clone(),
                                ))
                                .padding(5)
                                .style(popup_ghost_button_style),
                            text("Launch application").size(11),
                            tooltip::Position::Top,
                        )
                        .gap(8)
                        .padding(8)
                        .style(popup_tooltip_style)
                        .into()
                    };
                    let pin_action = tooltip(
                        button(pin_icon)
                            .on_press(Message::TogglePin(name.desktop_file.clone()))
                            .padding(5)
                            .style(popup_ghost_button_style),
                        text(if is_pinned {
                            "Unpin application"
                        } else {
                            "Pin application"
                        })
                        .size(11),
                        tooltip::Position::Top,
                    )
                    .gap(8)
                    .padding(8)
                    .style(popup_tooltip_style);
                    let selected = index == state.selected;
                    let hovered = state.hovered_application == Some(index);
                    let item = iced::widget::mouse_area(
                        container(
                            row![
                                button(
                                    row![
                                        app_icon,
                                        text(name.display_name.as_str())
                                            .size(13)
                                            .width(Length::Fill)
                                            .wrapping(iced::widget::text::Wrapping::None)
                                    ]
                                    .spacing(9)
                                    .align_y(Alignment::Center)
                                )
                                .width(Length::Fill)
                                .padding([4, 8])
                                .style(popup_app_select_button_style)
                                .on_press(Message::SelectApplication(name.desktop_file.clone())),
                                launch_action,
                                pin_action,
                            ]
                            .spacing(2)
                            .align_y(Alignment::Center),
                        )
                        .width(Length::Fill)
                        .height(Length::Fixed(PICKER_ROW_PITCH))
                        .padding([0, 4])
                        .align_y(Alignment::Center)
                        .style(move |_theme| popup_app_row_style(selected, hovered)),
                    )
                    .on_enter(Message::ApplicationItemHovered(index))
                    .on_exit(Message::ApplicationItemHoverLeft(index));
                    list.push(item)
                },
            )
            .push(Space::new().height(iced::Pixels(
                filtered.len().saturating_sub(end) as f32 * PICKER_ROW_PITCH,
            )));
        let entries: Element<'_, Message> = if has_matches {
            entries.into()
        } else {
            container(
                column![
                    text("No applications found").size(14),
                    text("Try another name or search term.").size(11),
                ]
                .spacing(5)
                .align_x(Alignment::Center),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .into()
        };
        let search_icon: Element<'_, Message> = iced::widget::svg(search_icon())
            .width(Length::Fixed(18.0))
            .height(Length::Fixed(18.0))
            .into();
        let search = stack![
            text_input("Search applications", &state.query)
                .id("picker-search")
                .on_input(Message::QueryChanged)
                .size(13)
                .padding(Padding {
                    left: 36.0,
                    right: 10.0,
                    top: 6.0,
                    bottom: 6.0
                })
                .style(popup_text_input_style),
            container(search_icon)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Start)
                .align_y(Alignment::Center)
                .padding(Padding {
                    left: 12.0,
                    ..Padding::ZERO
                }),
        ]
        .width(Length::Fill);
        let search_section = container(search).width(Length::Fill).padding(Padding {
            left: 14.0,
            right: 14.0,
            bottom: 10.0,
            ..Padding::ZERO
        });
        let application_list =
            scrollable(container(entries).width(Length::Fill).padding(Padding {
                top: 2.0,
                right: 14.0,
                bottom: 14.0,
                left: 14.0,
            }))
            .direction(scrollable::Direction::Vertical(popup_scrollbar()))
            .id(APP_LIST_ID)
            .height(Length::Fill)
            .width(Length::Fill)
            .spacing(2)
            .on_scroll(|viewport| Message::PickerScrollChanged {
                offset: viewport.absolute_offset().y,
                viewport_height: viewport.bounds().height,
            })
            .style(popup_scrollbar_style);
        let application_list_section = container(application_list)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                bottom: 8.0,
                ..Padding::ZERO
            })
            .clip(true);
        column![search_section, application_list_section]
            .spacing(0)
            .height(Length::Fill)
            .into()
    };
    popup_frame(
        column![tabs_section, content]
            .spacing(0)
            .height(Length::Fill),
        PICKER_POPUP_WIDTH,
        PICKER_POPUP_HEIGHT,
    )
}
