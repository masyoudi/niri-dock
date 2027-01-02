use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigValidationError {
    issues: Vec<String>,
}

impl ConfigValidationError {
    pub(super) fn parse(message: String) -> Self {
        Self {
            issues: vec![format!("TOML parse error: {message}")],
        }
    }

    pub(super) fn invalid(issues: Vec<String>) -> Self {
        Self { issues }
    }

    #[allow(dead_code)]
    pub fn issues(&self) -> &[String] {
        &self.issues
    }
}

impl fmt::Display for ConfigValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.issues.join("; "))
    }
}

impl std::error::Error for ConfigValidationError {}

#[cfg(test)]
mod tests {
    use super::super::Config;

    #[test]
    fn defaults_are_valid_and_match_prd() {
        let config = Config::default();

        assert!(config.validate().is_ok());
        assert_eq!(config.dock.icon_size, 38);
        assert_eq!(config.dock.spacing, 5);
        assert_eq!(config.dock.padding, 5);
        assert_eq!(config.behavior.show_delay_ms, 120);
        assert_eq!(config.behavior.hide_delay_ms, 600);
        assert_eq!(config.behavior.animation_duration_ms, 220);
        assert_eq!(config.behavior.trigger_thickness_px, 12);
    }

    #[test]
    fn checked_in_default_file_parses_and_matches_builtin_defaults() {
        let config = Config::parse_and_validate(include_str!("../../config/default.toml"))
            .expect("checked-in default config should parse");

        assert_eq!(config, Config::default());
    }

    #[test]
    fn parses_example_config_and_desktop_entry_pins() {
        let config = Config::parse_and_validate(
            r#"
                [dock]
                position = "bottom"
                icon_size = 48
                spacing = 10

                [behavior]
                visibility = "auto-hide"

                [[pinned]]
                desktop_file = "firefox.desktop"
                match_app_ids = ["firefox", "org.mozilla.firefox"]
            "#,
        )
        .expect("example config should parse");

        assert_eq!(config.pinned.len(), 1);
        assert_eq!(config.pinned[0].desktop_file, "firefox.desktop");
    }

    #[test]
    fn accepts_all_positions_without_orientation() {
        for position in ["top", "left", "right", "bottom"] {
            let source = format!("[dock]\nposition = \"{position}\"\n");
            let config = Config::parse_and_validate(&source)
                .unwrap_or_else(|error| panic!("{position} should parse: {error}"));
            assert!(
                !toml::to_string(&config)
                    .expect("config should serialize")
                    .contains("orientation")
            );
        }

        // Older configs that still carry orientation keep loading.
        let legacy =
            Config::parse_and_validate("[dock]\nposition = \"left\"\norientation = \"vertical\"\n")
                .expect("legacy orientation should be accepted");
        assert!(
            !toml::to_string(&legacy)
                .expect("config should serialize")
                .contains("orientation")
        );
    }

    #[test]
    fn rejects_invalid_values_and_unknown_fields() {
        let invalid = Config::parse_and_validate(
            r#"
                [dock]
                icon_size = 0
                opacity_percent = 120
                background_color = "red"
                typo_field = true
            "#,
        );

        assert!(invalid.is_err());
        let error = invalid.expect_err("invalid values should fail validation");
        assert!(!error.issues().is_empty());
    }
}
