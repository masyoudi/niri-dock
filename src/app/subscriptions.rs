use super::pointer::pointer_events;
use super::{Message, PickerSpike};
use crate::niri;
use iced::Subscription;
use iced::keyboard::{self, Key, key::Named};
use iced::time::Instant;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub(crate) fn subscription(state: &PickerSpike) -> Subscription<Message> {
    let pointer_events = pointer_events(state);
    let key_events = if state.settings_open {
        iced::event::listen_with(|event, status, _window| match event {
            iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                match key.as_ref() {
                    Key::Named(Named::Escape) => Some(Message::EscapePressed),
                    Key::Named(Named::Tab) => Some(if modifiers.shift() {
                        Message::FocusPrevious
                    } else {
                        Message::FocusNext
                    }),
                    Key::Named(Named::Space) if status == iced::event::Status::Ignored => {
                        Some(Message::OpenFocusedSettingsChoice)
                    }
                    Key::Named(Named::ArrowDown) if status == iced::event::Status::Ignored => {
                        Some(Message::MoveSettingsChoice(1))
                    }
                    Key::Named(Named::ArrowUp) if status == iced::event::Status::Ignored => {
                        Some(Message::MoveSettingsChoice(-1))
                    }
                    Key::Named(Named::Enter) if status == iced::event::Status::Ignored => {
                        Some(Message::ActivateSettingsChoice)
                    }
                    Key::Named(Named::ArrowLeft) if status == iced::event::Status::Ignored => {
                        Some(Message::AdjustSettingsSlider(-1))
                    }
                    Key::Named(Named::ArrowRight) if status == iced::event::Status::Ignored => {
                        Some(Message::AdjustSettingsSlider(1))
                    }
                    _ => None,
                }
            }
            _ => None,
        })
    } else if state.picker_open && state.context_target.is_none() {
        iced::event::listen_with(|event, _status, _window| match event {
            iced::Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) => match key.as_ref() {
                Key::Named(Named::ArrowDown) => Some(Message::MoveSelection(1)),
                Key::Named(Named::ArrowUp) => Some(Message::MoveSelection(-1)),
                Key::Named(Named::Enter) => Some(Message::ActivateSelection),
                Key::Named(Named::Escape) => Some(Message::EscapePressed),
                _ => None,
            },
            _ => None,
        })
    } else if state.picker_open {
        iced::event::listen_with(|event, _status, _window| match event {
            iced::Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            }) => Some(Message::EscapePressed),
            _ => None,
        })
    } else {
        Subscription::none()
    };
    let animation = if state.visibility_animation.is_animating(Instant::now())
        || !state.hover_animations.is_empty()
    {
        iced::time::every(Duration::from_millis(16)).map(Message::AnimationTick)
    } else {
        Subscription::none()
    };
    let launch_guard = if state.has_active_launch(Instant::now()) {
        iced::time::every(Duration::from_millis(250)).map(|_| Message::LaunchGuardTick)
    } else {
        Subscription::none()
    };
    Subscription::batch([
        key_events,
        pointer_events,
        animation,
        launch_guard,
        iced::window::close_events().map(Message::WindowClosed),
        Subscription::run(niri_updates),
        Subscription::run(command_updates),
        Subscription::run(config_updates),
        Subscription::run(application_catalog_updates),
    ])
}

