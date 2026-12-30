use serde_json::Value;

use crate::domain::{Window, WindowId, Workspace, WorkspaceId};

use super::events::CompositorEvent;

pub fn parse_snapshot_workspaces(response: &Value) -> Result<Vec<Workspace>, String> {
    let entries = response
        .get("Workspaces")
        .and_then(Value::as_array)
        .ok_or_else(|| "workspace response has no Workspaces array".to_owned())?;
    entries.iter().map(parse_workspace).collect()
}

pub fn parse_snapshot_windows(response: &Value) -> Result<Vec<Window>, String> {
    let entries = response
        .get("Windows")
        .and_then(Value::as_array)
        .ok_or_else(|| "window response has no Windows array".to_owned())?;
    entries.iter().map(parse_window).collect()
}

pub fn parse_wire_event(value: &Value) -> Result<Option<CompositorEvent>, String> {
    let object = value
        .as_object()
        .ok_or_else(|| "event must be a JSON object".to_owned())?;
    if object.len() != 1 {
        return Err("event must have exactly one variant".to_owned());
    }
    let (kind, payload) = object.iter().next().expect("length checked");

    let event = match kind.as_str() {
        "OverviewOpenedOrClosed" => {
            CompositorEvent::OverviewOpenedOrClosed(required_bool(payload, "is_open")?)
        }
        "WorkspacesChanged" => {
            CompositorEvent::WorkspacesChanged(parse_workspace_list(payload.get("workspaces"))?)
        }
        "WorkspaceActivated" => CompositorEvent::WorkspaceActivated {
            id: WorkspaceId(required_u64(payload, "id")?),
            focused: required_bool(payload, "focused")?,
        },
        "WorkspaceActiveWindowChanged" => CompositorEvent::WorkspaceActiveWindowChanged {
            workspace_id: WorkspaceId(required_u64(payload, "workspace_id")?),
            active_window_id: optional_id(payload.get("active_window_id"))?.map(WindowId),
        },
        "WindowsChanged" => {
            CompositorEvent::WindowsChanged(parse_window_list(payload.get("windows"))?)
        }
        "WindowOpenedOrChanged" => CompositorEvent::WindowOpenedOrChanged(parse_window(
            payload
                .get("window")
                .ok_or_else(|| "WindowOpenedOrChanged has no window".to_owned())?,
        )?),
        "WindowClosed" => CompositorEvent::WindowClosed(WindowId(required_u64(payload, "id")?)),
        "WindowFocusChanged" => {
            CompositorEvent::WindowFocusChanged(optional_id(payload.get("id"))?.map(WindowId))
        }
        _ => return Ok(None),
    };

    Ok(Some(event))
}

fn parse_workspace_list(value: Option<&Value>) -> Result<Vec<Workspace>, String> {
    value
        .and_then(Value::as_array)
        .ok_or_else(|| "workspaces field must be an array".to_owned())?
        .iter()
        .map(parse_workspace)
        .collect()
}

fn parse_window_list(value: Option<&Value>) -> Result<Vec<Window>, String> {
    value
        .and_then(Value::as_array)
        .ok_or_else(|| "windows field must be an array".to_owned())?
        .iter()
        .map(parse_window)
        .collect()
}

fn parse_workspace(value: &Value) -> Result<Workspace, String> {
    Ok(Workspace {
        id: WorkspaceId(required_u64(value, "id")?),
        index: required_u64(value, "idx")?,
        name: optional_string(value, "name")?,
        output: optional_string(value, "output")?,
        active_window_id: optional_id(value.get("active_window_id"))?.map(WindowId),
        is_active: optional_bool(value, "is_active"),
        is_focused: optional_bool(value, "is_focused"),
    })
}

fn parse_window(value: &Value) -> Result<Window, String> {
    Ok(Window {
        id: WindowId(required_u64(value, "id")?),
        app_id: optional_string(value, "app_id")?,
        workspace_id: optional_id(value.get("workspace_id"))?.map(WorkspaceId),
        is_focused: optional_bool(value, "is_focused"),
        is_floating: optional_bool(value, "is_floating"),
        is_urgent: optional_bool(value, "is_urgent"),
    })
}

fn required_u64(value: &Value, field: &str) -> Result<u64, String> {
    value
        .get(field)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("{field} must be an unsigned integer"))
}

fn required_bool(value: &Value, field: &str) -> Result<bool, String> {
    value
        .get(field)
        .and_then(Value::as_bool)
        .ok_or_else(|| format!("{field} must be a boolean"))
}

fn optional_bool(value: &Value, field: &str) -> bool {
    value.get(field).and_then(Value::as_bool).unwrap_or(false)
}

fn optional_string(value: &Value, field: &str) -> Result<Option<String>, String> {
    match value.get(field) {
        Some(Value::Null) | None => Ok(None),
        Some(Value::String(value)) => Ok(Some(value.clone())),
        Some(_) => Err(format!("{field} must be a string or null")),
    }
}

fn optional_id(value: Option<&Value>) -> Result<Option<u64>, String> {
    match value {
        Some(Value::Null) | None => Ok(None),
        Some(value) => value
            .as_u64()
            .map(Some)
            .ok_or_else(|| "ID must be an unsigned integer or null".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::domain::{WindowId, WorkspaceId};

    use super::{parse_snapshot_windows, parse_snapshot_workspaces, parse_wire_event};
    use crate::niri::events::CompositorEvent;

    #[test]
    fn parses_snapshot_payloads_from_niri_shapes() {
        let workspaces = json!({
            "Workspaces": [{
                "id": 1,
                "idx": 1,
                "name": null,
                "output": "eDP-1",
                "is_active": true,
                "is_focused": true,
                "active_window_id": 8
            }]
        });
        let windows = json!({
            "Windows": [{
                "id": 8,
                "app_id": "firefox",
                "workspace_id": 1,
                "is_focused": true,
                "is_floating": false,
                "is_urgent": false
            }]
        });

        assert_eq!(parse_snapshot_workspaces(&workspaces).unwrap().len(), 1);
        assert_eq!(parse_snapshot_windows(&windows).unwrap()[0].id, WindowId(8));
    }

    #[test]
    fn parses_window_events_and_overview_state() {
        let event = json!({
            "WorkspaceActiveWindowChanged": {
                "workspace_id": 2,
                "active_window_id": null
            }
        });
        assert_eq!(
            parse_wire_event(&event).unwrap(),
            Some(CompositorEvent::WorkspaceActiveWindowChanged {
                workspace_id: WorkspaceId(2),
                active_window_id: None
            })
        );
        assert_eq!(
            parse_wire_event(&json!({"OverviewOpenedOrClosed":{"is_open":true}})).unwrap(),
            Some(CompositorEvent::OverviewOpenedOrClosed(true))
        );
    }

    #[test]
    fn malformed_event_returns_error_instead_of_panicking() {
        assert!(parse_wire_event(&json!({"WindowClosed": {"id": "bad"}})).is_err());
        assert!(parse_wire_event(&json!([])).is_err());
    }
}
