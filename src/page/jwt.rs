mod create;
mod parse;

use crate::page::{PageMeta, PageMode};
use iced::widget::text::Wrapping;
use iced::widget::{button, column, row, text, text_editor};
use iced::{Element, Fill, Length, Task};

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Parse,
    Create,
}

impl PageMode for Mode {
    fn title(&self) -> &'static str {
        match self {
            Mode::Parse => "Parse",
            Mode::Create => "Create",
        }
    }
    fn keywords(&self) -> &'static [&'static str] {
        match self {
            Mode::Parse => &["parse", "decode", "inspect", "verify"],
            Mode::Create => &["create", "encode", "sign", "generate"],
        }
    }
}

pub fn meta() -> PageMeta<Mode> {
    PageMeta {
        title: "JWT",
        keywords: &["jwt", "json", "web", "token", "auth", "bearer"],
        modes: &[Mode::Parse, Mode::Create],
    }
}

/// Window width above which the input and output panes sit side by side.
const WIDE_LAYOUT_MIN_WIDTH: f32 = 600.0;

fn is_shared_secret(algorithm: &str) -> bool {
    matches!(algorithm, "HS256" | "HS384" | "HS512")
}

/// Applies an edit to a key editor. When `single_line` is set, edits that
/// would add a line break are dropped or flattened so the key stays on one line.
fn perform_key_action(
    key: &mut text_editor::Content,
    action: text_editor::Action,
    single_line: bool,
) {
    if !single_line {
        key.perform(action);
        return;
    }
    match action {
        text_editor::Action::Edit(
            text_editor::Edit::Enter | text_editor::Edit::Indent | text_editor::Edit::Unindent,
        ) => {}
        text_editor::Action::Edit(text_editor::Edit::Paste(text)) => {
            let flattened: String = text.chars().filter(|c| !matches!(c, '\r' | '\n')).collect();
            key.perform(text_editor::Action::Edit(text_editor::Edit::Paste(
                std::sync::Arc::new(flattened),
            )));
        }
        other => key.perform(other),
    }
}

/// A one-line editor (exactly one line tall) for shared secrets, or a taller
/// multi-line editor for PEM keys.
fn key_editor<'a, M: Clone + 'a>(
    content: &'a text_editor::Content,
    single_line: bool,
    placeholder: &'a str,
    on_action: impl Fn(text_editor::Action) -> M + 'a,
) -> Element<'a, M> {
    text_editor(content)
        .placeholder(placeholder)
        .on_action(on_action)
        .font(crate::theme::monospace())
        .wrapping(if single_line {
            Wrapping::None
        } else {
            Wrapping::Glyph
        })
        .height(if single_line {
            Length::Shrink
        } else {
            Length::Fixed(160.0)
        })
        .into()
}

enum PageState {
    Parse(parse::Parse),
    Create(create::Create),
}

pub struct Jwt {
    mode: Mode,
    state: PageState,
}

impl Jwt {
    pub fn new(mode: &Mode) -> Self {
        Self {
            mode: mode.clone(),
            state: match mode {
                Mode::Parse => PageState::Parse(parse::Parse::new()),
                Mode::Create => PageState::Create(create::Create::new()),
            },
        }
    }

    fn view_tabs(&self) -> Element<Message> {
        let tab = |mode: Mode| {
            let is_active = self.mode == mode;
            button(text(mode.title()))
                .on_press_maybe((!is_active).then(|| Message::SwitchMode(mode)))
                .style(move |theme, status| {
                    if is_active {
                        button::primary(theme, button::Status::Active)
                    } else {
                        button::secondary(theme, status)
                    }
                })
        };
        row![tab(Mode::Parse), tab(Mode::Create)].spacing(4).into()
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    SwitchMode(Mode),
    Parse(parse::Message),
    Create(create::Message),
}

impl Jwt {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match (message, &mut self.state) {
            (Message::Parse(message), PageState::Parse(parse)) => parse.update(message),
            (Message::Create(message), PageState::Create(create)) => {
                return create.update(message).map(Message::Create);
            }
            _ => {}
        }
        Task::none()
    }

    pub fn view(&self) -> Element<Message> {
        let tabs = self.view_tabs();
        let body: Element<Message> = match &self.state {
            PageState::Parse(parse) => parse.view().map(Message::Parse),
            PageState::Create(create) => create.view().map(Message::Create),
        };
        column![tabs, body]
            .spacing(12)
            .padding(12)
            .height(Fill)
            .into()
    }
}
