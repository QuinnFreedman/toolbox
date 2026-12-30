use crate::page::{PageMeta, PageMode};
use iced::widget::text_editor;
use iced::{Element, Fill, highlighter};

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
        title: "JSON",
        keywords: &["json", "format", "parse", "validate"],
        modes: &[],
    }
}

pub struct Json {
    content: text_editor::Content,
}

impl Default for Json {
    fn default() -> Self {
        Self {
            content: text_editor::Content::with_text("{\n  \n}\n"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Edit(text_editor::Action),
}

impl Json {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Edit(action) => {
                self.content.perform(action);
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        text_editor(&self.content)
            .placeholder("Paste or type JSON here...")
            .font(crate::theme::monospace())
            .highlight("json", highlighter::Theme::Base16Mocha)
            .on_action(Message::Edit)
            .height(Fill)
            .into()
    }
}
