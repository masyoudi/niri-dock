use std::env;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::domain::{Window, Workspace};

use super::events::CompositorEvent;
use super::parser::{parse_snapshot_windows, parse_snapshot_workspaces, parse_wire_event};
use super::state::NiriState;

#[derive(Debug, Clone)]
pub enum IpcUpdateKind {
    Connected,
    Event(&'static str),
    Malformed(String),
    Disconnected(String),
}

#[derive(Debug, Clone)]
pub struct IpcUpdate {
    pub kind: IpcUpdateKind,
    pub received_at: Instant,
    pub state: Option<Arc<NiriState>>,
}

#[derive(Debug, Clone, Default)]
pub struct IpcClient {
    socket_path: Option<PathBuf>,
}

impl IpcClient {
    pub fn from_environment() -> Self {
        Self {
            socket_path: env::var_os("NIRI_SOCKET").map(PathBuf::from),
        }
    }

    pub fn spawn<F>(&self, callback: F) -> JoinHandle<()>
    where
        F: Fn(IpcUpdate) + Send + Sync + 'static,
    {
        let socket_path = self.socket_path.clone();
        thread::spawn(move || run_client(socket_path, callback))
    }

    #[allow(dead_code)]
    pub fn snapshot(&self) -> Result<(Vec<Workspace>, Vec<Window>), String> {
        let path = self
            .socket_path
            .as_ref()
            .ok_or_else(|| "NIRI_SOCKET is not set".to_owned())?;
        let workspaces = parse_snapshot_workspaces(&request(path, "Workspaces")?)?;
        let windows = parse_snapshot_windows(&request(path, "Windows")?)?;
        Ok((workspaces, windows))
    }

    pub fn focus_window(&self, window_id: u64) -> Result<(), String> {
        let request = serde_json::json!({
            "Action": { "FocusWindow": { "id": window_id } }
        });
        self.send_action("FocusWindow", request)
    }

    pub fn close_window(&self, window_id: u64) -> Result<(), String> {
        let request = serde_json::json!({
            "Action": { "CloseWindow": { "id": window_id } }
        });
        self.send_action("CloseWindow", request)
    }

