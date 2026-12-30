use super::*;
use crate::ui::{PICKER_ROW_PITCH, context_popup_rect};
use iced_exwlshell::to_exwlshell_message;

#[derive(Debug, Clone)]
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

impl DesktopApp {
    pub(super) fn matches_query(&self, query: &str) -> bool {
        self.search_name.contains(query) || self.search_desktop_file.contains(query)
    }

    pub(super) fn matches_app_id(&self, app_id: &str) -> bool {
        self.matching_app_ids
            .iter()
            .any(|known| known.eq_ignore_ascii_case(app_id))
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
            dock_derived: DockDerivedState::default(),
            pointer_filter,
        };
        rebuild_dock_derived(&mut state);
        sync_pointer_filter(&state);
        state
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
    DockScrollChanged(f32),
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

use crate::ui::{
    adjust_settings_slider, selected_settings_choice, settings_choice_options,
    settings_focus_order, settings_input_id,
};
use std::hash::Hash;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct PointerFilter {
    dock_surface: Option<iced::window::Id>,
    popup_surface: Option<iced::window::Id>,
    drag_active: bool,
    pill_left: f32,
    pill_right: f32,
    pill_top: f32,
    pill_bottom: f32,
    trigger_top: f32,
    dock_height: f32,
    popup_height: f32,
}

pub(super) type SharedPointerFilter = Arc<Mutex<PointerFilter>>;

pub(super) fn new_pointer_filter() -> SharedPointerFilter {
    Arc::new(Mutex::new(PointerFilter::default()))
}

pub(super) fn redraw_scope(
    message: &Message,
    shared_filter: &SharedPointerFilter,
) -> iced_exwlshell::redraw::Scope {
    use iced_exwlshell::redraw::Scope;

    let filter = *shared_filter
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let dock = || filter.dock_surface.map_or(Scope::All, Scope::Window);
    let popup = || filter.popup_surface.map_or(Scope::None, Scope::Window);

    match message {
        Message::IpcActionFinished(_) | Message::DockScrollChanged(_) => Scope::None,
        Message::NiriUpdate(update) if update.state.is_none() => Scope::None,
        Message::PointerEntered(id) | Message::PointerLeft(id) => {
            if filter.popup_surface == Some(*id) {
                Scope::None
            } else {
                dock()
            }
        }
        Message::PointerMoved { .. } => {
            if filter.drag_active {
                Scope::All
            } else {
                Scope::None
            }
        }
        Message::ShowAfterDelay { .. }
        | Message::HideAfterDelay { .. }
        | Message::AnimationTick(_)
        | Message::DockItemHovered(_)
        | Message::DockItemHoverLeft
        | Message::DockWheel { .. } => dock(),
        Message::QueryChanged(_)
        | Message::SelectApplication(_)
        | Message::ApplicationItemHovered(_)
        | Message::ApplicationItemHoverLeft(_)
        | Message::ShowApplications
        | Message::ShowSettings
        | Message::FocusNext
        | Message::FocusPrevious
        | Message::MoveSettingsFocus(_)
        | Message::FocusSettingsChoice(_)
        | Message::OpenFocusedSettingsChoice
        | Message::MoveSettingsChoice(_)
        | Message::ActivateSettingsChoice
        | Message::ChooseSettingsChoice(_)
        | Message::SettingsSliderHovered(_)
        | Message::AdjustSettingsSlider(_)
        | Message::MoveSelection(_)
        | Message::EditSettings(_)
        | Message::ResetSettings
        | Message::ColorHueChanged(_)
        | Message::ColorSvChanged { .. }
        | Message::ColorAlphaChanged(_)
        | Message::ColorHexChanged(_)
        | Message::PickerScrollChanged { .. } => popup(),
        _ => Scope::All,
    }
}

impl PointerFilter {
    fn zone(&self, window: iced::window::Id, x: f32, y: f32) -> (bool, bool) {
        let y = if Some(window) == self.dock_surface {
            y
        } else if Some(window) == self.popup_surface {
            self.dock_height - (self.popup_height - y)
        } else {
            return (false, false);
        };
        let in_pill = x >= self.pill_left
            && x < self.pill_right
            && y >= self.pill_top
            && y < self.pill_bottom;
        let in_trigger = y >= self.trigger_top && y <= self.dock_height;
        (in_pill, in_trigger)
    }

    fn should_emit_move(
        &self,
        window: iced::window::Id,
        last_zone: Option<(bool, bool)>,
        zone: (bool, bool),
    ) -> bool {
        (self.drag_active && self.dock_surface == Some(window)) || last_zone != Some(zone)
    }
}

fn pointer_filter(state: &PickerSpike) -> PointerFilter {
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
    let dock_height = dock_geometry_height(state) as f32;
    let pill_height = if state.pill_height > 0 {
        state.pill_height as f32
    } else {
        dock_height
    };
    let pill_left = (surface_width - pill_width).max(0.0) / 2.0;
    let pill_top = (dock_height - pill_height - f32::from(state.config.dock.inset_px)).max(0.0);
    PointerFilter {
        dock_surface: state.surface_id,
        popup_surface: state.popup_surface_id,
        drag_active: state.drag_source.is_some(),
        pill_left,
        pill_right: pill_left + pill_width,
        pill_top,
        pill_bottom: (pill_top + pill_height).min(dock_height),
        trigger_top: (dock_height - edge_trigger_height(state) as f32).max(0.0),
        dock_height,
        popup_height: popup_geometry_height(state) as f32,
    }
}

fn sync_pointer_filter(state: &PickerSpike) {
    *state
        .pointer_filter
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = pointer_filter(state);
}

struct PointerEvents(Arc<Mutex<PointerFilter>>);

impl iced::advanced::subscription::Recipe for PointerEvents {
    type Output = Message;

    fn hash(&self, state: &mut iced::advanced::subscription::Hasher) {
        std::any::TypeId::of::<Self>().hash(state);
    }

    fn stream(
        self: Box<Self>,
        input: iced::advanced::subscription::EventStream,
    ) -> iced::futures::stream::BoxStream<'static, Message> {
        use iced::futures::{StreamExt, future};

