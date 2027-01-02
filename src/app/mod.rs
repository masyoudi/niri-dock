mod dock;
mod pointer;
mod popup;
mod state;
mod subscriptions;
mod visibility;

pub(crate) use pointer::{new_pointer_filter, redraw_scope};
pub(crate) use state::{matching_window_for_pin, unpinned_running_window_indices};
pub(crate) use subscriptions::subscription;

use self::pointer::{SharedPointerFilter, sync_pointer_filter};
use self::state::{
    apply_settings_draft, edit_settings_draft, rebuild_dock_derived, visibility_animation,
};
use crate::config::{Config, Position, VisibilityMode};
use crate::ipc::DockCommand;
use crate::ui::config_color;
use crate::*;
use iced::time::Instant;
use iced::widget::{image, operation, scrollable};
use iced_exwlshell::to_exwlshell_message;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

pub(super) const LAUNCH_GUARD: Duration = Duration::from_secs(6);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct DesktopApp {
    pub(super) name: String,
    pub(super) display_name: String,
    pub(super) search_name: String,
    pub(super) desktop_file: String,
    pub(super) search_desktop_file: String,
    pub(super) icon_path: Option<PathBuf>,
    pub(super) matching_app_ids: Vec<String>,
}

#[derive(Debug, Clone)]
pub(super) enum CachedIconHandle {
    Image(image::Handle),
    Svg(iced::widget::svg::Handle),
}

