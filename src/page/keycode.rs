use crate::page::{PageMeta, PageMode};
use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{self, Key, Location, Modifiers};
use iced::widget::{button, checkbox, column, container, responsive, scrollable, text};
use iced::{Center, Element, Fill, Left, Task};
use iced_aw::Wrap;

pub enum Mode {}

impl PageMode for Mode {
    fn title(&self) -> &'static str {
        match *self {}
    }
    fn keywords(&self) -> &'static [&'static str] {
        match *self {}
    }
}

pub fn meta() -> PageMeta<Mode> {
    PageMeta {
        title: "Keycode Viewer",
        keywords: &["key", "keyboard", "event", "code", "keycode", "javascript"],
        modes: &[],
    }
}

#[derive(Debug, Clone)]
struct KeyInfo {
    code: String,
    key: String,
    key_code: String,
    location: String,
    shift: bool,
    ctrl: bool,
    alt: bool,
    meta: bool,
}

#[derive(Default)]
pub struct Keycode {
    last: Option<KeyInfo>,
}

#[derive(Debug, Clone)]
pub enum Message {
    KeyPressed {
        key: Key,
        modified_key: Key,
        physical_key: Physical,
        location: Location,
        modifiers: Modifiers,
    },
    Copy(String),
}

impl Keycode {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::KeyPressed {
                key,
                modified_key,
                physical_key,
                location,
                modifiers,
            } => {
                self.last = Some(KeyInfo {
                    code: js_code(&physical_key),
                    key: js_key(&modified_key),
                    key_code: js_key_code(&key, &physical_key).to_string(),
                    location: js_location(location),
                    shift: modifiers.shift(),
                    ctrl: modifiers.control(),
                    alt: modifiers.alt(),
                    meta: modifiers.logo(),
                });
                Task::none()
            }
            Message::Copy(value) => iced::clipboard::write(value),
        }
    }

    pub fn view(&self) -> Element<Message> {
        let Some(info) = &self.last else {
            return container(text("Press any key").size(24))
                .center(Fill)
                .padding(12)
                .into();
        };

        responsive(move |size| {
            let key_chars = info.key.chars().count() as f32;
            let min_width = (key_chars * KEY_CHAR_WIDTH + 2.0 * PADDING).max(MIN_CENTERED_WIDTH);
            if size.width < min_width || size.height < MIN_CENTERED_HEIGHT {
                compact_view(info)
            } else {
                centered_view(info)
            }
        })
        .into()
    }
}

const PADDING: f32 = 24.0;
const KEY_SIZE: u32 = 96;
const MIN_CENTERED_WIDTH: f32 = 600.0;
const MIN_CENTERED_HEIGHT: f32 = 360.0;
/// Rough width of one monospace character at `KEY_SIZE`, used to keep long key names from overflowing.
const KEY_CHAR_WIDTH: f32 = KEY_SIZE as f32 * 0.6;

fn copiable<'a>(value: &'a str, copied: &str, size: u32) -> Element<'a, Message> {
    button(
        text(value)
            .size(size)
            .font(crate::theme::monospace()),
    )
    .on_press(Message::Copy(copied.to_string()))
    .padding([2, 8])
    .style(button::text)
    .into()
}

fn detail<'a>(label: &'static str, value: &'a str) -> Element<'a, Message> {
    detail_copying(label, value, value)
}

fn detail_copying<'a>(label: &'static str, value: &'a str, copied: &str) -> Element<'a, Message> {
    column![
        container(text(label).size(12)).padding([0, 8]),
        copiable(value, copied, 16)
    ]
    .align_x(Left)
    .spacing(2)
    .into()
}

/// Extracts `DOM_KEY_LOCATION_*` from a string like `1 (DOM_KEY_LOCATION_LEFT)`.
fn location_name(location: &str) -> &str {
    location
        .split_once('(')
        .and_then(|(_, rest)| rest.strip_suffix(')'))
        .unwrap_or(location)
}

