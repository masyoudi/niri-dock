use super::WindowId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorkspaceId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    pub id: WorkspaceId,
    pub index: u64,
    pub name: Option<String>,
    pub output: Option<String>,
    pub active_window_id: Option<WindowId>,
    pub is_active: bool,
    pub is_focused: bool,
}