        let shared_filter = self.0;
        let mut last_sent: HashMap<iced::window::Id, (bool, bool)> = HashMap::new();
        let mut last_cursor: HashMap<iced::window::Id, (f32, f32)> = HashMap::new();
        Box::pin(input.filter_map(move |event| {
            let message = match event {
                iced::advanced::subscription::Event::Interaction {
                    window,
                    event,
                    status,
                } => match event {
                    iced::Event::Mouse(iced::mouse::Event::CursorEntered) => {
                        eprintln!("pointer entered dock surface");
                        last_sent.remove(&window);
                        Some(Message::PointerEntered(window))
                    }
                    iced::Event::Mouse(iced::mouse::Event::CursorLeft) => {
                        eprintln!("pointer left dock surface");
                        last_sent.remove(&window);
                        last_cursor.remove(&window);
                        Some(Message::PointerLeft(window))
                    }
                    iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                        let (x, y) = (position.x, position.y);
                        last_cursor.insert(window, (x, y));
                        let filter = *shared_filter
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner());
                        let zone = filter.zone(window, x, y);
                        let last_zone = last_sent.get(&window).copied();
                        if filter.should_emit_move(window, last_zone, zone) {
                            last_sent.insert(window, zone);
                            Some(Message::PointerMoved { id: window, x, y })
                        } else {
                            None
                        }
                    }
                    iced::Event::Mouse(iced::mouse::Event::ButtonPressed(
                        iced::mouse::Button::Left,
                    )) => Some(Message::OutsideClick {
                        id: window,
                        status,
                        position: last_cursor.get(&window).copied(),
                    }),
                    iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                        iced::mouse::Button::Left,
                    )) => Some(Message::EndDrag {
                        id: window,
                        position: last_cursor.get(&window).copied(),
                    }),
                    iced::Event::Mouse(iced::mouse::Event::WheelScrolled { delta })
                        if status == iced::event::Status::Ignored =>
                    {
                        let (x, y) = match delta {
                            iced::mouse::ScrollDelta::Lines { x, y } => (x * 60.0, y * 60.0),
                            iced::mouse::ScrollDelta::Pixels { x, y } => (x, y),
                        };
                        (x.abs() <= f32::EPSILON && y.abs() > f32::EPSILON).then_some(
                            Message::DockWheel {
                                id: window,
                                delta: -y,
                            },
                        )
                    }
                    _ => None,
                },
                iced::advanced::subscription::Event::SystemThemeChanged(_) => None,
            };
            future::ready(message)
        }))
    }
}

fn pointer_events(state: &PickerSpike) -> Subscription<Message> {
    iced::advanced::subscription::from_recipe(PointerEvents(Arc::clone(&state.pointer_filter)))
}

static DEBUG_NIRI_EVENTS: OnceLock<bool> = OnceLock::new();

