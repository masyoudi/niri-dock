use super::{Application, Window, WindowId};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApplicationGroup {
    pub key: String,
    pub application: Option<Application>,
    pub runtime_app_id: Option<String>,
    pub window_ids: Vec<WindowId>,
    pub focused_window_id: Option<WindowId>,
}

impl ApplicationGroup {
    pub fn is_running(&self) -> bool {
        !self.window_ids.is_empty()
    }

    pub fn window_count(&self) -> usize {
        self.window_ids.len()
    }
}

pub fn group_windows(windows: &[Window], applications: &[Application]) -> Vec<ApplicationGroup> {
    let mut applications_by_id = HashMap::new();
    for application in applications {
        for app_id in &application.matching_app_ids {
            applications_by_id
                .entry(app_id.to_lowercase())
                .or_insert_with(|| application.clone());
        }
    }

    let mut groups = Vec::<ApplicationGroup>::new();
    for window in windows {
        let application = window
            .app_id
            .as_ref()
            .and_then(|app_id| applications_by_id.get(&app_id.to_lowercase()).cloned());
        let key = application.as_ref().map_or_else(
            || {
                window.app_id.as_ref().map_or_else(
                    || format!("window:{}", window.id.0),
                    |app_id| format!("runtime:{}", app_id.to_lowercase()),
                )
            },
            |app| format!("desktop:{}", app.desktop_file.to_lowercase()),
        );
        let key = format!("{key}:window:{}", window.id.0);
        groups.push(ApplicationGroup {
            key,
            application,
            runtime_app_id: window.app_id.clone(),
            window_ids: vec![window.id],
            focused_window_id: window.is_focused.then_some(window.id),
        });
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::group_windows;
    use crate::domain::{Application, Window, WindowId, WorkspaceId};

    fn window(id: u64, app_id: Option<&str>, focused: bool) -> Window {
        Window {
            id: WindowId(id),
            app_id: app_id.map(str::to_owned),
            workspace_id: Some(WorkspaceId(1)),
            is_focused: focused,
            is_floating: false,
            is_urgent: false,
        }
    }

    fn firefox() -> Application {
        Application {
            desktop_file: "org.mozilla.firefox.desktop".to_owned(),
            name: "Firefox".to_owned(),
            icon_name: Some("firefox".to_owned()),
            icon_serialized: None,
            matching_app_ids: vec!["org.mozilla.firefox".to_owned()],
        }
    }

    #[test]
    fn keeps_multiple_windows_as_individual_items_with_exact_focus() {
        let windows = vec![
            window(1, Some("org.mozilla.firefox"), false),
            window(2, Some("org.mozilla.firefox"), true),
        ];
        let groups = group_windows(&windows, &[firefox()]);

        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].window_count(), 1);
        assert_eq!(groups[0].focused_window_id, None);
        assert_eq!(groups[1].focused_window_id, Some(WindowId(2)));
        assert_eq!(groups[0].application.as_ref().unwrap().name, "Firefox");
    }

    #[test]
    fn unknown_ids_group_safely_and_missing_ids_stay_separate() {
        let windows = vec![
            window(1, Some("custom-app"), false),
            window(2, Some("custom-app"), true),
            window(3, Some("another-app"), false),
            window(4, None, false),
            window(5, None, false),
        ];
        let groups = group_windows(&windows, &[]);

        assert_eq!(groups.len(), 5);
        assert!(groups.iter().all(|group| group.window_count() == 1));
    }
}
