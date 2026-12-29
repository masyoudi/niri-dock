use crate::domain::{Window, WindowId, Workspace, WorkspaceId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompositorEvent {
    OverviewOpenedOrClosed(bool),
    WorkspacesChanged(Vec<Workspace>),
    WorkspaceActivated {
        id: WorkspaceId,
        focused: bool,
    },
    WorkspaceActiveWindowChanged {
        workspace_id: WorkspaceId,
        active_window_id: Option<WindowId>,
    },
    WindowsChanged(Vec<Window>),
    WindowOpenedOrChanged(Window),
    WindowClosed(WindowId),
    WindowFocusChanged(Option<WindowId>),
}
