use super::{Window, WorkspaceId};

pub fn windows_on_active_workspace(
    windows: &[Window],
    active_workspace: Option<WorkspaceId>,
) -> Vec<Window> {
    let Some(active_workspace) = active_workspace else {
        return Vec::new();
    };
    windows
        .iter()
        .filter(|window| window.workspace_id == Some(active_workspace))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::windows_on_active_workspace;
    use crate::domain::{Window, WindowId, WorkspaceId};

    fn window(id: u64, workspace_id: u64) -> Window {
        Window {
            id: WindowId(id),
            app_id: Some(format!("app-{id}")),
            workspace_id: Some(WorkspaceId(workspace_id)),
            is_focused: false,
            is_floating: false,
            is_urgent: false,
        }
    }

    #[test]
    fn filters_windows_to_active_workspace() {
        let windows = vec![window(1, 1), window(2, 2), window(3, 1)];
        let visible = windows_on_active_workspace(&windows, Some(WorkspaceId(1)));

        assert_eq!(
            visible.iter().map(|item| item.id).collect::<Vec<_>>(),
            vec![WindowId(1), WindowId(3)]
        );
    }

    #[test]
    fn no_active_workspace_produces_no_running_windows() {
        assert!(windows_on_active_workspace(&[window(1, 1)], None).is_empty());
    }
}