fn modifier(label: &'static str, value: bool) -> Element<'static, Message> {
    checkbox(value).label(label).size(16).text_size(14).into()
}

fn centered_view(info: &KeyInfo) -> Element<'_, Message> {
    let details = Wrap::new()
        .spacing(32.0)
        .line_spacing(12.0)
        .push(detail("code", &info.code))
        .push(detail("keyCode", &info.key_code))
        .push(detail_copying(
            "location",
            &info.location,
            location_name(&info.location),
        ));

    let modifiers = Wrap::new()
        .spacing(24.0)
        .line_spacing(8.0)
        .push(modifier("shiftKey", info.shift))
        .push(modifier("ctrlKey", info.ctrl))
        .push(modifier("altKey", info.alt))
        .push(modifier("metaKey", info.meta));

    let content = column![
        column![text("key").size(14), copiable(&info.key, &info.key, KEY_SIZE)]
            .align_x(Center)
            .spacing(4),
        container(details).center_x(Fill),
        container(modifiers).center_x(Fill),
    ]
    .align_x(Center)
    .spacing(32);

    container(content).center(Fill).padding(PADDING).into()
}

fn compact_view(info: &KeyInfo) -> Element<'_, Message> {
    let content = column![
        detail("key", &info.key),
        detail("code", &info.code),
        detail("keyCode", &info.key_code),
        detail_copying("location", &info.location, location_name(&info.location)),
        column![
            modifier("shiftKey", info.shift),
            modifier("ctrlKey", info.ctrl),
            modifier("altKey", info.alt),
            modifier("metaKey", info.meta),
        ]
        .spacing(6)
        .padding([0, 8]),
    ]
    .spacing(12)
    .padding(12);

    scrollable(content)
        .direction(scrollable::Direction::Both {
            vertical: scrollable::Scrollbar::default(),
            horizontal: scrollable::Scrollbar::default(),
        })
        .width(Fill)
        .height(Fill)
        .into()
}

pub fn message_from_event(event: &keyboard::Event) -> Option<Message> {
    match event {
        keyboard::Event::KeyPressed {
            key,
            modified_key,
            physical_key,
            location,
            modifiers,
            ..
        } => Some(Message::KeyPressed {
            key: key.clone(),
            modified_key: modified_key.clone(),
            physical_key: *physical_key,
            location: *location,
            modifiers: *modifiers,
        }),
        _ => None,
    }
}

fn js_location(location: Location) -> String {
    match location {
        Location::Standard => "0 (DOM_KEY_LOCATION_STANDARD)",
        Location::Left => "1 (DOM_KEY_LOCATION_LEFT)",
        Location::Right => "2 (DOM_KEY_LOCATION_RIGHT)",
        Location::Numpad => "3 (DOM_KEY_LOCATION_NUMPAD)",
    }
    .to_string()
}

fn js_code(physical: &Physical) -> String {
    match physical {
        Physical::Code(Code::SuperLeft) => "MetaLeft".to_string(),
        Physical::Code(Code::SuperRight) => "MetaRight".to_string(),
        // iced's Code variant names follow the W3C UI Events code values
        Physical::Code(code) => format!("{code:?}"),
        Physical::Unidentified(_) => "Unidentified".to_string(),
    }
}

fn js_key(key: &Key) -> String {
    match key {
        Key::Character(c) => c.to_string(),
        Key::Named(Named::Space) => " ".to_string(),
        Key::Named(Named::Super) => "Meta".to_string(),
        // iced's Named variant names follow the W3C UI Events key values
        Key::Named(named) => format!("{named:?}"),
        Key::Unidentified => "Unidentified".to_string(),
    }
}

/// The legacy `keyCode` is layout dependent for letters and digits in browsers, so the
/// unmodified logical key is preferred and the physical key is only a fallback.
fn js_key_code(key: &Key, physical: &Physical) -> u32 {
    if let Key::Character(c) = key {
        let mut chars = c.chars();
        if let (Some(ch), None) = (chars.next(), chars.next()) {
            if ch.is_ascii_alphanumeric() {
                return ch.to_ascii_uppercase() as u32;
            }
        }
    }

    if let Key::Named(named) = key {
        if let Some(n) = named_key_code(*named) {
            return n;
        }
    }

    match physical {
        Physical::Code(code) => physical_key_code(*code),
        Physical::Unidentified(_) => 0,
    }
}