pub(super) fn update(state: &mut PickerSpike, message: Message) -> Task<Message> {
    let previous_dock_height = dock_surface_height(state);
    let previous_popup_height = popup_surface_height(state);
    let previous_popup_blocks = popup_blocks_input(state);

    let mut task = update_message(state, message);

    let dock_height = dock_surface_height(state);
    if previous_dock_height != dock_height
        && let Some(id) = state.surface_id
    {
        task = Task::batch([
            task,
            Task::done(Message::LayoutChange {
                id,
                anchor: Anchor::Bottom,
                size: LayerSize::fill_width(dock_height),
            }),
        ]);
    }

    let popup_height = popup_surface_height(state);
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
            if previous_popup_height != popup_height {
                task = Task::batch([
                    task,
                    Task::done(Message::LayoutChange {
                        id,
                        anchor: Anchor::Bottom,
                        size: LayerSize::fill_width(popup_height),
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

fn launch_desktop_app(desktop_file: &str) -> bool {
    let Some(info) = gio::DesktopAppInfo::new(desktop_file) else {
        eprintln!("desktop entry not found: {desktop_file}");
        return false;
    };
    if let Err(error) = info.launch(&[], None::<&gio::AppLaunchContext>) {
        eprintln!("launch failed for {desktop_file}: {error}");
        return false;
    }
    true
}

fn update_message(state: &mut PickerSpike, message: Message) -> Task<Message> {
    match message {
        Message::ShellCreated(id) => {
            if state.popup_surface_id == Some(id) {
                state.popup_surface_ready = true;
                let region = Task::done(popup_input_region_message(id, state));
                if let Some(focus) = state.pending_popup_focus.take() {
                    return Task::batch([region, operation::focus(focus)]);
                }
                return region;
            }
            if state.surface_id.is_none() {
                state.surface_id = Some(id);
                return Task::done(input_region_message(id, state, state.dock_visible));
            }
            if state.surface_id != Some(id) {
                return Task::done(Message::RemoveWindow(id));
            }
        }
        Message::WindowClosed(id) => {
            if state.popup_surface_id == Some(id) {
                state.popup_surface_id = None;
                state.popup_surface_ready = false;
                state.pending_popup_focus = None;
                state.popup_pointer_position = None;
                if state.pointer_surface == Some(id) {
                    state.pointer_surface = None;
                }
            }
            if state.surface_id == Some(id) {
                state.surface_id = None;
            }
        }
        Message::ApplicationsLoaded(applications) => {
            state.applications = applications;
            state.applications_loaded = true;
            if state.query.is_empty() {
                state.filtered_application_indices = (0..state.applications.len()).collect();
            } else {
                let query = state.query.to_lowercase();
                state.filtered_application_indices = state
                    .applications
                    .iter()
                    .enumerate()
                    .filter_map(|(index, app)| app.matches_query(&query).then_some(index))
                    .collect();
            }
            if state.selected >= state.filtered_application_indices.len() {
                state.selected = 0;
            }
            rebuild_app_indices(state);
            rebuild_dock_derived(state);
        }
        Message::QueryChanged(query) => {
            state.query = query;
            let query = state.query.to_lowercase();
            state.filtered_application_indices = state
                .applications
                .iter()
                .enumerate()
                .filter_map(|(index, app)| app.matches_query(&query).then_some(index))
                .collect();
            state.selected = 0;
            state.hovered_application = None;
            state.picker_scroll_offset = 0.0;
            return operation::scroll_to::<Message>(
                APP_LIST_ID,
                scrollable::AbsoluteOffset { x: 0.0, y: 0.0 },
            );
        }
        Message::ApplicationItemHovered(index) => state.hovered_application = Some(index),
        Message::ApplicationItemHoverLeft(index) => {
            if state.hovered_application == Some(index) {
                state.hovered_application = None;
            }
        }
        Message::SelectApplication(name) => {
            if let Some(index) = state
                .filtered_application_indices
                .iter()
                .position(|&app_index| state.applications[app_index].desktop_file == name)
            {
                state.selected = index;
                let centered_row = index.saturating_sub(4);
                return operation::scroll_to::<Message>(
                    APP_LIST_ID,
                    scrollable::AbsoluteOffset {
                        x: 0.0,
                        y: centered_row as f32 * PICKER_ROW_PITCH,
                    },
                );
            }
        }
        Message::ActivateDockApplication(desktop_file) => {
            let close_picker = state.picker_open;
            state.picker_open = false;
            state.settings_open = false;
            state.context_target = None;
            state.context_anchor = None;
            if let Some(window) = matching_window_for_pin(state, &desktop_file) {
                let focus = Task::done(Message::FocusWindow(window.id.0));
                return if close_picker {
                    if let Some(id) = state.surface_id {
                        Task::batch([
                            focus,
                            Task::done(input_region_message(id, state, state.dock_visible)),
                        ])
                    } else {
                        focus
                    }
                } else {
                    focus
                };
            }
            if launch_desktop_app(&desktop_file) {
                eprintln!("launched {desktop_file}");
            }
            if close_picker {
                return state.surface_id.map_or_else(Task::none, |id| {
                    Task::done(input_region_message(id, state, state.dock_visible))
                });
            }
        }
        Message::LaunchPickerApplication(desktop_file) => {
            let close_picker = state.picker_open;
            let _ = launch_desktop_app(&desktop_file);
            state.context_target = None;
            state.context_anchor = None;
            state.picker_open = false;
            state.settings_open = false;
            if close_picker && let Some(id) = state.surface_id {
                return Task::done(input_region_message(id, state, state.dock_visible));
            }
        }
        Message::LaunchNewWindow(desktop_file) => {
            let close_picker = state.picker_open;
            let _ = launch_desktop_app(&desktop_file);
            state.context_target = None;
            state.context_anchor = None;
            state.picker_open = false;
            state.settings_open = false;
            if close_picker && let Some(id) = state.surface_id {
                return Task::done(input_region_message(id, state, state.dock_visible));
            }
        }
        Message::ShowPinMenu(desktop_file) => {
            return toggle_context_menu(state, ContextTarget::Pin(desktop_file));
        }
        Message::ShowWindowMenu { id, desktop_file } => {
            return toggle_context_menu(state, ContextTarget::Window { id, desktop_file });
        }
        Message::BeginDrag(source) => {
            state.drag_source = Some(source);
            state.drag_start = state.pointer_position;
            state.drag_target = None;
            state.hide_generation = state.hide_generation.wrapping_add(1);
        }
        Message::EndDrag { id, position } => {
            if state.surface_id == Some(id)
                && let Some(pos) = position
            {
                state.pointer_position = Some(pos);
            }
            let Some(source) = state.drag_source.take() else {
                return Task::none();
            };
            let target = state
                .pointer_position
                .and_then(|(x, y)| pin_drop_slot(state, x, y));
            state.drag_target = None;
            let moved = state
                .pointer_position
                .zip(state.drag_start)
                .is_some_and(|((x, y), (sx, sy))| (x - sx).hypot(y - sy) >= 8.0);
            state.drag_start = None;
            if !moved {
                return match source {
                    DragSource::Pin(desktop_file) => {
                        Task::done(Message::ActivateDockApplication(desktop_file))
                    }
                    DragSource::Running { window_id, .. } => {
                        Task::done(Message::FocusWindow(window_id))
                    }
                };
            }
            if let Some((x, y)) = state.pointer_position {
                state.pointer_inside_dock = pointer_is_over_pill(state, x, y);
                state.pointer_inside_trigger = pointer_is_in_trigger(state, y);
            }
            if let Some(slot) = target {
                match source {
                    DragSource::Pin(desktop_file) => {
                        if let Some(from) = state
                            .config
                            .pinned
                            .iter()
                            .position(|pin| pin.desktop_file == desktop_file)
                        {
                            let pin = state.config.pinned.remove(from);
                            // `slot` is a boundary in the row before the source is
                            // removed. Removing an earlier item shifts that boundary
                            // one place to the left.
                            let to = slot
                                .saturating_sub(usize::from(from < slot))
                                .min(state.config.pinned.len());
                            state.config.pinned.insert(to, pin);
                            persist_settings(state);
                        }
                    }
                    DragSource::Running {
                        desktop_file: Some(desktop_file),
                        ..
                    } if !desktop_file.is_empty() => {
                        if !state
                            .config
                            .pinned
                            .iter()
                            .any(|pin| pin.desktop_file == desktop_file)
                        {
                            let to = slot.min(state.config.pinned.len());
                            state.config.pinned.insert(
                                to,
                                PinnedApplicationConfig {
                                    desktop_file,
                                    match_app_ids: Vec::new(),
                                },
                            );
                            persist_settings(state);
                        }
                    }
                    DragSource::Running { .. } => {}
                }
                rebuild_dock_derived(state);
                state.hovered_item = None;
                state.hover_animations.clear();
            }
            if state.auto_hide
                && !state.pointer_inside_dock
                && !state.pointer_inside_trigger
                && !state.picker_open
                && !state.settings_open
                && let Some(id) = state.surface_id
            {
                return schedule_hide(state, id);
            }
        }
        Message::TogglePin(desktop_file) => {
            let close_context_menu = state.context_target.is_some();
            if state
                .config
                .pinned
                .iter()
                .any(|pin| pin.desktop_file == desktop_file)
            {
                state
                    .config
                    .pinned
                    .retain(|pin| pin.desktop_file != desktop_file);
            } else {
                state.config.pinned.push(PinnedApplicationConfig {
                    desktop_file,
                    match_app_ids: Vec::new(),
                });
            }
            if let Err(error) = config::save_user_config(&state.config) {
                eprintln!("could not save config: {error}");
            }
            rebuild_dock_derived(state);
            state.hovered_item = None;
            state.hover_animations.clear();
            state.context_target = None;
            state.context_anchor = None;
            if close_context_menu {
                state.picker_open = false;
                state.settings_open = false;
                if let Some(id) = state.surface_id {
                    let region = Task::done(input_region_message(id, state, state.dock_visible));
                    return if state.auto_hide
                        && !state.pointer_inside_dock
                        && !state.pointer_inside_trigger
                    {
                        Task::batch([region, schedule_hide(state, id)])
                    } else {
                        region
                    };
                }
            }
        }
        Message::EditSettings(change) => edit_settings_draft(state, change),
        Message::ApplySettings => return apply_settings_draft(state),
        Message::OpenColorPickerAt { target, anchor } => {
            if state
                .color_picker
                .as_ref()
                .is_some_and(|picker| picker.target == target)
            {
                state.color_picker = None;
            } else {
                let hex = settings_color(&state.settings_draft, target).to_owned();
                let (hue, saturation, value, alpha) =
                    hex_to_hsva(&hex).unwrap_or((0.0, 0.0, 1.0, 1.0));
                state.color_picker = Some(ColorPickerState {
                    target,
                    anchor: Some(anchor),
                    hue,
                    saturation,
                    value,
                    alpha,
                    hex_input: hex,
                });
                return focus_popup_widget(state, "color-picker-hex");
            }
        }
        Message::CloseColorPicker => state.color_picker = None,
        Message::ColorHueChanged(value) => {
            if let Some(picker) = &mut state.color_picker {
                picker.hue = value.clamp(0.0, 360.0);
            }
            sync_color_picker(state);
        }
        Message::ColorSvChanged { saturation, value } => {
            if let Some(picker) = &mut state.color_picker {
                picker.saturation = saturation.clamp(0.0, 1.0);
                picker.value = value.clamp(0.0, 1.0);
            }
            sync_color_picker(state);
        }
        Message::ColorAlphaChanged(value) => {
            if let Some(picker) = &mut state.color_picker {
                picker.alpha = value.clamp(0.0, 1.0);
            }
            sync_color_picker(state);
        }
        Message::ColorHexChanged(value) => {
            if let Some(picker) = &mut state.color_picker {
                picker.hex_input = value.clone();
                if let Some((hue, saturation, brightness, alpha)) = hex_to_hsva(&value) {
                    picker.hue = hue;
                    picker.saturation = saturation;
                    picker.value = brightness;
                    picker.alpha = alpha;
                }
                set_settings_color(&mut state.settings_draft, picker.target, value);
                state.settings_status = None;
            }
        }
        Message::PointerEntered(id) => {
            state.pointer_surface = Some(id);
            if state.popup_surface_id == Some(id) {
                return Task::none();
            }
            if state.surface_id.is_none() {
                state.surface_id = Some(id);
            }
            if state.surface_id != Some(id) {
                return Task::none();
            }
            if state.niri_state.overview_open {
                state.pointer_inside_dock = true;
                return Task::done(input_region_message(id, state, true));
            }
            if !state.auto_hide {
                state.pointer_inside_dock = true;
                return Task::done(input_region_message(id, state, true));
            }
            if state.dock_visible {
                state.pointer_inside_dock = true;
                state.hide_generation = state.hide_generation.wrapping_add(1);
                if state.auto_hide && !state.visibility_animation.value() {
                    start_visibility_transition(state, 1.0);
                }
                return Task::none();
            }
            // While hidden, the input region only contains the bottom trigger.
            // Treat the enter itself as trigger contact so a stationary pointer
            // shows the dock without waiting for a separate motion event.
            state.pointer_inside_trigger = true;
            state.show_generation = state.show_generation.wrapping_add(1);
            let generation = state.show_generation;
            let delay = u64::from(state.config.behavior.show_delay_ms);
            return Task::batch([
                Task::done(input_region_message(id, state, false)),
                Task::perform(
                    async move {
                        tokio::time::sleep(Duration::from_millis(delay)).await;
                        (generation, id)
                    },
                    |(generation, id)| Message::ShowAfterDelay { generation, id },
                ),
            ]);
        }
        Message::PointerLeft(id) => {
            if state.pointer_surface == Some(id) {
                state.pointer_surface = None;
            }
            if state.popup_surface_id == Some(id) || state.surface_id != Some(id) {
                return Task::none();
            }
            if !state.auto_hide || state.niri_state.overview_open {
                return Task::none();
            }
            if !state.dock_visible {
                state.pointer_inside_trigger = false;
                state.show_generation = state.show_generation.wrapping_add(1);
                return Task::none();
            }
            state.pointer_inside_dock = false;
            state.pointer_inside_trigger = false;
            if state.picker_open || state.settings_open || state.drag_source.is_some() {
                return Task::none();
            }
            return schedule_hide(state, id);
        }
        Message::PointerMoved { id, x, y } => {
            state.pointer_surface = Some(id);
            if state.popup_surface_id == Some(id) {
                state.popup_pointer_position = Some((x, y));
                return Task::none();
            }
            if state.surface_id.is_some() && state.surface_id != Some(id) {
                return Task::none();
            }
            if state.surface_id.is_none() {
                state.surface_id = Some(id);
            }
            state.pointer_position = Some((x, y));
            if state.drag_source.is_some() {
                state.drag_target = pin_drop_slot(state, x, y);
            }
            if state.auto_hide && !state.dock_visible && !state.niri_state.overview_open {
                let in_trigger = pointer_is_in_trigger(state, y);
                if in_trigger && !state.pointer_inside_trigger {
                    state.pointer_inside_trigger = true;
                    state.show_generation = state.show_generation.wrapping_add(1);
                    let generation = state.show_generation;
                    let delay = u64::from(state.config.behavior.show_delay_ms);
                    return Task::perform(
                        async move {
                            tokio::time::sleep(Duration::from_millis(delay)).await;
                            (generation, id)
                        },
                        |(generation, id)| Message::ShowAfterDelay { generation, id },
                    );
                } else if !in_trigger && state.pointer_inside_trigger {
                    state.pointer_inside_trigger = false;
                    state.show_generation = state.show_generation.wrapping_add(1);
                }
            } else if state.auto_hide && (state.dock_visible || state.niri_state.overview_open) {
                let in_pill = pointer_is_over_pill(state, x, y);
                let in_trigger = pointer_is_in_trigger(state, y);
                if in_pill || in_trigger {
                    state.pointer_inside_dock = true;
                    state.pointer_inside_trigger = in_trigger;
                    state.hide_generation = state.hide_generation.wrapping_add(1);
                    if !state.visibility_animation.value() {
                        start_visibility_transition(state, 1.0);
                    }
                } else if state.pointer_inside_dock || state.pointer_inside_trigger {
                    state.pointer_inside_dock = false;
                    state.pointer_inside_trigger = false;
                    if !state.picker_open && !state.settings_open && state.drag_source.is_none() {
                        return schedule_hide(state, id);
                    }
                }
            }
        }
        Message::ShowAfterDelay { generation, id } => {
            if state.auto_hide
                && !state.dock_visible
                && state.pointer_inside_trigger
                && state.show_generation == generation
                && state.surface_id == Some(id)
                && !state.niri_state.overview_open
            {
                state.dock_visible = true;
                state.pointer_inside_dock = state
                    .pointer_position
                    .is_some_and(|(x, y)| pointer_is_over_pill(state, x, y));
                start_visibility_transition(state, 1.0);
                state.hide_generation = state.hide_generation.wrapping_add(1);
                let mut tasks = vec![Task::done(input_region_message(id, state, true))];
                if !state.pointer_inside_dock && !state.pointer_inside_trigger {
                    let hide_generation = state.hide_generation;
                    let hide_delay = u64::from(state.config.behavior.hide_delay_ms);
                    tasks.push(Task::perform(
                        async move {
                            tokio::time::sleep(Duration::from_millis(hide_delay)).await;
                            (hide_generation, id)
                        },
                        |(generation, id)| Message::HideAfterDelay { generation, id },
                    ));
                }
                return Task::batch(tasks);
            }
        }
        Message::HideAfterDelay { generation, id } => {
            if state.auto_hide
                && !state.picker_open
                && !state.settings_open
                && !state.pointer_inside_dock
                && !state.pointer_inside_trigger
                && state.drag_source.is_none()
                && state.hide_generation == generation
                && state.surface_id == Some(id)
                && !state.niri_state.overview_open
            {
                start_visibility_transition(state, 0.0);
                if !state.visibility_animation.is_animating(Instant::now()) {
                    state.dock_visible = false;
                    state.pointer_inside_dock = false;
                    state.pointer_inside_trigger = false;
                    return Task::done(input_region_message(id, state, false));
                }
            }
        }
        Message::AnimationTick(now) => {
            let mut task = Task::none();
            state.visibility_progress = state.visibility_animation.interpolate(0.0, 1.0, now);
            if !state.visibility_animation.is_animating(now)
                && !state.visibility_animation.value()
                && state.dock_visible
                && !state.niri_state.overview_open
            {
                state.dock_visible = false;
                state.pointer_inside_dock = false;
                state.pointer_inside_trigger = false;
                if let Some(id) = state.surface_id {
                    eprintln!("dock hidden; trigger area active");
                    task = Task::done(input_region_message(id, state, false));
                }
            }
            state
                .hover_animations
                .retain(|_, animation| animation.is_animating(now));
            return task;
        }
        Message::DockItemHovered(id) => {
            let now = Instant::now();
            if !state.visibility_animation.is_animating(now) {
                set_hover_target(state, Some(id), now);
            }
        }
        Message::DockItemHoverLeft => {
            let now = Instant::now();
            if !state.visibility_animation.is_animating(now) {
                set_hover_target(state, None, now);
            }
        }
        Message::ResetSettings => {
            state.settings_draft = Config::default();
            state.settings_status =
                Some("Defaults loaded. Apply and Save to keep these settings.".to_owned());
            state.color_picker = None;
        }
        Message::FocusWindow(id) => {
            return Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || {
                        niri::IpcClient::from_environment().focus_window(id)
                    })
                    .await
                    .map_err(|error| error.to_string())
                    .and_then(|result| result)
                },
                Message::IpcActionFinished,
            );
        }
        Message::CloseWindow(id) => {
            let close_picker = state.context_target.is_some();
            state.context_target = None;
            let action = Task::perform(
                async move {
                    tokio::task::spawn_blocking(move || {
                        niri::IpcClient::from_environment().close_window(id)
                    })
                    .await
                    .map_err(|error| error.to_string())
                    .and_then(|result| result)
                },
                Message::IpcActionFinished,
            );
            if close_picker {
                state.picker_open = false;
                state.settings_open = false;
                if let Some(surface_id) = state.surface_id {
                    return Task::batch([
                        action,
                        Task::done(input_region_message(surface_id, state, state.dock_visible)),
                    ]);
                }
            }
            return action;
        }
        Message::IpcActionFinished(Err(error)) => {
            eprintln!("Niri IPC action failed: {error}");
        }
        Message::IpcActionFinished(Ok(())) => {}
        Message::TogglePicker => {
            state.color_picker = None;
            let was_open = state.picker_open || state.settings_open;
            state.picker_open = !was_open;
            state.settings_open = false;
            state.context_target = None;
            state.context_anchor = None;
            state.dock_visible = true;
            state.hide_generation = state.hide_generation.wrapping_add(1);
            if !was_open {
                let (inside_dock, inside_trigger) = pointer_over_dock_area(state);
                state.pointer_inside_dock = inside_dock;
                state.pointer_inside_trigger = inside_trigger;
                start_visibility_transition(state, 1.0);
                let focus = focus_popup_widget(state, "picker-search");
                if let Some(id) = state.surface_id {
                    return Task::batch([Task::done(input_region_message(id, state, true)), focus]);
                }
                return focus;
            }
            let (inside_dock, inside_trigger) = pointer_over_dock_area(state);
            state.pointer_inside_dock = inside_dock;
            state.pointer_inside_trigger = inside_trigger;
            if !state.picker_open
                && state.auto_hide
                && !state.pointer_inside_dock
                && !state.pointer_inside_trigger
                && let Some(id) = state.surface_id
            {
                return Task::batch([
                    Task::done(input_region_message(id, state, true)),
                    schedule_hide(state, id),
                ]);
            }
            if let Some(id) = state.surface_id {
                return Task::done(input_region_message(id, state, true));
            }
        }
        Message::ClosePicker => {
            if state.picker_open || state.settings_open {
                state.picker_open = false;
                state.settings_open = false;
                state.color_picker = None;
                state.context_target = None;
                state.context_anchor = None;
                let (inside_dock, inside_trigger) = pointer_over_dock_area(state);
                state.pointer_inside_dock = inside_dock;
                state.pointer_inside_trigger = inside_trigger;
                if let Some(id) = state.surface_id {
                    let geometry = Task::done(input_region_message(id, state, state.dock_visible));
                    return if state.auto_hide
                        && !state.pointer_inside_dock
                        && !state.pointer_inside_trigger
                    {
                        Task::batch([geometry, schedule_hide(state, id)])
                    } else {
                        geometry
                    };
                }
            }
        }
        Message::EscapePressed => {
            if state.settings_open && state.open_settings_choice.is_some() {
                state.open_settings_choice = None;
            } else {
                return Task::done(Message::ClosePicker);
            }
        }
        Message::OutsideClick {
            id,
            status,
            position,
        } => {
            let popup_click = state.popup_surface_id == Some(id);
            if let Some(pos) = position {
                if popup_click {
                    state.popup_pointer_position = Some(pos);
                } else if state.surface_id == Some(id) {
                    state.pointer_position = Some(pos);
                    if state.drag_source.is_some() {
                        state.drag_start = Some(pos);
                    }
                }
            }
            let pointer_position = position.or_else(|| {
                if popup_click {
                    state.popup_pointer_position
                } else {
                    state.pointer_position
                }
            });
            if state.picker_open || state.settings_open {
                if popup_click {
                    if state.color_picker.is_some() && status == iced::event::Status::Captured {
                        return Task::none();
                    }
                    if let Some((x, y)) = pointer_position {
                        let surface_height = popup_geometry_height(state) as f32;
                        let dock_left =
                            (state.surface_width.saturating_sub(state.pill_width) as f32 / 2.0)
                                .max(0.0);
                        let dock_top = surface_height
                            - state.pill_height as f32
                            - f32::from(state.config.dock.inset_px);
                        let inside_dock = x >= dock_left
                            && x <= dock_left + state.pill_width as f32
                            && y >= dock_top
                            && y <= surface_height;
                        let (popup_left, popup_top, popup_width, popup_height) =
                            if state.context_target.is_some() {
                                context_popup_rect(state)
                            } else {
                                (
                                    picker_anchor_left(state),
                                    (surface_height
                                        - dock_height_from_config(&state.config.dock) as f32
                                        - f32::from(state.config.dock.inset_px)
                                        - 468.0)
                                        .max(0.0),
                                    360.0,
                                    460.0,
                                )
                            };
                        let inside_popup = x >= popup_left
                            && x <= popup_left + popup_width
                            && y >= popup_top
                            && y <= popup_top + popup_height;
                        if state.color_picker.is_some() {
                            let (picker_left, picker_top) = color_picker_rect(state);
                            let inside_color_picker = x >= picker_left
                                && x <= picker_left + COLOR_PICKER_WIDTH
                                && y >= picker_top
                                && y <= picker_top + COLOR_PICKER_HEIGHT + 10.0;
                            if !inside_color_picker {
                                state.color_picker = None;
                                if !inside_dock && !inside_popup {
                                    return Task::done(Message::ClosePicker);
                                }
                            }
                        }
                        if !inside_dock && !inside_popup {
                            return Task::done(Message::ClosePicker);
                        }
                    }
                } else if state.surface_id == Some(id)
                    && let Some((x, y)) = pointer_position
                    && !pointer_is_over_pill(state, x, y)
                {
                    if state.color_picker.is_some() {
                        state.color_picker = None;
                    }
                    return Task::done(Message::ClosePicker);
                }
            }
        }
        Message::NiriUpdate(update) => {
            match &update.kind {
                niri::IpcUpdateKind::Connected => eprintln!("Niri IPC connected"),
                niri::IpcUpdateKind::Event(kind)
                    if *DEBUG_NIRI_EVENTS
                        .get_or_init(|| std::env::var_os("NIRI_DOCK_DEBUG_IPC").is_some()) =>
                {
                    eprintln!(
                        "Niri IPC event {kind} received in {:?}",
                        update.received_at.elapsed()
                    );
                }
                niri::IpcUpdateKind::Event(_) => {}
                niri::IpcUpdateKind::Malformed(error) => {
                    eprintln!("Niri IPC malformed event: {error}")
                }
                niri::IpcUpdateKind::Disconnected(error) => {
                    eprintln!("Niri IPC disconnected: {error}")
                }
            }
            if let Some(next_state) = update.state {
                let overview_changed = state.niri_state.overview_open != next_state.overview_open;
                state.niri_state = next_state;
                rebuild_dock_derived(state);
                if overview_changed && let Some(id) = state.surface_id {
                    return Task::done(input_region_message(
                        id,
                        state,
                        state.dock_visible || state.niri_state.overview_open,
                    ));
                }
            }
        }
        Message::DockScrollChanged(offset) => state.dock_scroll_offset = offset,
        Message::PickerScrollChanged {
            offset,
            viewport_height,
        } => {
            state.picker_scroll_offset = offset;
            state.picker_viewport_height = viewport_height.max(1.0);
        }
        Message::DockWheel { id, delta } => {
            if state.surface_id == Some(id) && delta.abs() > f32::EPSILON {
                let offset = (state.dock_scroll_offset - delta).max(0.0);
                return operation::scroll_to::<Message>(
                    "dock-scroll",
                    scrollable::AbsoluteOffset { x: offset, y: 0.0 },
                );
            }
        }
        Message::PillMeasured { width, height } => {
            if state.applications_loaded {
                state.warmup_ready = true;
            }
            if state.pill_width != width || state.pill_height != height {
                state.pill_width = width;
                state.pill_height = height;
                let mut tasks = Vec::new();
                if let Some(id) = state.surface_id {
                    tasks.push(Task::done(input_region_message(
                        id,
                        state,
                        state.dock_visible,
                    )));
                }
                if let Some(id) = state.popup_surface_id
                    && state.popup_surface_ready
                {
                    tasks.push(Task::done(popup_input_region_message(id, state)));
                }
                if !tasks.is_empty() {
                    return Task::batch(tasks);
                }
            }
        }
        Message::SurfaceMeasured { width, height } => {
            let changed = state.surface_width != width || state.surface_height != height;
            state.surface_width = width;
            state.surface_height = height;
            if changed {
                let requested_height = dock_surface_height(state);
                if height != requested_height {
                    eprintln!(
                        "layer surface measured {width}x{height}; requested height {requested_height}"
                    );
                }
            }
            if changed {
                let mut tasks = Vec::new();
                if let Some(id) = state.surface_id {
                    tasks.push(Task::done(input_region_message(
                        id,
                        state,
                        state.dock_visible,
                    )));
                }
                if let Some(id) = state.popup_surface_id
                    && state.popup_surface_ready
                {
                    tasks.push(Task::done(popup_input_region_message(id, state)));
                }
                if !tasks.is_empty() {
                    return Task::batch(tasks);
                }
            }
        }
        Message::ShowApplications => {
            state.color_picker = None;
            state.settings_open = false;
            state.picker_open = true;
            state.context_target = None;
            state.context_anchor = None;
            return focus_popup_widget(state, "picker-search");
        }
        Message::ShowSettings => {
            state.settings_open = true;
            state.picker_open = true;
            state.settings_draft = state.config.clone();
            state.color_picker = None;
            state.settings_focus = Some(SettingsFocusTarget::Input(
                SettingsInputTarget::BackgroundColor,
            ));
            state.open_settings_choice = None;
            state.context_target = None;
            state.context_anchor = None;
            state.hide_generation = state.hide_generation.wrapping_add(1);
            state.dock_visible = true;
            let focus = focus_popup_widget(state, "settings-background-color");
            if let Some(id) = state.surface_id {
                return Task::batch([Task::done(input_region_message(id, state, true)), focus]);
            }
            return focus;
        }
        Message::FocusNext if state.settings_open => {
            return Task::done(Message::MoveSettingsFocus(1));
        }
        Message::FocusPrevious if state.settings_open => {
            return Task::done(Message::MoveSettingsFocus(-1));
        }
        Message::MoveSettingsFocus(direction) if state.settings_open => {
            let order = settings_focus_order(&state.settings_draft);
            if !order.is_empty() {
                let current = state
                    .settings_focus
                    .and_then(|focused| order.iter().position(|target| *target == focused))
                    .unwrap_or(0);
                let next = (current as i32 + direction).rem_euclid(order.len() as i32) as usize;
                let target = order[next];
                state.settings_focus = Some(target);
                state.open_settings_choice = None;

                if let SettingsFocusTarget::Input(input) = target {
                    return focus_popup_widget(state, settings_input_id(input));
                }
                return iced_runtime::task::widget(
                    iced::advanced::widget::operation::focusable::unfocus(),
                );
            }
        }
        Message::FocusSettingsChoice(target) if state.settings_open => {
            state.settings_focus = Some(SettingsFocusTarget::Choice(target));
            state.open_settings_choice = None;
            return iced_runtime::task::widget(
                iced::advanced::widget::operation::focusable::unfocus(),
            );
        }
        Message::OpenFocusedSettingsChoice if state.settings_open => {
            if let Some(SettingsFocusTarget::Choice(target)) = state.settings_focus {
                if state.open_settings_choice == Some(target) {
                    state.open_settings_choice = None;
                } else {
                    state.open_settings_choice = Some(target);

                    state.settings_choice_cursor =
                        selected_settings_choice(&state.settings_draft, target);
                }
                return iced_runtime::task::widget(
                    iced::advanced::widget::operation::focusable::unfocus(),
                );
            }
        }
        Message::MoveSettingsChoice(direction) if state.settings_open => {
            if let Some(target) = state.open_settings_choice {
                let choices = settings_choice_options(target);
                if !choices.is_empty() {
                    state.settings_choice_cursor = (state.settings_choice_cursor as i32 + direction)
                        .rem_euclid(choices.len() as i32)
                        as usize;
                }
            } else {
                return Task::done(Message::OpenFocusedSettingsChoice);
            }
        }
        Message::ActivateSettingsChoice if state.settings_open => {
            if let Some(target) = state.open_settings_choice {
                if let Some(option) =
                    settings_choice_options(target).get(state.settings_choice_cursor)
                {
                    state.open_settings_choice = None;
                    return Task::done(Message::ChooseSettingsChoice(option.change.clone()));
                }
            } else {
                return Task::done(Message::OpenFocusedSettingsChoice);
            }
        }
        Message::ChooseSettingsChoice(change) => {
            if let Some(target) = state.open_settings_choice {
                state.settings_focus = Some(SettingsFocusTarget::Choice(target));
            }
            state.open_settings_choice = None;

            edit_settings_draft(state, change);
        }
        Message::SettingsSliderHovered(target) => {
            state.settings_focus = Some(SettingsFocusTarget::Slider(target));
            return iced_runtime::task::widget(
                iced::advanced::widget::operation::focusable::unfocus(),
            );
        }
        Message::AdjustSettingsSlider(direction) if state.settings_open => {
            if let Some(SettingsFocusTarget::Slider(target)) = state.settings_focus {
                let change = adjust_settings_slider(&state.settings_draft, target, direction);
                edit_settings_draft(state, change);
            }
        }
        Message::MoveSelection(delta) => {
            if !state.picker_open || state.settings_open || state.context_target.is_some() {
                return Task::none();
            }
            let count = state.filtered_application_indices.len();
            if count > 0 {
                state.selected =
                    (state.selected as i32 + delta).clamp(0, count as i32 - 1) as usize;
                let centered_row = state.selected.saturating_sub(4);
                return operation::scroll_to::<Message>(
                    APP_LIST_ID,
                    scrollable::AbsoluteOffset {
                        x: 0.0,
                        y: centered_row as f32 * PICKER_ROW_PITCH,
                    },
                );
            }
        }
        Message::ActivateSelection => {
            if !state.picker_open || state.settings_open || state.context_target.is_some() {
                return Task::none();
            }
            if let Some(app) = state
                .filtered_application_indices
                .get(state.selected)
                .and_then(|&index| state.applications.get(index))
            {
                return Task::done(Message::LaunchPickerApplication(app.desktop_file.clone()));
            }
        }
        _ => {}
    }
    Task::none()
}

pub(super) fn schedule_hide(state: &mut PickerSpike, id: iced::window::Id) -> Task<Message> {
    state.hide_generation = state.hide_generation.wrapping_add(1);
    let generation = state.hide_generation;
    let delay = u64::from(state.config.behavior.hide_delay_ms);
    Task::perform(
        async move {
            tokio::time::sleep(Duration::from_millis(delay)).await;
            (generation, id)
        },
        |(generation, id)| Message::HideAfterDelay { generation, id },
    )
}

pub(super) fn subscription(state: &PickerSpike) -> Subscription<Message> {
    let pointer_events = pointer_events(state);
    let key_events = if state.settings_open {
        iced::event::listen_with(|event, status, _window| match event {
            iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                match key.as_ref() {
                    Key::Named(Named::Escape) => Some(Message::EscapePressed),
                    Key::Named(Named::Tab) => Some(if modifiers.shift() {
                        Message::FocusPrevious
                    } else {
                        Message::FocusNext
                    }),
                    Key::Named(Named::Space) if status == iced::event::Status::Ignored => {
                        Some(Message::OpenFocusedSettingsChoice)
                    }
                    Key::Named(Named::ArrowDown) if status == iced::event::Status::Ignored => {
                        Some(Message::MoveSettingsChoice(1))
                    }
                    Key::Named(Named::ArrowUp) if status == iced::event::Status::Ignored => {
                        Some(Message::MoveSettingsChoice(-1))
                    }
                    Key::Named(Named::Enter) if status == iced::event::Status::Ignored => {
                        Some(Message::ActivateSettingsChoice)
                    }
                    Key::Named(Named::ArrowLeft) if status == iced::event::Status::Ignored => {
                        Some(Message::AdjustSettingsSlider(-1))
                    }
                    Key::Named(Named::ArrowRight) if status == iced::event::Status::Ignored => {
                        Some(Message::AdjustSettingsSlider(1))
                    }
                    _ => None,
                }
            }
            _ => None,
        })
    } else if state.picker_open && state.context_target.is_none() {
        iced::event::listen_with(|event, _status, _window| match event {
            iced::Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => match key.as_ref() {
                Key::Named(Named::ArrowDown) => Some(Message::MoveSelection(1)),
                Key::Named(Named::ArrowUp) => Some(Message::MoveSelection(-1)),
                Key::Named(Named::Enter) => Some(Message::ActivateSelection),
                Key::Named(Named::Escape) => Some(Message::EscapePressed),
                _ => None,
            },
            _ => None,
        })
    } else if state.picker_open {
        iced::event::listen_with(|event, _status, _window| match event {
            iced::Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            }) => Some(Message::EscapePressed),
            _ => None,
        })
    } else {
        Subscription::none()
    };
    let animation = if state.visibility_animation.is_animating(Instant::now())
        || !state.hover_animations.is_empty()
    {
        iced::time::every(Duration::from_millis(16)).map(Message::AnimationTick)
    } else {
        Subscription::none()
    };
    Subscription::batch([
        key_events,
        pointer_events,
        animation,
        iced::window::close_events().map(Message::WindowClosed),
        Subscription::run(niri_updates),
    ])
}

