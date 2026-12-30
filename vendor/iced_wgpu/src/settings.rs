//! Configure a renderer.
use crate::core::{Font, Pixels};
use crate::graphics::{self, Antialiasing};
use std::sync::atomic::{AtomicU8, Ordering};

const BACKEND_VULKAN: u8 = 0;
const BACKEND_GL: u8 = 1;
const BACKEND_AUTO: u8 = 2;

static DEFAULT_BACKENDS: AtomicU8 = AtomicU8::new(BACKEND_VULKAN);

/// Sets the default [`wgpu::Backends`] used when [`Settings::default`] is
/// constructed and `WGPU_BACKEND` is not set.
pub fn set_default_backends(backends: wgpu::Backends) {
    let value = if backends == wgpu::Backends::GL {
        BACKEND_GL
    } else if backends.contains(wgpu::Backends::VULKAN | wgpu::Backends::GL) {
        BACKEND_AUTO
    } else {
        BACKEND_VULKAN
    };
    DEFAULT_BACKENDS.store(value, Ordering::Relaxed);
}

fn default_backends() -> wgpu::Backends {
    if let Ok(env) = std::env::var("WGPU_BACKEND") {
        let mut parsed = wgpu::Backends::empty();
        for item in env.split(',').map(|s| s.trim().to_ascii_lowercase()) {
            match item.as_str() {
                "vulkan" | "vk" => parsed |= wgpu::Backends::VULKAN,
                "gl" | "gles" | "opengl" => parsed |= wgpu::Backends::GL,
                "all" | "primary" | "auto" => {
                    parsed |= wgpu::Backends::VULKAN | wgpu::Backends::GL;
                }
                _ => {}
            }
        }
        if !parsed.is_empty() {
            return parsed;
        }
    }
    match DEFAULT_BACKENDS.load(Ordering::Relaxed) {
        BACKEND_GL => wgpu::Backends::GL,
        BACKEND_AUTO => wgpu::Backends::VULKAN | wgpu::Backends::GL,
        _ => wgpu::Backends::VULKAN,
    }
}

/// The settings of a [`Renderer`].
///
/// [`Renderer`]: crate::Renderer
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// The present mode of the [`Renderer`].
    ///
    /// [`Renderer`]: crate::Renderer
    pub present_mode: wgpu::PresentMode,

    /// The graphics backends to use.
    pub backends: wgpu::Backends,

    /// The default [`Font`] to use.
    pub default_font: Font,

    /// The default size of text.
    ///
    /// By default, it will be set to `16.0`.
    pub default_text_size: Pixels,

    /// The antialiasing strategy that will be used for triangle primitives.
    ///
    /// By default, it is `None`.
    pub antialiasing: Option<Antialiasing>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            present_mode: wgpu::PresentMode::AutoVsync,
            backends: default_backends(),
            default_font: Font::default(),
            default_text_size: Pixels(16.0),
            antialiasing: None,
        }
    }
}

impl From<graphics::Settings> for Settings {
    fn from(settings: graphics::Settings) -> Self {
        Self {
            present_mode: if settings.vsync {
                wgpu::PresentMode::AutoVsync
            } else {
                wgpu::PresentMode::AutoNoVsync
            },
            default_font: settings.default_font,
            default_text_size: settings.default_text_size,
            antialiasing: settings.antialiasing,
            ..Settings::default()
        }
    }
}

/// Obtains a [`wgpu::PresentMode`] from the current environment
/// configuration, if set.
///
/// The value returned by this function can be changed by setting
/// the `ICED_PRESENT_MODE` env variable. The possible values are:
///
/// - `vsync` → [`wgpu::PresentMode::AutoVsync`]
/// - `no_vsync` → [`wgpu::PresentMode::AutoNoVsync`]
/// - `immediate` → [`wgpu::PresentMode::Immediate`]
/// - `fifo` → [`wgpu::PresentMode::Fifo`]
/// - `fifo_relaxed` → [`wgpu::PresentMode::FifoRelaxed`]
/// - `mailbox` → [`wgpu::PresentMode::Mailbox`]
pub fn present_mode_from_env() -> Option<wgpu::PresentMode> {
    let present_mode = std::env::var("ICED_PRESENT_MODE").ok()?;

    match present_mode.to_lowercase().as_str() {
        "vsync" => Some(wgpu::PresentMode::AutoVsync),
        "no_vsync" => Some(wgpu::PresentMode::AutoNoVsync),
        "immediate" => Some(wgpu::PresentMode::Immediate),
        "fifo" => Some(wgpu::PresentMode::Fifo),
        "fifo_relaxed" => Some(wgpu::PresentMode::FifoRelaxed),
        "mailbox" => Some(wgpu::PresentMode::Mailbox),
        _ => None,
    }
}
