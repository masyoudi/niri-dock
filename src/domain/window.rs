use super::WorkspaceId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowId(pub u64);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    pub id: WindowId,
    pub app_id: Option<String>,
    pub workspace_id: Option<WorkspaceId>,
    pub is_focused: bool,
    pub is_floating: bool,
    pub is_urgent: bool,
}
