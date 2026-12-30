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
    Subscription::batch([
        key_events,
        pointer_events,
        animation,
        iced::window::close_events().map(Message::WindowClosed),
        Subscription::run(niri_updates),
    ])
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