fn niri_updates() -> impl iced::futures::Stream<Item = Message> {
    iced::stream::channel(
        1,
        |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
            use iced::futures::{SinkExt, StreamExt};

            let latest = Arc::new(Mutex::new(None));
            let (wake_sender, mut wake_receiver) = iced::futures::channel::mpsc::channel(1);
            let callback_latest = Arc::clone(&latest);
            niri::IpcClient::from_environment().spawn(move |update| {
                if let Ok(mut latest) = callback_latest.lock() {
                    *latest = Some(update);
                }
                let mut wake_sender = wake_sender.clone();
                let _ = wake_sender.try_send(());
            });
            while wake_receiver.next().await.is_some() {
                let update = latest.lock().ok().and_then(|mut latest| latest.take());
                if let Some(update) = update
                    && output.send(Message::NiriUpdate(update)).await.is_err()
                {
                    break;
                }
            }
        },
    )
}

#[cfg(test)]
mod tests {
    use super::PointerFilter;

    fn sample_filter(
        dock_surface: iced::window::Id,
        popup_surface: iced::window::Id,
        drag_active: bool,
    ) -> PointerFilter {
        PointerFilter {
            dock_surface: Some(dock_surface),
            popup_surface: Some(popup_surface),
            drag_active,
            pill_left: 400.0,
            pill_right: 800.0,
            pill_top: 10.0,
            pill_bottom: 70.0,
            trigger_top: 66.0,
            dock_height: 78.0,
            popup_height: 854.0,
        }
    }