fn application_catalog_updates() -> impl iced::futures::Stream<Item = Message> {
    iced::stream::channel(
        4,
        |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
            use iced::futures::{SinkExt, StreamExt, future};
            use notify::{EventKind, RecursiveMode, Watcher};
            use std::collections::HashSet;

            let directories = crate::desktop::application_directories();
            if directories.is_empty() {
                future::pending::<()>().await;
                return;
            }
            let (sender, mut receiver) = iced::futures::channel::mpsc::unbounded::<()>();
            let mut watcher =
                match notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                    let Ok(event) = event else {
                        return;
                    };
                    if matches!(
                        event.kind,
                        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                    ) {
                        let _ = sender.unbounded_send(());
                    }
                }) {
                    Ok(watcher) => watcher,
                    Err(_) => {
                        future::pending::<()>().await;
                        return;
                    }
                };
            let mut watched = HashSet::new();
            for directory in &directories {
                if directory.exists()
                    && watcher
                        .watch(directory, RecursiveMode::NonRecursive)
                        .is_ok()
                {
                    watched.insert(directory.clone());
                }
            }
            loop {
                let has_unwatched = directories
                    .iter()
                    .any(|directory| !watched.contains(directory));
                if has_unwatched {
                    match tokio::time::timeout(Duration::from_secs(2), receiver.next()).await {
                        Ok(Some(())) => {}
                        Ok(None) => break,
                        Err(_) => {
                            let mut added = false;
                            for directory in &directories {
                                if !watched.contains(directory)
                                    && directory.exists()
                                    && watcher
                                        .watch(directory, RecursiveMode::NonRecursive)
                                        .is_ok()
                                {
                                    watched.insert(directory.clone());
                                    added = true;
                                }
                            }
                            if !added {
                                continue;
                            }
                        }
                    }
                } else if receiver.next().await.is_none() {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
                while receiver.try_recv().is_ok() {}
                let applications = crate::desktop::discover_applications_async().await;
                if output
                    .send(Message::ApplicationsLoaded(applications))
                    .await
                    .is_err()
                {
                    break;
                }
            }
            drop(watcher);
        },
    )
}

fn command_updates() -> impl iced::futures::Stream<Item = Message> {
    iced::stream::channel(
        16,
        |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
            use iced::futures::{SinkExt, StreamExt, future};

            let Some(mut receiver) = crate::ipc::take_command_receiver() else {
                future::pending::<()>().await;
                return;
            };
            while let Some(command) = receiver.next().await {
                if output.send(Message::DockCommand(command)).await.is_err() {
                    break;
                }
            }
        },
    )
}

fn config_updates() -> impl iced::futures::Stream<Item = Message> {
    iced::stream::channel(
        4,
        |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
            use iced::futures::{SinkExt, StreamExt, future};
            use notify::{EventKind, RecursiveMode, Watcher};

            let Ok(path) = crate::config::config_path() else {
                future::pending::<()>().await;
                return;
            };
            let Some(parent) = path.parent().map(std::path::Path::to_path_buf) else {
                future::pending::<()>().await;
                return;
            };
            while !parent.exists() {
                tokio::time::sleep(Duration::from_millis(500)).await;
            }
            let (sender, mut receiver) = iced::futures::channel::mpsc::unbounded::<()>();
            let mut watcher =
                match notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                    let Ok(event) = event else {
                        return;
                    };
                    if matches!(
                        event.kind,
                        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
                    ) {
                        let _ = sender.unbounded_send(());
                    }
                }) {
                    Ok(watcher) => watcher,
                    Err(_) => {
                        future::pending::<()>().await;
                        return;
                    }
                };
            if watcher.watch(&parent, RecursiveMode::NonRecursive).is_err() {
                future::pending::<()>().await;
                return;
            }
            while receiver.next().await.is_some() {
                tokio::time::sleep(Duration::from_millis(150)).await;
                while receiver.try_recv().is_ok() {}
                let result = crate::config::load_user_config().map_err(|error| error.to_string());
                if output
                    .send(Message::ConfigFileChanged(result))
                    .await
                    .is_err()
                {
                    break;
                }
            }
            drop(watcher);
        },
    )
}

fn niri_updates() -> impl iced::futures::Stream<Item = Message> {
    iced::stream::channel(
        1,
        |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
            use iced::futures::{SinkExt, StreamExt};

            let latest = Arc::new(Mutex::new(None));
            let (wake_sender, mut wake_receiver) = iced::futures::channel::mpsc::channel(1);
            let callback_latest = Arc::clone(&latest);
            niri::IpcClient::from_environment().spawn(move |update| {
                if let Ok(mut latest) = callback_latest.lock() {
                    *latest = Some(update);
                }
                let mut wake_sender = wake_sender.clone();
                let _ = wake_sender.try_send(());
            });
            while wake_receiver.next().await.is_some() {
                let update = latest.lock().ok().and_then(|mut latest| latest.take());
                if let Some(update) = update
                    && output.send(Message::NiriUpdate(update)).await.is_err()
                {
                    break;
                }
            }
        },
    )
}
