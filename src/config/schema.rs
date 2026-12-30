use serde::{Deserialize, Serialize};

use super::ConfigValidationError;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub dock: DockConfig,
    pub behavior: BehaviorConfig,
    pub pinned: Vec<PinnedApplicationConfig>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DockConfig {
    pub position: Position,
    pub orientation: Orientation,
    pub scrollbar: ScrollbarMode,
    pub indicator_style: IndicatorStyle,
    pub background_mode: BackgroundMode,
    pub background_end_color: String,
    pub background_angle_deg: u16,
    pub max_width: u16,
    pub icon_size: u16,
    pub spacing: u16,
    pub padding: u16,
    pub inset_px: u8,
    pub corner_radius: u16,
    pub opacity_percent: u8,
    pub background_color: String,
    pub border_width: u8,
    pub border_style: BorderStyle,
    pub border_color: String,
    pub hover_scale_percent: u8,
    pub hover_animation_ms: u16,
}

impl Default for DockConfig {
    fn default() -> Self {
        Self {
            position: Position::Bottom,
            orientation: Orientation::Horizontal,
            scrollbar: ScrollbarMode::Hidden,
            indicator_style: IndicatorStyle::Pill,
            background_mode: BackgroundMode::LinearGradient,
            background_end_color: "#172b45".to_owned(),
            background_angle_deg: 135,
            max_width: 1_100,
            icon_size: 38,
            spacing: 5,
            padding: 5,
            inset_px: 8,
            corner_radius: 16,
            opacity_percent: 92,
            background_color: "#0b0f16".to_owned(),
            border_width: 1,
            border_style: BorderStyle::Solid,
            border_color: "#78d6ff4d".to_owned(),
            hover_scale_percent: 115,
            hover_animation_ms: 140,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BehaviorConfig {
    pub visibility: VisibilityMode,
    pub animation_style: AnimationStyle,
    pub show_delay_ms: u16,
    pub hide_delay_ms: u16,
    pub animation_duration_ms: u16,
    pub trigger_thickness_px: u8,
    pub workspace_mode: WorkspaceMode,
    pub renderer_backend: RendererBackend,
    pub monitor: Option<String>,
}

impl Default for BehaviorConfig {
    fn default() -> Self {
        Self {
            visibility: VisibilityMode::AutoHide,
            animation_style: AnimationStyle::Slide,
            show_delay_ms: 120,
            hide_delay_ms: 600,
            animation_duration_ms: 220,
            trigger_thickness_px: 12,
            workspace_mode: WorkspaceMode::ActiveWorkspace,
            renderer_backend: RendererBackend::Vulkan,
            monitor: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PinnedApplicationConfig {
    pub desktop_file: String,
    #[serde(default)]
    pub match_app_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    Bottom,
    Top,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Orientation {
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ScrollbarMode {
    Hidden,
    Automatic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IndicatorStyle {
    Dot,
    Pill,
    Bordered,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BackgroundMode {
    Solid,
    LinearGradient,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BorderStyle {
    Solid,
    Dashed,
    Dotted,
    Double,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VisibilityMode {
    AutoHide,
    AlwaysVisible,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AnimationStyle {
    Fade,
    Slide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorkspaceMode {
    ActiveWorkspace,
    AllWorkspaces,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RendererBackend {
    Vulkan,
    Gl,
    Auto,
}

impl Config {
    pub fn parse_and_validate(source: &str) -> Result<Self, ConfigValidationError> {
        let mut value: toml::Value = toml::from_str(source)
            .map_err(|error| ConfigValidationError::parse(error.to_string()))?;
        if let Some(dock) = value.get_mut("dock").and_then(toml::Value::as_table_mut) {
            for key in [
                "shadow_x",
                "shadow_y",
                "shadow_blur",
                "shadow_spread",
                "shadow_color",
            ] {
                dock.remove(key);
            }
        }
        let config: Self = value
            .try_into()
            .map_err(|error: toml::de::Error| ConfigValidationError::parse(error.to_string()))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), ConfigValidationError> {
        let mut problems = Vec::new();

        if self.dock.position != Position::Bottom {
            problems.push("dock.position currently supports only bottom".to_owned());
        }
        if self.dock.orientation != Orientation::Horizontal {
            problems.push("dock.orientation currently supports only horizontal".to_owned());
        }
        if !(16..=256).contains(&self.dock.icon_size) {
            problems.push("dock.icon_size must be between 16 and 256".to_owned());
        }
        if self.dock.spacing > 128 {
            problems.push("dock.spacing must be at most 128".to_owned());
        }
        if !(320..=8_192).contains(&self.dock.max_width) {
            problems.push("dock.max_width must be between 320 and 8192".to_owned());
        }
        if self.dock.padding > 128 {
            problems.push("dock.padding must be at most 128".to_owned());
        }
        if self.dock.corner_radius > 128 {
            problems.push("dock.corner_radius must be at most 128".to_owned());
        }
        if self.dock.inset_px > 48 {
            problems.push("dock.inset_px must be at most 48".to_owned());
        }
        if self.dock.opacity_percent > 100 {
            problems.push("dock.opacity_percent must be between 0 and 100".to_owned());
        }
        if !(100..=150).contains(&self.dock.hover_scale_percent) {
            problems.push("dock.hover_scale_percent must be between 100 and 150".to_owned());
        }
        if self.dock.hover_animation_ms > 1_000 {
            problems.push("dock.hover_animation_ms must be at most 1000".to_owned());
        }
        if !is_hex_color(&self.dock.background_color) {
            problems.push("dock.background_color must be #RRGGBB or #RRGGBBAA".to_owned());
        }
        if !is_hex_color(&self.dock.background_end_color) {
            problems.push("dock.background_end_color must be #RRGGBB or #RRGGBBAA".to_owned());
        }
        if self.dock.background_angle_deg > 359 {
            problems.push("dock.background_angle_deg must be between 0 and 359".to_owned());
        }
        if self.dock.border_width > 16 {
            problems.push("dock.border_width must be at most 16".to_owned());
        }
        if !is_hex_color(&self.dock.border_color) {
            problems.push("dock.border_color must be #RRGGBB or #RRGGBBAA".to_owned());
        }
        if self.behavior.show_delay_ms > 10_000 {
            problems.push("behavior.show_delay_ms must be at most 10000".to_owned());
        }
        if self.behavior.hide_delay_ms > 60_000 {
            problems.push("behavior.hide_delay_ms must be at most 60000".to_owned());
        }
        if self.behavior.animation_duration_ms > 10_000 {
            problems.push("behavior.animation_duration_ms must be at most 10000".to_owned());
        }
        if !(1..=64).contains(&self.behavior.trigger_thickness_px) {
            problems.push("behavior.trigger_thickness_px must be between 1 and 64".to_owned());
        }
        if self
            .behavior
            .monitor
            .as_ref()
            .is_some_and(|monitor| monitor.trim().is_empty())
        {
            problems.push("behavior.monitor must not be empty when specified".to_owned());
        }

        let mut pinned_desktop_files = std::collections::HashSet::new();
        for (index, pinned) in self.pinned.iter().enumerate() {
            if pinned.desktop_file.trim().is_empty() {
                problems.push(format!("pinned[{index}].desktop_file must not be empty"));
            } else if !pinned.desktop_file.ends_with(".desktop") {
                problems.push(format!("pinned[{index}].desktop_file must end in .desktop"));
            } else if !pinned_desktop_files.insert(pinned.desktop_file.to_lowercase()) {
                problems.push(format!(
                    "pinned[{index}].desktop_file duplicates an earlier pinned entry"
                ));
            }
            if pinned.match_app_ids.iter().any(|id| id.trim().is_empty()) {
                problems.push(format!(
                    "pinned[{index}].match_app_ids must not contain empty IDs"
                ));
            }
        }

        if problems.is_empty() {
            Ok(())
        } else {
            Err(ConfigValidationError::invalid(problems))
        }
    }
}

fn is_hex_color(value: &str) -> bool {
    let Some(hex) = value.strip_prefix('#') else {
        return false;
    };
    matches!(hex.len(), 6 | 8) && hex.bytes().all(|byte| byte.is_ascii_hexdigit())
}
