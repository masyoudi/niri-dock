use crate::config::PinnedApplicationConfig;
use crate::*;
use std::time::Duration;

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
    (grid_center - PICKER_POPUP_WIDTH / 2.0)
        .clamp(0.0, (surface_width - PICKER_POPUP_WIDTH).max(0.0))
}

pub(crate) fn color_picker_rect(state: &PickerSpike) -> (f32, f32) {
    let surface_height = popup_geometry_height(state) as f32;
    let popup_top = (surface_height
        - dock_height_from_config(&state.config.dock) as f32
        - f32::from(state.config.dock.inset_px)
        - POPUP_SURFACE_EXTRA_HEIGHT as f32)
        .max(0.0);
    let popup_left = picker_anchor_left(state);
    let anchor = state
        .color_picker
        .as_ref()
        .and_then(|picker| picker.anchor)
        .unwrap_or((
            popup_left + PICKER_POPUP_WIDTH / 2.0,
            popup_top + PICKER_POPUP_HEIGHT / 2.0,
        ));
    let left = (anchor.0 - COLOR_PICKER_WIDTH / 2.0).clamp(
        popup_left,
        popup_left + PICKER_POPUP_WIDTH - COLOR_PICKER_WIDTH,
    );
    let top = (anchor.1 - COLOR_PICKER_HEIGHT - 8.0)
        .clamp(0.0, (surface_height - COLOR_PICKER_HEIGHT).max(0.0));
    (left, top)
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
    let (x, dock_y) = state.pointer_position?;
    let dock_height = dock_geometry_height(state) as f32;
    let popup_height = popup_geometry_height(state) as f32;
    let y = dock_y + (popup_height - dock_height).max(0.0);
    let desktop_file = match source {
        DragSource::Pin(desktop_file) => Some(desktop_file),
        DragSource::Running { desktop_file, .. } => desktop_file.as_ref(),
    };
    let running_window_index = match source {
        DragSource::Running { window_id, .. } => state
            .dock_derived
            .window_indices_by_id
            .get(window_id)
            .copied(),
        DragSource::Pin(_) => None,
    };
    let app = desktop_file
        .and_then(|desktop_file| {
            state
                .dock_derived
                .apps_by_desktop_file
                .get(desktop_file.as_str())
                .and_then(|&app_index| state.applications.get(app_index))
        })
        .or_else(|| {
            running_window_index
                .and_then(|index| state.dock_derived.window_app_indices.get(index).copied())
                .flatten()
                .and_then(|app_index| state.applications.get(app_index))
        });
    let resolved_fallback;
    let icon_path = match app.and_then(app_icon_path) {
        Some(path) => Some(path),
        None => {
            resolved_fallback = running_window_index
                .and_then(|index| state.niri_state.windows.get(index))
                .and_then(|window| window.app_id.as_deref())
                .and_then(resolve_icon);
            match resolved_fallback.as_deref() {
                Some(path) => Some(path),
                None => fallback_icon_path(),
            }
        }
    };
    let icon: Element<'_, Message> = icon_path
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
    let top = (y - 25.0).clamp(0.0, (popup_height - 50.0).max(0.0));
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

pub(crate) fn visibility_visuals(state: &PickerSpike) -> (f32, f32) {
    let progress = state.visibility_progress.clamp(0.0, 1.0);
    match state.config.behavior.animation_style {
        config::AnimationStyle::Fade => (progress, 0.0),
        config::AnimationStyle::Slide => (1.0, 1.0 - progress),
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

pub(crate) fn hover_scale(state: &PickerSpike, item: DockHoverItem, now: Instant) -> f32 {
    if let Some(animation) = state.hover_animations.get(&item) {
        animation.interpolate_with(|scale| scale, now)
    } else if state.hovered_item == Some(item) {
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

pub(crate) fn set_hover_target(
    state: &mut PickerSpike,
    target: Option<DockHoverItem>,
    now: Instant,
) {
    if state.hovered_item == target {
        return;
    }
    let duration = Duration::from_millis(u64::from(state.config.dock.hover_animation_ms));
    let old_scale = state
        .hovered_item
        .map(|item| (item, hover_scale(state, item, now)));
    state.hovered_item = None;
    let scale_target = f32::from(state.config.dock.hover_scale_percent) / 100.0;
    if let Some((item, from)) = old_scale {
        state.hover_animations.remove(&item);
        if !duration.is_zero() && (from - 1.0).abs() >= f32::EPSILON {
            state
                .hover_animations
                .insert(item, hover_animation(from, 1.0, duration, now));
        }
    }
    if let Some(item) = target {
        let from = hover_scale(state, item, now);
        state.hover_animations.remove(&item);
        state.hovered_item = Some(item);
        if !duration.is_zero() && (from - scale_target).abs() >= f32::EPSILON {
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