    fn send_action(&self, action: &str, request: Value) -> Result<(), String> {
        let path = self
            .socket_path
            .as_ref()
            .ok_or_else(|| "NIRI_SOCKET is not set".to_owned())?;
        let mut stream = UnixStream::connect(path).map_err(|error| error.to_string())?;
        set_request_timeouts(&stream).map_err(|error| error.to_string())?;
        writeln!(stream, "{request}").map_err(|error| error.to_string())?;
        stream.flush().map_err(|error| error.to_string())?;

        let mut line = String::new();
        BufReader::new(stream)
            .read_line(&mut line)
            .map_err(|error| error.to_string())?;
        let response: Value = serde_json::from_str(&line).map_err(|error| error.to_string())?;
        if let Some(error) = response.get("Err") {
            return Err(format!("Niri rejected {action}: {error}"));
        }
        if response.get("Ok").is_some() {
            Ok(())
        } else {
            Err(format!("Niri response for {action} has no Ok payload"))
        }
    }
}

fn run_client<F>(socket_path: Option<PathBuf>, callback: F)
where
    F: Fn(IpcUpdate) + Send + Sync + 'static,
{
    let mut state = Arc::new(NiriState::default());
    let mut error_notified = false;

    loop {
        let result = snapshot_from_path(socket_path.as_deref());
        match result {
            Ok((workspaces, windows)) => {
                Arc::make_mut(&mut state).replace_snapshots(workspaces, windows);
                error_notified = false;
                notify(
                    &callback,
                    IpcUpdateKind::Connected,
                    Some(&state),
                    Instant::now(),
                );
                match stream_events(socket_path.as_deref(), &mut state, &callback) {
                    Ok(()) => notify(
                        &callback,
                        IpcUpdateKind::Disconnected("event stream closed".to_owned()),
                        None,
                        Instant::now(),
                    ),
                    Err(error) => notify(
                        &callback,
                        IpcUpdateKind::Disconnected(error),
                        None,
                        Instant::now(),
                    ),
                }
            }
            Err(error) if !error_notified => {
                notify(
                    &callback,
                    IpcUpdateKind::Disconnected(error),
                    None,
                    Instant::now(),
                );
                error_notified = true;
            }
            Err(_) => {}
        }
        thread::sleep(std::time::Duration::from_secs(1));
    }
}

fn snapshot_from_path(
    path: Option<&std::path::Path>,
) -> Result<(Vec<Workspace>, Vec<Window>), String> {
    let path = path.ok_or_else(|| "NIRI_SOCKET is not set".to_owned())?;
    let workspaces = parse_snapshot_workspaces(&request(path, "Workspaces")?)?;
    let windows = parse_snapshot_windows(&request(path, "Windows")?)?;
    Ok((workspaces, windows))
}

fn request(path: &std::path::Path, request_name: &str) -> Result<Value, String> {
    let mut stream = UnixStream::connect(path).map_err(|error| error.to_string())?;
    set_request_timeouts(&stream).map_err(|error| error.to_string())?;
    writeln!(stream, "{request_name:?}").map_err(|error| error.to_string())?;
    stream.flush().map_err(|error| error.to_string())?;

    let mut line = String::new();
    BufReader::new(stream)
        .read_line(&mut line)
        .map_err(|error| error.to_string())?;
    let response: Value = serde_json::from_str(&line).map_err(|error| error.to_string())?;
    if let Some(error) = response.get("Err") {
        return Err(format!("Niri rejected {request_name}: {error}"));
    }
    response
        .get("Ok")
        .cloned()
        .ok_or_else(|| format!("Niri response for {request_name} has no Ok payload"))
}

fn set_request_timeouts(stream: &UnixStream) -> std::io::Result<()> {
    let timeout = Some(Duration::from_secs(2));
    stream.set_read_timeout(timeout)?;
    stream.set_write_timeout(timeout)
}

fn stream_events<F>(
    path: Option<&std::path::Path>,
    state: &mut Arc<NiriState>,
    callback: &F,
) -> Result<(), String>
where
    F: Fn(IpcUpdate),
{
    let path = path.ok_or_else(|| "NIRI_SOCKET is not set".to_owned())?;
    let mut stream = UnixStream::connect(path).map_err(|error| error.to_string())?;
    writeln!(stream, "\"EventStream\"").map_err(|error| error.to_string())?;
    stream.flush().map_err(|error| error.to_string())?;
    stream
        .shutdown(std::net::Shutdown::Write)
        .map_err(|error| error.to_string())?;

    for line in BufReader::new(stream).lines() {
        let line = line.map_err(|error| error.to_string())?;
        let received_at = Instant::now();
        let value: Value = match serde_json::from_str(&line) {
            Ok(value) => value,
            Err(error) => {
                notify(
                    callback,
                    IpcUpdateKind::Malformed(error.to_string()),
                    None,
                    received_at,
                );
                continue;
            }
        };
        let parsed = match parse_wire_event(&value) {
            Ok(parsed) => parsed,
            Err(error) => {
                notify(callback, IpcUpdateKind::Malformed(error), None, received_at);
                continue;
            }
        };
        if let Some(event) = parsed {
            let kind = event_name(&event);
            if Arc::make_mut(state).apply(event) {
                notify(
                    callback,
                    IpcUpdateKind::Event(kind),
                    Some(state),
                    received_at,
                );
            }
        }
    }
    Ok(())
}

fn event_name(event: &CompositorEvent) -> &'static str {
    match event {
        CompositorEvent::OverviewOpenedOrClosed(_) => "OverviewOpenedOrClosed",
        CompositorEvent::WorkspacesChanged(_) => "WorkspacesChanged",
        CompositorEvent::WorkspaceActivated { .. } => "WorkspaceActivated",
        CompositorEvent::WorkspaceActiveWindowChanged { .. } => "WorkspaceActiveWindowChanged",
        CompositorEvent::WindowsChanged(_) => "WindowsChanged",
        CompositorEvent::WindowOpenedOrChanged(_) => "WindowOpenedOrChanged",
        CompositorEvent::WindowClosed(_) => "WindowClosed",
        CompositorEvent::WindowFocusChanged(_) => "WindowFocusChanged",
    }
}

fn notify<F>(
    callback: &F,
    kind: IpcUpdateKind,
    state: Option<&Arc<NiriState>>,
    received_at: Instant,
) where
    F: Fn(IpcUpdate),
{
    callback(IpcUpdate {
        kind,
        received_at,
        state: state.map(Arc::clone),
    });
}
