use crate::page::{PageMeta, PageMode};
use iced::widget::{column, pick_list, text_editor, text_input};
use iced::{Element, Fill};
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
        title: "Lorem Ipsum",
        keywords: &["lorem", "ipsum", "placeholder", "text", "dummy"],
        modes: &[],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    Paragraphs,
    Sentences,
    Words,
}

impl Unit {
    const ALL: &[Unit] = &[Unit::Paragraphs, Unit::Sentences, Unit::Words];
}

impl std::fmt::Display for Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unit::Paragraphs => write!(f, "Paragraphs"),
            Unit::Sentences => write!(f, "Sentences"),
            Unit::Words => write!(f, "Words"),
        }
    }
}

pub struct LoremIpsum {
    count_input: String,
    count: usize,
    unit: Unit,
    output: text_editor::Content,
}

impl Default for LoremIpsum {
    fn default() -> Self {
        let count = 3;
        let unit = Unit::Paragraphs;
        let text = generate(count, unit);
        Self {
            count_input: count.to_string(),
            count,
            unit,
            output: text_editor::Content::with_text(&text),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    CountChanged(String),
    UnitChanged(Unit),
    OutputAction(text_editor::Action),
}

impl LoremIpsum {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::CountChanged(s) => {
                self.count_input = s;
                if let Ok(n) = self.count_input.parse::<usize>() {
                    if n > 0 {
                        self.count = n;
                        self.regenerate();
                    }
                }
            }
            Message::UnitChanged(unit) => {
                self.unit = unit;
                self.regenerate();
            }
            Message::OutputAction(action) => {
                if !action.is_edit() {
                    self.output.perform(action);
                }
            }
        }
    }

    fn regenerate(&mut self) {
        let text = generate(self.count, self.unit);
        self.output = text_editor::Content::with_text(&text);
    }

    pub fn view(&self) -> Element<Message> {
        let count_input = text_input("Count", &self.count_input)
            .on_input(Message::CountChanged)
            .width(120);

        let unit_picker = pick_list(Unit::ALL, Some(self.unit), Message::UnitChanged);

        let controls = Wrap::new()
            .spacing(8.0)
            .line_spacing(8.0)
            .push(count_input)
            .push(unit_picker);

        let output = text_editor(&self.output)
            .font(crate::theme::monospace())
            .on_action(Message::OutputAction)
            .height(Fill);

        column![controls, output]
            .spacing(12)
            .padding(12)
            .height(Fill)
            .into()
    }
}

fn generate(count: usize, unit: Unit) -> String {
    match unit {
        Unit::Paragraphs => (0..count)
            .map(|i| {
                // Deterministic pseudo-random length between 40 and 70
                let words_per = 40 + ((i * 37 + 13) % 31);
                lipsum::lipsum(words_per)
            })
            .collect::<Vec<_>>()
            .join("\n\n"),
        Unit::Sentences => {
            // Generate plenty of text and extract naturally formed sentences
            let text = lipsum::lipsum(count * 15);
            let sentences: Vec<&str> = text
                .split_inclusive(|c| c == '.' || c == '?' || c == '!')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .take(count)
                .collect();
            sentences.join(" ")
        }
        Unit::Words => lipsum::lipsum(count),
    }
}