    #[test]
    fn pointer_filter_maps_dock_and_popup_zones() {
        let dock = iced::window::Id::unique();
        let popup = iced::window::Id::unique();
        let filter = sample_filter(dock, popup, false);

        assert_eq!(filter.zone(dock, 500.0, 40.0), (true, false));
        assert_eq!(filter.zone(dock, 500.0, 68.0), (true, true));
        assert_eq!(filter.zone(dock, 100.0, 72.0), (false, true));
        assert_eq!(filter.zone(dock, 100.0, 20.0), (false, false));

        // Popup coordinates are anchored at the same bottom edge as the dock.
        let popup_y = 854.0 - 78.0 + 40.0;
        assert_eq!(filter.zone(popup, 500.0, popup_y), (true, false));
        assert_eq!(filter.zone(popup, 500.0, 200.0), (false, false));
    }

    #[test]
    fn pointer_filter_emits_only_on_zone_change_unless_dragging_dock() {
        let dock = iced::window::Id::unique();
        let popup = iced::window::Id::unique();
        let idle = sample_filter(dock, popup, false);

        assert!(idle.should_emit_move(dock, None, (true, false)));
        assert!(!idle.should_emit_move(dock, Some((true, false)), (true, false)));
        assert!(idle.should_emit_move(dock, Some((true, false)), (false, false)));
        assert!(!idle.should_emit_move(popup, Some((false, false)), (false, false)));

        let dragging = sample_filter(dock, popup, true);
        assert!(dragging.should_emit_move(dock, Some((true, false)), (true, false)));
        assert!(!dragging.should_emit_move(popup, Some((false, false)), (false, false)));
    }
}
