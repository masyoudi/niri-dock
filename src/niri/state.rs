use std::collections::{HashMap, HashSet};

use crate::domain::{Window, Workspace};
use crate::domain::{WindowId, WorkspaceId};

use super::events::CompositorEvent;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NiriState {
    pub overview_open: bool,
    pub workspaces: Vec<Workspace>,
    pub windows: Vec<Window>,
}

impl NiriState {
    pub fn replace_snapshots(&mut self, workspaces: Vec<Workspace>, windows: Vec<Window>) {
        self.workspaces = deduplicate_workspaces(workspaces);
        self.windows = reconcile_windows(&self.windows, windows);
    }

    pub fn apply(&mut self, event: CompositorEvent) -> bool {
        match event {
            CompositorEvent::OverviewOpenedOrClosed(is_open) => {
                let changed = self.overview_open != is_open;
                self.overview_open = is_open;
                changed
            }
            CompositorEvent::WorkspacesChanged(workspaces) => {
                let workspaces = deduplicate_workspaces(workspaces);
                if self.workspaces == workspaces {
                    return false;
                }
                self.workspaces = workspaces;
                true
            }
            CompositorEvent::WorkspaceActivated { id, focused } => {
                let mut changed = false;
                if focused {
                    for workspace in &mut self.workspaces {
                        let should_focus = workspace.id == id;
                        changed |= workspace.is_focused != should_focus;
                        workspace.is_focused = should_focus;
                    }
                }
                let active_output = self
                    .workspaces
                    .iter()
                    .find(|workspace| workspace.id == id)
                    .and_then(|workspace| workspace.output.clone());
                for workspace in &mut self.workspaces {
                    if workspace.id == id {
                        changed |= !workspace.is_active;
                        workspace.is_active = true;
                    } else if active_output.is_some()
                        && workspace.output == active_output
                        && workspace.is_active
                    {
                        workspace.is_active = false;
                        changed = true;
                    }
                }
                changed
            }
            CompositorEvent::WorkspaceActiveWindowChanged {
                workspace_id,
                active_window_id,
            } => {
                let Some(workspace) = self
                    .workspaces
                    .iter_mut()
                    .find(|item| item.id == workspace_id)
                else {
                    return false;
                };
                if workspace.active_window_id == active_window_id {
                    return false;
                }
                workspace.active_window_id = active_window_id;
                true
            }
            CompositorEvent::WindowsChanged(windows) => {
                let windows = reconcile_windows(&self.windows, windows);
                if self.windows == windows {
                    return false;
                }
                self.windows = windows;
                true
            }
            CompositorEvent::WindowOpenedOrChanged(window) => {
                let Some(existing) = self.windows.iter_mut().find(|item| item.id == window.id)
                else {
                    self.windows.push(window);
                    return true;
                };
                if *existing == window {
                    return false;
                }
                *existing = window;
                true
            }
            CompositorEvent::WindowClosed(id) => {
                let old_len = self.windows.len();
                self.windows.retain(|window| window.id != id);
                old_len != self.windows.len()
            }
            CompositorEvent::WindowFocusChanged(focused_id) => {
                let mut changed = false;
                for window in &mut self.windows {
                    let should_focus = Some(window.id) == focused_id;
                    changed |= window.is_focused != should_focus;
                    window.is_focused = should_focus;
                }
                changed
            }
        }
    }
}

fn deduplicate_windows(windows: Vec<Window>) -> Vec<Window> {
    let mut seen = HashSet::<WindowId>::new();
    windows
        .into_iter()
        .filter(|window| seen.insert(window.id))
        .collect()
}

fn reconcile_windows(previous: &[Window], incoming: Vec<Window>) -> Vec<Window> {
    let incoming = deduplicate_windows(incoming);
    let mut order = Vec::with_capacity(incoming.len());
    let mut remaining: HashMap<WindowId, Window> = incoming
        .into_iter()
        .map(|window| {
            order.push(window.id);
            (window.id, window)
        })
        .collect();
    let mut ordered = Vec::with_capacity(remaining.len());
    for window in previous {
        if let Some(window) = remaining.remove(&window.id) {
            ordered.push(window);
        }
    }
    for id in order {
        if let Some(window) = remaining.remove(&id) {
            ordered.push(window);
        }
    }
    ordered
}

fn deduplicate_workspaces(workspaces: Vec<Workspace>) -> Vec<Workspace> {
    let mut seen = HashSet::<WorkspaceId>::new();
    workspaces
        .into_iter()
        .filter(|workspace| seen.insert(workspace.id))
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::domain::{Window, WindowId, Workspace, WorkspaceId};

    use super::NiriState;
    use crate::niri::events::CompositorEvent;

    fn window(id: u64, focused: bool) -> Window {
        Window {
            id: WindowId(id),
            app_id: Some("org.example.App".to_owned()),
            workspace_id: Some(WorkspaceId(1)),
            is_focused: focused,
            is_floating: false,
            is_urgent: false,
        }
    }

    fn workspace(id: u64) -> Workspace {
        Workspace {
            id: WorkspaceId(id),
            index: id,
            name: None,
            output: Some("eDP-1".to_owned()),
            active_window_id: None,
            is_active: id == 1,
            is_focused: id == 1,
        }
    }

    #[test]
    fn window_updates_are_upserts_and_close_is_idempotent() {
        let mut state = NiriState {
            overview_open: false,
            windows: vec![window(7, false)],
            workspaces: vec![workspace(1)],
        };

        assert!(state.apply(CompositorEvent::WindowOpenedOrChanged(window(7, true))));
        assert_eq!(state.windows.len(), 1);
        assert!(state.windows[0].is_focused);
        assert!(!state.apply(CompositorEvent::WindowClosed(WindowId(99))));
        assert!(state.apply(CompositorEvent::WindowClosed(WindowId(7))));
        assert!(state.windows.is_empty());
    }

    #[test]
    fn full_snapshot_replaces_state_and_deduplicates_ids() {
        let mut state = NiriState::default();
        state.replace_snapshots(
            vec![workspace(1), workspace(1)],
            vec![window(4, false), window(4, true)],
        );

        assert_eq!(state.workspaces.len(), 1);
        assert_eq!(state.windows.len(), 1);
        assert!(!state.windows[0].is_focused);
    }

    #[test]
    fn workspace_activation_changes_active_state_only_on_its_output() {
        let mut state = NiriState {
            overview_open: false,
            workspaces: vec![
                workspace(1),
                Workspace {
                    id: WorkspaceId(2),
                    index: 2,
                    name: None,
                    output: Some("eDP-1".to_owned()),
                    active_window_id: None,
                    is_active: false,
                    is_focused: false,
                },
                Workspace {
                    id: WorkspaceId(3),
                    index: 1,
                    name: None,
                    output: Some("HDMI-A-1".to_owned()),
                    active_window_id: None,
                    is_active: true,
                    is_focused: false,
                },
            ],
            windows: Vec::new(),
        };

        assert!(state.apply(CompositorEvent::WorkspaceActivated {
            id: WorkspaceId(2),
            focused: true,
        }));
        assert!(!state.workspaces[0].is_active);
        assert!(state.workspaces[1].is_active);
        assert!(state.workspaces[1].is_focused);
        assert!(state.workspaces[2].is_active);
    }
}
