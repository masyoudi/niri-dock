mod loader;
mod schema;
mod validation;

pub use loader::{config_path, load_user_config, save_user_config};
pub use schema::{
    AnimationStyle, BackgroundMode, BorderStyle, Config, DockConfig, IndicatorStyle,
    PinnedApplicationConfig, Position, RendererBackend, ScrollbarMode, VisibilityMode,
    WorkspaceMode,
};
pub use validation::ConfigValidationError;

pub fn dock_pill_height(dock: &DockConfig) -> u32 {
    u32::from(dock.icon_size)
        .saturating_add(u32::from(dock.padding).saturating_mul(2))
        .saturating_add(26)
        .saturating_add(if dock.scrollbar == ScrollbarMode::Automatic {
            10
        } else {
            0
        })
}

pub fn dock_items_width(
    icon_size: u16,
    padding: u16,
    spacing: u16,
    item_count: usize,
    has_separator: bool,
) -> u32 {
    let count = u32::try_from(item_count).unwrap_or(u32::MAX);
    let item_width = u32::from(icon_size).saturating_add(u32::from(padding).saturating_mul(2));
    count
        .saturating_add(1)
        .saturating_mul(item_width)
        .saturating_add(count.saturating_mul(u32::from(spacing)))
        .saturating_add(if has_separator {
            u32::from(spacing).saturating_add(1)
        } else {
            0
        })
}
