use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use std::ffi::OsString;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::thread;
use std::time::Duration;

pub(crate) const USAGE: &str = "\
Usage: niri-dock [--show | --hide | --toggle]

With no arguments, starts the dock if it is not already running.
--show, --hide, and --toggle send a command to the running dock instance.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DockCommand {
    Show,
    Hide,
    Toggle,
}

impl DockCommand {
    fn as_str(self) -> &'static str {
        match self {
            Self::Show => "show",
            Self::Hide => "hide",
            Self::Toggle => "toggle",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "show" => Some(Self::Show),
            "hide" => Some(Self::Hide),
            "toggle" => Some(Self::Toggle),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CliAction {
    Run { command: Option<DockCommand> },
    Help,
    Version,
}

pub(crate) fn parse_args(args: impl IntoIterator<Item = OsString>) -> Result<CliAction, String> {
    let mut command = None;
    for arg in args {
        let value = arg
            .into_string()
            .map_err(|_| "arguments must be valid UTF-8".to_owned())?;
        match value.as_str() {
            "-h" | "--help" => return Ok(CliAction::Help),
            "-V" | "--version" => return Ok(CliAction::Version),
            "--show" => set_command(&mut command, DockCommand::Show)?,
            "--hide" => set_command(&mut command, DockCommand::Hide)?,
            "--toggle" => set_command(&mut command, DockCommand::Toggle)?,
            other => {
                return Err(format!("unknown argument `{other}`\n\n{USAGE}"));
            }
        }
    }
    Ok(CliAction::Run { command })
}

fn set_command(command: &mut Option<DockCommand>, value: DockCommand) -> Result<(), String> {
    if command.replace(value).is_some() {
        return Err(format!(
            "only one of --show, --hide, or --toggle may be used\n\n{USAGE}"
        ));
    }
    Ok(())
}

pub(crate) fn socket_path() -> PathBuf {
    if let Some(runtime_dir) = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
    {
        return runtime_dir.join("niri-dock.sock");
    }
    std::env::temp_dir().join("niri-dock.sock")
}

pub(crate) fn send_command(command: DockCommand) -> io::Result<()> {
    send_command_to(&socket_path(), command)
}

fn send_command_to(path: &Path, command: DockCommand) -> io::Result<()> {
    let mut stream = UnixStream::connect(path)?;
    stream.set_write_timeout(Some(Duration::from_millis(500)))?;
    writeln!(stream, "{}", command.as_str())?;
    stream.flush()
}

pub(crate) fn is_running() -> io::Result<bool> {
    is_running_at(&socket_path())
}

fn is_running_at(path: &Path) -> io::Result<bool> {
    match UnixStream::connect(path) {
        Ok(_) => Ok(true),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
            ) =>
        {
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

pub(crate) fn bind_listener() -> io::Result<UnixListener> {
    let path = socket_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    match UnixListener::bind(&path) {
        Ok(listener) => Ok(listener),
        Err(error) if error.kind() == io::ErrorKind::AddrInUse => {
            if UnixStream::connect(&path).is_ok() {
                return Err(io::Error::new(
                    io::ErrorKind::AddrInUse,
                    "another niri-dock instance is already listening",
                ));
            }
            std::fs::remove_file(&path)?;
            UnixListener::bind(&path)
        }
        Err(error) => Err(error),
    }
}

static COMMAND_RECEIVER: OnceLock<Mutex<Option<UnboundedReceiver<DockCommand>>>> = OnceLock::new();

pub(crate) fn install_listener(listener: UnixListener) {
    let (sender, receiver) = unbounded();
    let _ = COMMAND_RECEIVER.set(Mutex::new(Some(receiver)));
    thread::spawn(move || run_listener(listener, sender));
}

pub(crate) fn take_command_receiver() -> Option<UnboundedReceiver<DockCommand>> {
    let receiver = COMMAND_RECEIVER.get()?;
    let mut guard = receiver
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    guard.take()
}

fn run_listener(listener: UnixListener, sender: UnboundedSender<DockCommand>) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            continue;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
        let Some(command) = read_command(stream) else {
            continue;
        };
        if sender.unbounded_send(command).is_err() {
            break;
        }
    }
}

fn read_command(stream: UnixStream) -> Option<DockCommand> {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).ok()?;
    DockCommand::parse(&line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn parses_cli_flags() {
        assert_eq!(
            parse_args(Vec::<OsString>::new()).expect("no args"),
            CliAction::Run { command: None }
        );
        assert_eq!(
            parse_args([OsString::from("--show")]).expect("show flag"),
            CliAction::Run {
                command: Some(DockCommand::Show)
            }
        );
        assert_eq!(
            parse_args([OsString::from("--toggle")]).expect("toggle flag"),
            CliAction::Run {
                command: Some(DockCommand::Toggle)
            }
        );
        assert!(parse_args([OsString::from("--hidden")]).is_err());
        assert!(parse_args([OsString::from("--show"), OsString::from("--hide")]).is_err());
        assert_eq!(
            parse_args([OsString::from("--help")]).expect("help flag"),
            CliAction::Help
        );
    }

    #[test]
    fn sends_and_reads_commands_over_socket() {
        let path = std::env::temp_dir().join(format!(
            "niri-dock-ipc-test-{}-{}.sock",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock should be after epoch")
                .as_nanos()
        ));
        let listener = UnixListener::bind(&path).expect("test listener should bind");
        send_command_to(&path, DockCommand::Toggle).expect("command should send");
        let (stream, _) = listener.accept().expect("listener should accept");
        assert_eq!(read_command(stream), Some(DockCommand::Toggle));
        assert!(is_running_at(&path).expect("running check should work"));
        fs::remove_file(&path).expect("test socket should be removed");
        assert!(!is_running_at(&path).expect("stopped check should work"));
    }
}
