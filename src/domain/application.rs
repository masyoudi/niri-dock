#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Application {
    pub desktop_file: String,
    pub name: String,
    pub icon_name: Option<String>,
    pub icon_serialized: Option<String>,
    pub matching_app_ids: Vec<String>,
}

impl Application {
    pub fn matches_app_id(&self, app_id: Option<&str>) -> bool {
        app_id.is_some_and(|candidate| {
            self.matching_app_ids
                .iter()
                .any(|known| known.eq_ignore_ascii_case(candidate))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::Application;

    #[test]
    fn application_matching_uses_explicit_runtime_ids() {
        let application = Application {
            desktop_file: "firefox.desktop".to_owned(),
            name: "Firefox".to_owned(),
            icon_name: Some("firefox".to_owned()),
            icon_serialized: None,
            matching_app_ids: vec!["org.mozilla.firefox".to_owned(), "firefox".to_owned()],
        };

        assert!(application.matches_app_id(Some("org.mozilla.firefox")));
        assert!(!application.matches_app_id(Some("thunar")));
        assert!(!application.matches_app_id(None));
    }
}