fn named_key_code(named: Named) -> Option<u32> {
    Some(match named {
        Named::Backspace => 8,
        Named::Tab => 9,
        Named::Enter => 13,
        Named::Shift => 16,
        Named::Control => 17,
        Named::Alt => 18,
        Named::Pause => 19,
        Named::CapsLock => 20,
        Named::Escape => 27,
        Named::Space => 32,
        Named::PageUp => 33,
        Named::PageDown => 34,
        Named::End => 35,
        Named::Home => 36,
        Named::ArrowLeft => 37,
        Named::ArrowUp => 38,
        Named::ArrowRight => 39,
        Named::ArrowDown => 40,
        Named::PrintScreen => 44,
        Named::Insert => 45,
        Named::Delete => 46,
        Named::Meta | Named::Super => 91,
        Named::ContextMenu => 93,
        Named::NumLock => 144,
        Named::ScrollLock => 145,
        Named::F1 => 112,
        Named::F2 => 113,
        Named::F3 => 114,
        Named::F4 => 115,
        Named::F5 => 116,
        Named::F6 => 117,
        Named::F7 => 118,
        Named::F8 => 119,
        Named::F9 => 120,
        Named::F10 => 121,
        Named::F11 => 122,
        Named::F12 => 123,
        _ => return None,
    })
}

fn physical_key_code(code: Code) -> u32 {
    match code {
        Code::Numpad0 => 96,
        Code::Numpad1 => 97,
        Code::Numpad2 => 98,
        Code::Numpad3 => 99,
        Code::Numpad4 => 100,
        Code::Numpad5 => 101,
        Code::Numpad6 => 102,
        Code::Numpad7 => 103,
        Code::Numpad8 => 104,
        Code::Numpad9 => 105,
        Code::NumpadMultiply => 106,
        Code::NumpadAdd => 107,
        Code::NumpadSubtract => 109,
        Code::NumpadDecimal => 110,
        Code::NumpadDivide => 111,
        Code::NumpadEnter => 13,
        Code::Semicolon => 186,
        Code::Equal => 187,
        Code::Comma => 188,
        Code::Minus => 189,
        Code::Period => 190,
        Code::Slash => 191,
        Code::Backquote => 192,
        Code::BracketLeft => 219,
        Code::Backslash => 220,
        Code::BracketRight => 221,
        Code::Quote => 222,
        Code::AltLeft | Code::AltRight => 18,
        Code::ControlLeft | Code::ControlRight => 17,
        Code::ShiftLeft | Code::ShiftRight => 16,
        Code::SuperLeft => 91,
        Code::SuperRight => 92,
        Code::Digit0 => 48,
        Code::Digit1 => 49,
        Code::Digit2 => 50,
        Code::Digit3 => 51,
        Code::Digit4 => 52,
        Code::Digit5 => 53,
        Code::Digit6 => 54,
        Code::Digit7 => 55,
        Code::Digit8 => 56,
        Code::Digit9 => 57,
        Code::KeyA => 65,
        Code::KeyB => 66,
        Code::KeyC => 67,
        Code::KeyD => 68,
        Code::KeyE => 69,
        Code::KeyF => 70,
        Code::KeyG => 71,
        Code::KeyH => 72,
        Code::KeyI => 73,
        Code::KeyJ => 74,
        Code::KeyK => 75,
        Code::KeyL => 76,
        Code::KeyM => 77,
        Code::KeyN => 78,
        Code::KeyO => 79,
        Code::KeyP => 80,
        Code::KeyQ => 81,
        Code::KeyR => 82,
        Code::KeyS => 83,
        Code::KeyT => 84,
        Code::KeyU => 85,
        Code::KeyV => 86,
        Code::KeyW => 87,
        Code::KeyX => 88,
        Code::KeyY => 89,
        Code::KeyZ => 90,
        Code::Backspace => 8,
        Code::Tab => 9,
        Code::Enter => 13,
        Code::Pause => 19,
        Code::CapsLock => 20,
        Code::Escape => 27,
        Code::Space => 32,
        Code::PageUp => 33,
        Code::PageDown => 34,
        Code::End => 35,
        Code::Home => 36,
        Code::ArrowLeft => 37,
        Code::ArrowUp => 38,
        Code::ArrowRight => 39,
        Code::ArrowDown => 40,
        Code::PrintScreen => 44,
        Code::Insert => 45,
        Code::Delete => 46,
        Code::ContextMenu => 93,
        Code::NumLock => 144,
        Code::ScrollLock => 145,
        Code::F1 => 112,
        Code::F2 => 113,
        Code::F3 => 114,
        Code::F4 => 115,
        Code::F5 => 116,
        Code::F6 => 117,
        Code::F7 => 118,
        Code::F8 => 119,
        Code::F9 => 120,
        Code::F10 => 121,
        Code::F11 => 122,
        Code::F12 => 123,
        _ => 0,
    }
}