#[derive(Debug, Default)]
pub(super) struct DockDerivedState {
    pub(super) apps_by_desktop_file: HashMap<String, usize>,
    pub(super) apps_by_id: HashMap<String, usize>,
    pub(super) window_indices_by_id: HashMap<u64, usize>,
    pub(super) window_app_indices: Vec<Option<usize>>,
    pub(super) matching_window_indices: HashMap<String, Option<usize>>,
    pub(super) unpinned_window_indices: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum ContextTarget {
    Pin(String),
    Window {
        id: u64,
        desktop_file: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum DockHoverItem {
    AppsGrid,
    Pin(usize),
    Window(u64),
}

#[derive(Debug, Clone)]
pub(super) enum DragSource {
    Pin(String),
    Running {
        desktop_file: Option<String>,
        window_id: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ColorTarget {
    Background,
    GradientEnd,
    Border,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SettingsFocusTarget {
    Input(SettingsInputTarget),
    Choice(SettingsChoiceTarget),
    Slider(SettingsSliderTarget),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SettingsInputTarget {
    BackgroundColor,
    GradientEndColor,
    BorderColor,
    MonitorConnector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SettingsChoiceTarget {
    Position,
    BackgroundMode,
    BorderStyle,
    Scrollbar,
    Indicator,
    Visibility,
    Animation,
    Workspaces,
    RendererBackend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SettingsSliderTarget {
    GradientAngle,
    BorderWidth,
    Opacity,
    IconSize,
    Radius,
    Spacing,
    Padding,
    Inset,
    MaximumWidth,
    HoverScale,
    HoverDuration,
    ShowDelay,
    HideDelay,
    AnimationDuration,
    TriggerThickness,
}

#[derive(Debug, Clone)]
pub(super) struct ColorPickerState {
    pub(super) target: ColorTarget,
    pub(super) anchor: Option<(f32, f32)>,
    pub(super) hue: f32,
    pub(super) saturation: f32,
    pub(super) value: f32,
    pub(super) alpha: f32,
    pub(super) hex_input: String,
}

#[derive(Debug, Clone)]
pub(super) enum SettingsChange {
    Position(Position),
    BackgroundColor(String),
    BackgroundMode(BackgroundMode),
    GradientEndColor(String),
    GradientAngle(u16),
    BorderWidth(u8),
    BorderStyle(BorderStyle),
    BorderColor(String),
    Opacity(u8),
    IconSize(u16),
    Radius(u16),
    Spacing(u16),
    Padding(u16),
    Inset(u8),
    MaxWidth(u16),
    HoverScale(u8),
    HoverDuration(u16),
    Scrollbar(ScrollbarMode),
    Indicator(IndicatorStyle),
    Visibility(VisibilityMode),
    Animation(AnimationStyle),
    Workspace(WorkspaceMode),
    RendererBackend(RendererBackend),
    ShowDelay(u16),
    HideDelay(u16),
    AnimationDuration(u16),
    TriggerThickness(u8),
    Monitor(Option<String>),
}

#[derive(Debug, Clone)]
pub(super) struct SettingsChoiceOption {
    pub(super) label: &'static str,
    pub(super) change: SettingsChange,
}

impl PartialEq for SettingsChoiceOption {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label
    }
}

impl Eq for SettingsChoiceOption {}

impl std::fmt::Display for SettingsChoiceOption {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.label)
    }
}

pub(super) fn normalize_app_id(value: &str) -> String {
    value
        .chars()
        .filter(|character| !matches!(character, '_' | '-' | '/') && !character.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

impl DesktopApp {
    pub(super) fn matches_query(&self, query: &str) -> bool {
        self.search_name.contains(query) || self.search_desktop_file.contains(query)
    }

    pub(super) fn matches_app_id(&self, app_id: &str) -> bool {
        let normalized = normalize_app_id(app_id);
        self.matching_app_ids.iter().any(|known| {
            known.eq_ignore_ascii_case(app_id) || normalize_app_id(known) == normalized
        })
    }
}

pub(super) struct PickerSpike {
    pub(super) applications: Vec<DesktopApp>,
    pub(super) filtered_application_indices: Vec<usize>,
    pub(super) config: Config,
    pub(super) settings_draft: Config,
    pub(super) settings_status: Option<String>,
    pub(super) settings_focus: Option<SettingsFocusTarget>,
    pub(super) open_settings_choice: Option<SettingsChoiceTarget>,
    pub(super) settings_choice_cursor: usize,
    pub(super) color_picker: Option<ColorPickerState>,
    pub(super) niri_state: Arc<niri::NiriState>,
    pub(super) query: String,
    pub(super) settings_open: bool,
    pub(super) selected: usize,
    pub(super) hovered_application: Option<usize>,
    pub(super) opacity: f32,
    pub(super) icon_size: f32,
    pub(super) dock_background_color: Color,
    pub(super) dock_background_end_color: Color,
    pub(super) dock_border_color: Color,
    pub(super) auto_hide: bool,
    pub(super) forced_visible: bool,
    pub(super) forced_hidden: bool,
    pub(super) picker_open: bool,
    pub(super) dock_visible: bool,
    pub(super) pointer_inside_trigger: bool,
    pub(super) pointer_inside_dock: bool,
    pub(super) pointer_position: Option<(f32, f32)>,
    pub(super) show_generation: u64,
    pub(super) hide_generation: u64,
    pub(super) surface_id: Option<iced::window::Id>,
    pub(super) popup_surface_id: Option<iced::window::Id>,
    pub(super) popup_surface_ready: bool,
    pub(super) pending_popup_focus: Option<&'static str>,
    pub(super) popup_pointer_position: Option<(f32, f32)>,
    pub(super) pointer_surface: Option<iced::window::Id>,
    pub(super) dock_scroll_offset: f32,
    pub(super) picker_scroll_offset: f32,
    pub(super) picker_viewport_height: f32,
    pub(super) pill_width: u32,
    pub(super) pill_height: u32,
    pub(super) surface_width: u32,
    pub(super) surface_height: u32,
    pub(super) visibility_progress: f32,
    pub(super) applications_loaded: bool,
    pub(super) warmup_ready: bool,
    pub(super) visibility_animation: iced::animation::Animation<bool>,
    pub(super) context_target: Option<ContextTarget>,
    pub(super) context_anchor: Option<(f32, f32)>,
    pub(super) hovered_item: Option<DockHoverItem>,
    pub(super) hover_animations: HashMap<DockHoverItem, iced::animation::Animation<f32>>,
    pub(super) drag_source: Option<DragSource>,
    pub(super) drag_start: Option<(f32, f32)>,
    pub(super) drag_target: Option<usize>,
    pub(super) launch_started: HashMap<String, Instant>,
    pub(super) pending_config_reload: Option<Config>,
    pub(super) dock_derived: DockDerivedState,
    pointer_filter: SharedPointerFilter,
}

impl PickerSpike {
    pub(super) fn new(
        config: Config,
        settings_status: Option<String>,
        pointer_filter: SharedPointerFilter,
    ) -> Self {
        let opacity = f32::from(config.dock.opacity_percent);
        let icon_size = f32::from(config.dock.icon_size);
        let dock_background_color = config_color(&config.dock.background_color);
        let dock_background_end_color = config_color(&config.dock.background_end_color);
        let dock_border_color = config_color(&config.dock.border_color);
        let auto_hide = config.behavior.visibility == VisibilityMode::AutoHide;
        let niri_state = Arc::new(niri::NiriState::default());
        let dock_visible = !auto_hide;
        let visibility_animation =
            visibility_animation(dock_visible, config.behavior.animation_duration_ms);
        let mut state = Self {
            applications: Vec::new(),
            filtered_application_indices: Vec::new(),
            settings_draft: config.clone(),
            settings_status,
            settings_focus: None,
            open_settings_choice: None,
            settings_choice_cursor: 0,
            color_picker: None,
            config,
            niri_state,
            query: String::new(),
            settings_open: false,
            selected: 0,
            hovered_application: None,
            opacity,
            icon_size,
            dock_background_color,
            dock_background_end_color,
            dock_border_color,
            auto_hide,
            forced_visible: false,
            forced_hidden: false,
            picker_open: false,
            dock_visible,
            pointer_inside_trigger: false,
            pointer_inside_dock: false,
            pointer_position: None,
            show_generation: 0,
            hide_generation: 0,
            surface_id: None,
            popup_surface_id: None,
            popup_surface_ready: false,
            pending_popup_focus: None,
            popup_pointer_position: None,
            pointer_surface: None,
            dock_scroll_offset: 0.0,
            picker_scroll_offset: 0.0,
            picker_viewport_height: 360.0,
            pill_width: 0,
            pill_height: 0,
            surface_width: 0,
            surface_height: 0,
            visibility_progress: if dock_visible { 1.0 } else { 0.0 },
            applications_loaded: false,
            warmup_ready: false,
            visibility_animation,
            context_target: None,
            context_anchor: None,
            hovered_item: None,
            hover_animations: HashMap::new(),
            drag_source: None,
            drag_start: None,
            drag_target: None,
            launch_started: HashMap::new(),
            pending_config_reload: None,
            dock_derived: DockDerivedState::default(),
            pointer_filter,
        };
        rebuild_dock_derived(&mut state);
        sync_pointer_filter(&state);
        state
    }

    pub(crate) fn set_initial_forced_visible(&mut self) {
        self.forced_visible = true;
        self.dock_visible = true;
        self.visibility_progress = 1.0;
        self.visibility_animation =
            visibility_animation(true, self.config.behavior.animation_duration_ms);
    }

    pub(super) fn has_active_launch(&self, now: Instant) -> bool {
        self.launch_started
            .values()
            .any(|started| now.saturating_duration_since(*started) < LAUNCH_GUARD)
    }

    pub(crate) fn is_launching(&self, desktop_file: &str) -> bool {
        self.launch_started
            .get(desktop_file)
            .is_some_and(|started| {
                Instant::now().saturating_duration_since(*started) < LAUNCH_GUARD
            })
    }
}

#[to_exwlshell_message]
#[derive(Debug, Clone)]
pub(super) enum Message {
    ApplicationsLoaded(Vec<DesktopApp>),
    QueryChanged(String),
    SelectApplication(String),
    ApplicationItemHovered(usize),
    ApplicationItemHoverLeft(usize),
    LaunchPickerApplication(String),
    ActivateDockApplication(String),
    LaunchNewWindow(String),
    TogglePin(String),
    ShowPinMenu(String),
    ShowWindowMenu {
        id: u64,
        desktop_file: Option<String>,
    },
    BeginDrag(DragSource),
    EndDrag {
        id: iced::window::Id,
        position: Option<(f32, f32)>,
    },
    ShowApplications,
    ShowSettings,
    FocusNext,
    FocusPrevious,
    MoveSettingsFocus(i32),
    FocusSettingsChoice(SettingsChoiceTarget),
    OpenFocusedSettingsChoice,
    MoveSettingsChoice(i32),
    ActivateSettingsChoice,
    ChooseSettingsChoice(SettingsChange),
    EscapePressed,
    SettingsSliderHovered(SettingsSliderTarget),
    AdjustSettingsSlider(i32),
    MoveSelection(i32),
    ActivateSelection,
    EditSettings(SettingsChange),
    ApplySettings,
    ResetSettings,
    OpenColorPickerAt {
        target: ColorTarget,
        anchor: (f32, f32),
    },
    CloseColorPicker,
    ColorHueChanged(f32),
    ColorSvChanged {
        saturation: f32,
        value: f32,
    },
    ColorAlphaChanged(f32),
    ColorHexChanged(String),
    PointerEntered(iced::window::Id),
    PointerLeft(iced::window::Id),
    PointerMoved {
        id: iced::window::Id,
        x: f32,
        y: f32,
    },
    ShowAfterDelay {
        generation: u64,
        id: iced::window::Id,
    },
    HideAfterDelay {
        generation: u64,
        id: iced::window::Id,
    },
    TogglePicker,
    ClosePicker,
    OutsideClick {
        id: iced::window::Id,
        status: iced::event::Status,
        position: Option<(f32, f32)>,
    },
    CloseWindow(u64),
    FocusWindow(u64),
    ShellCreated(iced::window::Id),
    WindowClosed(iced::window::Id),
    IpcActionFinished(Result<(), String>),
    NiriUpdate(niri::IpcUpdate),
    DockCommand(DockCommand),
    LaunchGuardTick,
    ConfigFileChanged(Result<Config, String>),
    DockScrollChanged(f32),
    DockScrollTo(f32),
    PickerScrollChanged {
        offset: f32,
        viewport_height: f32,
    },
    DockWheel {
        id: iced::window::Id,
        delta: f32,
    },
    PillMeasured {
        width: u32,
        height: u32,
    },
    SurfaceMeasured {
        width: u32,
        height: u32,
    },
    AnimationTick(Instant),
    DockItemHovered(DockHoverItem),
    DockItemHoverLeft,
}

pub(super) fn update(state: &mut PickerSpike, message: Message) -> Task<Message> {
    let previous_dock_height = dock_surface_height(state);
    let previous_position = state.config.dock.position;
    let previous_popup_metric = popup_surface_metric(state);
    let previous_popup_blocks = popup_blocks_input(state);

    let mut task = update_message(state, message);
    if !state.settings_open {
        task = Task::batch([task, state::apply_pending_config_reload(state)]);
    }

    let dock_height = dock_surface_height(state);
    let position = state.config.dock.position;
    if (previous_dock_height != dock_height || previous_position != position)
        && let Some(id) = state.surface_id
    {
        task = Task::batch([
            task,
            Task::done(Message::LayoutChange {
                id,
                anchor: dock_anchor(position),
                size: dock_layer_size(position, dock_height),
            }),
        ]);
    }

    let popup_metric = popup_surface_metric(state);
    let popup_blocks = popup_blocks_input(state);
    if popup_surface_needed(state) {
        if state.popup_surface_id.is_none() {
            let id = iced::window::Id::unique();
            state.popup_surface_id = Some(id);
            state.popup_surface_ready = false;
            state.popup_pointer_position = None;
            let settings = popup_layer_settings(state);
            sync_pointer_filter(state);
            return Task::batch([task, Task::done(Message::NewLayerShell { settings, id })]);
        }
        if let Some(id) = state.popup_surface_id
            && state.popup_surface_ready
        {
            if previous_popup_metric != popup_metric || previous_position != position {
                task = Task::batch([
                    task,
                    Task::done(Message::LayoutChange {
                        id,
                        anchor: popup_anchor(position),
                        size: popup_layer_size(state),
                    }),
                    Task::done(popup_input_region_message(id, state)),
                ]);
            } else if previous_popup_blocks != popup_blocks {
                task = Task::batch([
                    task,
                    Task::done(popup_input_region_message(id, state)),
                    Task::done(Message::KeyboardInteractivityChange {
                        id,
                        keyboard_interactivity: popup_keyboard_interactivity(state),
                    }),
                ]);
            }
        }
    } else if let Some(id) = state.popup_surface_id.take() {
        state.popup_surface_ready = false;
        state.pending_popup_focus = None;
        state.popup_pointer_position = None;
        if state.pointer_surface == Some(id) {
            state.pointer_surface = None;
        }
        task = Task::batch([task, Task::done(Message::RemoveWindow(id))]);
    }
    sync_pointer_filter(state);
    task
}

fn update_message(state: &mut PickerSpike, message: Message) -> Task<Message> {
    match message {
        Message::ShellCreated(id) => return visibility::shell_created(state, id),
        Message::WindowClosed(id) => visibility::window_closed(state, id),
        Message::PointerEntered(id) => return visibility::pointer_entered(state, id),
        Message::PointerLeft(id) => return visibility::pointer_left(state, id),
        Message::PointerMoved { id, x, y } => return visibility::pointer_moved(state, id, x, y),
        Message::ShowAfterDelay { generation, id } => {
            return visibility::show_after_delay(state, generation, id);
        }
        Message::HideAfterDelay { generation, id } => {
            return visibility::hide_after_delay(state, generation, id);
        }
        Message::AnimationTick(now) => return visibility::animation_tick(state, now),
        Message::OutsideClick {
            id,
            status,
            position,
        } => return visibility::outside_click(state, id, status, position),
        Message::PillMeasured { width, height } => {
            return visibility::pill_measured(state, width, height);
        }
        Message::SurfaceMeasured { width, height } => {
            return visibility::surface_measured(state, width, height);
        }
        Message::ActivateDockApplication(desktop_file) => {
            return dock::activate_dock_application(state, desktop_file);
        }
        Message::LaunchPickerApplication(desktop_file) | Message::LaunchNewWindow(desktop_file) => {
            return dock::launch_and_close(state, desktop_file);
        }
        Message::ShowPinMenu(desktop_file) => {
            return dock::show_context_menu(state, ContextTarget::Pin(desktop_file));
        }
        Message::ShowWindowMenu { id, desktop_file } => {
            return dock::show_context_menu(state, ContextTarget::Window { id, desktop_file });
        }
        Message::BeginDrag(source) => dock::begin_drag(state, source),
        Message::EndDrag { id, position } => return dock::end_drag(state, id, position),
        Message::TogglePin(desktop_file) => return dock::toggle_pin(state, desktop_file),
        Message::DockItemHovered(id) => dock::hover_dock_item(state, Some(id)),
        Message::DockItemHoverLeft => dock::hover_dock_item(state, None),
        Message::FocusWindow(id) => return dock::focus_window(id),
        Message::CloseWindow(id) => return dock::close_window(state, id),
        Message::IpcActionFinished(Err(error)) => {
            eprintln!("Niri IPC action failed: {error}");
        }
        Message::IpcActionFinished(Ok(())) => {}
        Message::NiriUpdate(update) => return dock::handle_niri_update(state, update),
        Message::DockCommand(command) => return visibility::dock_command(state, command),
        Message::LaunchGuardTick => dock::launch_guard_tick(state),
        Message::ConfigFileChanged(result) => {
            return state::config_file_changed(state, result);
        }
        Message::DockScrollChanged(offset) => state.dock_scroll_offset = offset,
        Message::DockScrollTo(offset) => {
            let vertical = crate::layout::dock_is_vertical(state.config.dock.position);
            return operation::scroll_to::<Message>(
                "dock-scroll",
                scrollable::AbsoluteOffset {
                    x: if vertical { 0.0 } else { offset },
                    y: if vertical { offset } else { 0.0 },
                },
            );
        }
        Message::DockWheel { id, delta } => return dock::dock_wheel(state, id, delta),
        Message::ApplicationsLoaded(applications) => {
            popup::applications_loaded(state, applications)
        }
        Message::QueryChanged(query) => return popup::query_changed(state, query),
        Message::ApplicationItemHovered(index) => state.hovered_application = Some(index),
        Message::ApplicationItemHoverLeft(index) => {
            if state.hovered_application == Some(index) {
                state.hovered_application = None;
            }
        }
        Message::SelectApplication(name) => return popup::select_application(state, name),
        Message::PickerScrollChanged {
            offset,
            viewport_height,
        } => {
            state.picker_scroll_offset = offset;
            state.picker_viewport_height = viewport_height.max(1.0);
        }
        Message::TogglePicker => return popup::toggle_picker(state),
        Message::ClosePicker => return popup::close_picker(state),
        Message::EscapePressed => return popup::escape_pressed(state),
        Message::ShowApplications => return popup::show_applications(state),
        Message::ShowSettings => return popup::show_settings(state),
        Message::EditSettings(change) => edit_settings_draft(state, change),
        Message::ApplySettings => return apply_settings_draft(state),
        Message::ResetSettings => popup::reset_settings(state),
        Message::OpenColorPickerAt { target, anchor } => {
            return popup::open_color_picker_at(state, target, anchor);
        }
        Message::CloseColorPicker => state.color_picker = None,
        Message::ColorHueChanged(value) => popup::color_hue_changed(state, value),
        Message::ColorSvChanged { saturation, value } => {
            popup::color_sv_changed(state, saturation, value);
        }
        Message::ColorAlphaChanged(value) => popup::color_alpha_changed(state, value),
        Message::ColorHexChanged(value) => popup::color_hex_changed(state, value),
        Message::FocusNext if state.settings_open => {
            return Task::done(Message::MoveSettingsFocus(1));
        }
        Message::FocusPrevious if state.settings_open => {
            return Task::done(Message::MoveSettingsFocus(-1));
        }
        Message::MoveSettingsFocus(direction) if state.settings_open => {
            return popup::move_settings_focus(state, direction);
        }
        Message::FocusSettingsChoice(target) if state.settings_open => {
            return popup::focus_settings_choice(state, target);
        }
        Message::OpenFocusedSettingsChoice if state.settings_open => {
            return popup::open_focused_settings_choice(state);
        }
        Message::MoveSettingsChoice(direction) if state.settings_open => {
            return popup::move_settings_choice(state, direction);
        }
        Message::ActivateSettingsChoice if state.settings_open => {
            return popup::activate_settings_choice(state);
        }
        Message::ChooseSettingsChoice(change) => popup::choose_settings_choice(state, change),
        Message::SettingsSliderHovered(target) => {
            return popup::settings_slider_hovered(state, target);
        }
        Message::AdjustSettingsSlider(direction) if state.settings_open => {
            popup::adjust_slider(state, direction);
        }
        Message::MoveSelection(delta) => return popup::move_selection(state, delta),
        Message::ActivateSelection => return popup::activate_selection(state),
        _ => {}
    }
    Task::none()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with_aliases() -> DesktopApp {
        DesktopApp {
            name: "Visual Studio Code".to_owned(),
            display_name: "Visual Studio Code".to_owned(),
            search_name: "visual studio code".to_owned(),
            desktop_file: "visual-studio-code.desktop".to_owned(),
            search_desktop_file: "visual-studio-code.desktop".to_owned(),
            icon_path: None,
            matching_app_ids: vec![
                "visual-studio-code.desktop".to_owned(),
                "code".to_owned(),
                "com.visualstudio.code".to_owned(),
                "Visual Studio Code".to_owned(),
            ],
        }
    }

    #[test]
    fn matches_aliases_and_normalized_names() {
        let app = app_with_aliases();
        assert!(app.matches_app_id("code"));
        assert!(app.matches_app_id("com.visualstudio.code"));
        assert!(app.matches_app_id("visual-studio-code"));
        assert!(app.matches_app_id("Visual_Studio Code"));
    }

    #[test]
    fn normalize_app_id_removes_separators() {
        assert_eq!(normalize_app_id("Visual_Studio Code"), "visualstudiocode");
        assert_eq!(normalize_app_id("visual-studio-code"), "visualstudiocode");
    }
}
