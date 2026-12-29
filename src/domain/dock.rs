use super::{Window, Workspace};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DockVisibility {
    #[default]
    Hidden,
    Showing,
    Visible,
    Hiding,
}

#[derive(Debug, Clone, Default)]
pub struct DockState {
    pub windows: Vec<Window>,
    pub workspaces: Vec<Workspace>,
    pub visibility: DockVisibility,
}

#[cfg(test)]
mod tests {
    use super::{DockState, DockVisibility};

    #[test]
    fn default_state_is_empty_and_hidden() {
        let state = DockState::default();

        assert!(state.windows.is_empty());
        assert!(state.workspaces.is_empty());
        assert_eq!(state.visibility, DockVisibility::Hidden);
    }
}
