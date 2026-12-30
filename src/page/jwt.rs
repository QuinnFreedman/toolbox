use crate::page::{PageMeta, PageMode};
use base64::prelude::*;
use iced::widget::table;
use iced::widget::text::Wrapping;
use iced::widget::{Responsive, button, column, container, row, scrollable, text, text_editor};
use iced::{Element, Fill, Length, Theme, highlighter};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OutputView {
    Json,
    Table,
}

struct JwtParts {
    header_json: text_editor::Content,
    payload_json: text_editor::Content,
    header_entries: Vec<(String, String)>,
    payload_entries: Vec<(String, String)>,
    signature: String,
}

enum PageState {
    Parse {
        input: text_editor::Content,
        output_view: OutputView,
        parsed: Option<Result<JwtParts, String>>,
    },
    Create,
}

pub struct Jwt {
    mode: Mode,
    state: PageState,
}

fn json_value_to_display(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn entries_from_value(v: &serde_json::Value) -> Vec<(String, String)> {
    match v {
        serde_json::Value::Object(map) => map
            .iter()
            .map(|(k, v)| (k.clone(), json_value_to_display(v)))
            .collect(),
        _ => vec![],
    }
}

fn parse_jwt(token: &str) -> Result<JwtParts, String> {
    let parts: Vec<&str> = token.trim().split('.').collect();
    if parts.len() != 3 {
        return Err(format!("Expected 3 segments, found {}", parts.len()));
    }

    let header_bytes = BASE64_URL_SAFE_NO_PAD
        .decode(parts[0])
        .map_err(|e| format!("Header: invalid base64 ({e})"))?;
    let header_str =
        String::from_utf8(header_bytes).map_err(|_| "Header: invalid UTF-8".to_string())?;
    let header_value: serde_json::Value =
        serde_json::from_str(&header_str).map_err(|e| format!("Header: invalid JSON ({e})"))?;

    let payload_bytes = BASE64_URL_SAFE_NO_PAD
        .decode(parts[1])
        .map_err(|e| format!("Payload: invalid base64 ({e})"))?;
    let payload_str =
        String::from_utf8(payload_bytes).map_err(|_| "Payload: invalid UTF-8".to_string())?;
    let payload_value: serde_json::Value =
        serde_json::from_str(&payload_str).map_err(|e| format!("Payload: invalid JSON ({e})"))?;

    let sig_bytes = BASE64_URL_SAFE_NO_PAD
        .decode(parts[2])
        .map_err(|e| format!("Signature: invalid base64 ({e})"))?;
    let signature = sig_bytes
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();

    let header_pretty = serde_json::to_string_pretty(&header_value).unwrap();
    let payload_pretty = serde_json::to_string_pretty(&payload_value).unwrap();

    Ok(JwtParts {
        header_json: text_editor::Content::with_text(&header_pretty),
        payload_json: text_editor::Content::with_text(&payload_pretty),
        header_entries: entries_from_value(&header_value),
        payload_entries: entries_from_value(&payload_value),
        signature,
    })
}

impl Jwt {
    pub fn new(mode: &Mode) -> Self {
        Self {
            mode: mode.clone(),
            state: match mode {
                Mode::Parse => PageState::Parse {
                    input: text_editor::Content::new(),
                    output_view: OutputView::Json,
                    parsed: None,
                },
                Mode::Create => PageState::Create,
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
    ParseInputEdit(text_editor::Action),
    SetOutputView(OutputView),
    OutputEditorAction(text_editor::Action),
}

impl Jwt {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::SwitchMode(_) => {}
            Message::ParseInputEdit(action) => {
                if let PageState::Parse { input, parsed, .. } = &mut self.state {
                    input.perform(action);
                    let s = input.text();
                    *parsed = if s.trim().is_empty() {
                        None
                    } else {
                        Some(parse_jwt(&s))
                    };
                }
            }
            Message::SetOutputView(view) => {
                if let PageState::Parse { output_view, .. } = &mut self.state {
                    *output_view = view;
                }
            }
            Message::OutputEditorAction(action) => {
                if !action.is_edit() {
                    if let PageState::Parse {
                        parsed: Some(Ok(parts)),
                        ..
                    } = &mut self.state
                    {
                        parts.header_json.perform(action.clone());
                        parts.payload_json.perform(action);
                    }
                }
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let tabs = self.view_tabs();
        let body: Element<Message> = match &self.state {
            PageState::Parse {
                input,
                output_view,
                parsed,
            } => self.view_parse(input, *output_view, parsed),
            PageState::Create => text("TODO").into(),
        };
        column![tabs, body]
            .spacing(12)
            .padding(12)
            .height(Fill)
            .into()
    }

    fn view_parse<'a>(
        &'a self,
        input: &'a text_editor::Content,
        output_view: OutputView,
        parsed: &'a Option<Result<JwtParts, String>>,
    ) -> Element<'a, Message> {
        let breakpoint = 600.0;

        Responsive::new(move |size| {
            let status_label: Element<Message> = match parsed {
                None => text("").into(),
                Some(Ok(_)) => text("Valid JWT")
                    .style(|theme: &Theme| text::Style {
                        color: Some(theme.extended_palette().success.base.color),
                    })
                    .into(),
                Some(Err(e)) => text(e.as_str())
                    .style(|theme: &Theme| text::Style {
                        color: Some(theme.extended_palette().danger.base.color),
                    })
                    .into(),
            };

            let input_pane = column![
                status_label,
                text_editor(input)
                    .placeholder("Paste a JWT here...")
                    .on_action(Message::ParseInputEdit)
                    .font(crate::theme::monospace())
                    .wrapping(Wrapping::Glyph)
                    .height(Fill),
            ]
            .spacing(4);

            let output_pane: Element<Message> = match parsed {
                Some(Ok(parts)) => {
                    let view_toggle = view_output_toggle(output_view);

                    let content: Element<Message> = match output_view {
                        OutputView::Json => {
                            let header_section = column![
                                text("Header").size(14),
                                text_editor(&parts.header_json)
                                    .highlight("json", highlighter::Theme::Base16Mocha)
                                    .on_action(Message::OutputEditorAction)
                                    .font(crate::theme::monospace()),
                            ]
                            .spacing(4);

                            let payload_section = column![
                                text("Payload").size(14),
                                text_editor(&parts.payload_json)
                                    .highlight("json", highlighter::Theme::Base16Mocha)
                                    .on_action(Message::OutputEditorAction)
                                    .font(crate::theme::monospace()),
                            ]
                            .spacing(4);

                            column![header_section, payload_section].spacing(12).into()
                        }
                        OutputView::Table => {
                            let header_section = column![
                                text("Header").size(14),
                                view_kv_table(&parts.header_entries),
                            ]
                            .spacing(4);

                            let payload_section = column![
                                text("Payload").size(14),
                                view_kv_table(&parts.payload_entries),
                            ]
                            .spacing(4);

                            column![header_section, payload_section].spacing(12).into()
                        }
                    };

                    let sig_section = column![
                        text("Signature").size(14),
                        container(
                            text(parts.signature.as_str())
                                .font(crate::theme::monospace())
                                .size(12),
                        )
                        .padding(8),
                    ]
                    .spacing(4);

                    scrollable(
                        column![view_toggle, content, sig_section]
                            .spacing(12)
                            .padding(4),
                    )
                    .height(Fill)
                    .into()
                }
                _ => column![].into(),
            };

            if size.width > breakpoint {
                row![
                    container(input_pane)
                        .width(Length::FillPortion(1))
                        .height(Fill),
                    container(output_pane)
                        .width(Length::FillPortion(1))
                        .height(Fill),
                ]
                .spacing(8)
                .height(Fill)
                .into()
            } else {
                column![
                    container(input_pane).width(Fill),
                    container(output_pane).width(Fill).height(Fill),
                ]
                .spacing(8)
                .height(Fill)
                .into()
            }
        })
        .into()
    }
}

fn view_output_toggle(active: OutputView) -> Element<'static, Message> {
    let toggle_btn = |label: &'static str, view: OutputView| {
        let is_active = active == view;
        button(text(label))
            .on_press_maybe((!is_active).then(|| Message::SetOutputView(view)))
            .style(move |theme, status| {
                if is_active {
                    button::primary(theme, button::Status::Active)
                } else {
                    button::secondary(theme, status)
                }
            })
    };
    row![
        toggle_btn("JSON", OutputView::Json),
        toggle_btn("Table", OutputView::Table),
    ]
    .spacing(4)
    .into()
}

fn view_kv_table<'a>(entries: &'a [(String, String)]) -> Element<'a, Message> {
    let rows: Vec<(String, String)> = entries.to_vec();
    table::table(
        [
            table::column(text("Key").font(crate::theme::monospace()).size(13), {
                |(k, _): (String, String)| -> Element<'a, Message> {
                    text(k).font(crate::theme::monospace()).size(13).into()
                }
            })
            .width(Length::FillPortion(1)),
            table::column(text("Value").font(crate::theme::monospace()).size(13), {
                |(_, v): (String, String)| -> Element<'a, Message> {
                    text(v).font(crate::theme::monospace()).size(13).into()
                }
            })
            .width(Length::FillPortion(2)),
        ],
        rows,
    )
    .into()
}
