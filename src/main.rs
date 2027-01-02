use config::{
    AnimationStyle, BackgroundMode, BorderStyle, Config, IndicatorStyle, RendererBackend,
    ScrollbarMode, VisibilityMode, WorkspaceMode, dock_pill_height,
};
use iced::time::Instant;
use iced::widget::{container, text};
use iced::{Alignment, Color, Element, Length, Padding, Task};
use iced_exwlshell::build_pattern::daemon;
use iced_exwlshell::reexport::{Layer, Margin};
use iced_exwlshell::settings::{ExWlSettings, LayerShellSettings};
use std::sync::OnceLock;

mod app;
mod config;
mod desktop;
mod domain;
mod ipc;
mod layout;
mod niri;
mod ui;
use app::{
    ColorPickerState, ColorTarget, ContextTarget, DesktopApp, DockHoverItem, DragSource, Message,
    PickerSpike, SettingsChange, SettingsChoiceOption, SettingsChoiceTarget, SettingsFocusTarget,
    SettingsInputTarget, SettingsSliderTarget, matching_window_for_pin, new_pointer_filter,
    redraw_scope, subscription, unpinned_running_window_indices, update,
};
use desktop::*;
use layout::*;
use ui::{dock_view, popup_view, *};

const APP_LIST_ID: &str = "picker-app-list";
const COLOR_PICKER_WIDTH: f32 = 312.0;
const COLOR_PICKER_HEIGHT: f32 = 300.0;
const PICKER_POPUP_WIDTH: f32 = 360.0;
const PICKER_POPUP_HEIGHT: f32 = 460.0;
const POPUP_SURFACE_EXTRA_HEIGHT: u32 = PICKER_POPUP_HEIGHT as u32 + 8;
const COLOR_PICKER_SURFACE_EXTRA_HEIGHT: u32 = COLOR_PICKER_HEIGHT as u32 + 8;

fn config_path_display() -> &'static str {
    static CONFIG_PATH: OnceLock<String> = OnceLock::new();
    CONFIG_PATH.get_or_init(|| {
        config::config_path()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|error| format!("unavailable ({error})"))
    })
}

fn namespace() -> String {
    "niri-dock".to_owned()
}

fn style(_state: &PickerSpike, theme: &iced::Theme) -> iced::theme::Style {
    iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: theme.palette().text,
    }
}

fn view(state: &PickerSpike, window: iced::window::Id) -> Element<'_, Message> {
    if state.popup_surface_id == Some(window) {
        popup_view(state)
    } else if state.surface_id == Some(window) {
        dock_view(state)
    } else {
        container(text(""))
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

fn main() -> Result<(), iced_exwlshell::Error> {
    let boot_command = match ipc::parse_args(std::env::args_os().skip(1)) {
        Ok(ipc::CliAction::Help) => {
            println!("{}", ipc::USAGE);
            return Ok(());
        }
        Ok(ipc::CliAction::Version) => {
            println!("niri-dock {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        Ok(ipc::CliAction::Run { command }) => {
            if let Some(command) = command {
                match ipc::send_command(command) {
                    Ok(()) => return Ok(()),
                    Err(error)
                        if matches!(
                            error.kind(),
                            std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
                        ) =>
                    {
                        Some(command)
                    }
                    Err(error) => {
                        eprintln!("niri-dock: could not send command: {error}");
                        std::process::exit(1);
                    }
                }
            } else {
                match ipc::is_running() {
                    Ok(true) => {
                        eprintln!("niri-dock is already running");
                        return Ok(());
                    }
                    Ok(false) => None,
                    Err(error) => {
                        eprintln!("niri-dock: could not check running instance: {error}");
                        None
                    }
                }
            }
        }
        Err(error) => {
            eprintln!("niri-dock: {error}");
            std::process::exit(2);
        }
    };
    match ipc::bind_listener() {
        Ok(listener) => ipc::install_listener(listener),
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
            eprintln!("niri-dock is already running");
            return Ok(());
        }
        Err(error) => {
            eprintln!("niri-dock: command socket unavailable: {error}");
        }
    }
    let boot_forced_visible = matches!(
        boot_command,
        Some(ipc::DockCommand::Show | ipc::DockCommand::Toggle)
    );
    eprintln!("Niri Dock config: {}", config_path_display());
    let (initial_config, initial_settings_status) = match config::load_user_config() {
        Ok(config) => (config, None),
        Err(error) => (
            Config::default(),
            Some(format!(
                "Could not load config; defaults are active. Saving will back up the existing file. {error}"
            )),
        ),
    };
    let default_backends = match initial_config.behavior.renderer_backend {
        RendererBackend::Vulkan => iced_wgpu::wgpu::Backends::VULKAN,
        RendererBackend::Gl => iced_wgpu::wgpu::Backends::GL,
        RendererBackend::Auto => iced_wgpu::wgpu::Backends::VULKAN | iced_wgpu::wgpu::Backends::GL,
    };
    iced_wgpu::settings::set_default_backends(default_backends);
    let initial_dock_height = dock_height_from_config(&initial_config.dock);
    let initial_position = initial_config.dock.position;
    let initial_surface_height = dock_pill_height(&initial_config.dock)
        .saturating_add(u32::from(initial_config.dock.inset_px));
    let initial_exclusive_zone = if initial_config.behavior.visibility == VisibilityMode::AutoHide {
        0
    } else {
        initial_dock_height.saturating_add(u32::from(initial_config.dock.inset_px)) as i32
    };
    let start_mode = initial_config
        .behavior
        .monitor
        .clone()
        .map(exwlshellev::StartMode::TargetScreen)
        .unwrap_or_default();
    let boot_config = initial_config;
    let boot_status = initial_settings_status;
    let shared_pointer_filter = new_pointer_filter();
    let boot_pointer_filter = std::sync::Arc::clone(&shared_pointer_filter);
    daemon(
        move || {
            let mut state = PickerSpike::new(
                boot_config.clone(),
                boot_status.clone(),
                std::sync::Arc::clone(&boot_pointer_filter),
            );
            if boot_forced_visible {
                state.set_initial_forced_visible();
            }
            (state, discover_applications_task())
        },
        namespace,
        update,
        view,
    )
    .redraw_scope(move |message| redraw_scope(message, &shared_pointer_filter))
    .subscription(subscription)
    .style(style)
    .on_new_shell(|info| Some(Message::ShellCreated(info.window)))
    .wl_settings(ExWlSettings {
        layer_settings: LayerShellSettings {
            size: dock_layer_size(initial_position, initial_surface_height),
            exclusive_zone: initial_exclusive_zone,
            anchor: dock_anchor(initial_position),
            margin: Margin::default(),
            layer: Layer::Overlay,
            keyboard_interactivity: iced_exwlshell::reexport::KeyboardInteractivity::OnDemand,
            start_mode,
            ..Default::default()
        },
        ..Default::default()
    })
    .antialiasing(true)
    .run()
}
