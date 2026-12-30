use super::{WIDE_LAYOUT_MIN_WIDTH, is_shared_secret, key_editor, perform_key_action};
use base64::prelude::*;
use iced::widget::table;
use iced::widget::text::Wrapping;
use iced::widget::{
    Responsive, button, checkbox, column, container, row, scrollable, text, text_editor, text_input,
};
use iced::{Element, Fill, Length, Theme, highlighter};
use jsonwebtoken::{Algorithm, DecodingKey};
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputView {
    Json,
    Table,
}

struct JwtParts {
    header_json: text_editor::Content,
    payload_json: text_editor::Content,
    header_entries: Vec<(String, String)>,
    payload_entries: Vec<(String, String)>,
    signature: String,
    signing_input: String,
    signature_b64: String,
    algorithm: String,
}

enum Verification {
    Valid,
    Invalid,
    Error(String),
}

fn is_unsigned(algorithm: &str) -> bool {
    algorithm.eq_ignore_ascii_case("none")
}

fn verify_signature(parts: &JwtParts, key_text: &str) -> Verification {
    let algorithm = match Algorithm::from_str(&parts.algorithm) {
        Ok(algorithm) => algorithm,
        Err(_) => {
            return Verification::Error(format!("Unsupported algorithm: {:?}", parts.algorithm));
        }
    };
    let key = match algorithm {
        Algorithm::HS256 | Algorithm::HS384 | Algorithm::HS512 => {
            DecodingKey::from_secret(key_text.as_bytes())
        }
        Algorithm::RS256
        | Algorithm::RS384
        | Algorithm::RS512
        | Algorithm::PS256
        | Algorithm::PS384
        | Algorithm::PS512 => DecodingKey::from_rsa_pem(key_text.as_bytes()),
        Algorithm::ES256 | Algorithm::ES384 => DecodingKey::from_ec_pem(key_text.as_bytes()),
        Algorithm::EdDSA => DecodingKey::from_ed_pem(key_text.as_bytes()),
        other => return Verification::Error(format!("Unsupported algorithm: {other:?}")),
    };
    let key = match key {
        Ok(key) => key,
        Err(e) => return Verification::Error(format!("Invalid key: {e}")),
    };
    match jsonwebtoken::crypto::verify(
        &parts.signature_b64,
        parts.signing_input.as_bytes(),
        &key,
        algorithm,
    ) {
        Ok(true) => Verification::Valid,
        Ok(false) => Verification::Invalid,
        Err(e) => Verification::Error(format!("Verification failed: {e}")),
    }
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
        signing_input: format!("{}.{}", parts[0], parts[1]),
        signature_b64: parts[2].to_string(),
        algorithm: header_value
            .get("alg")
            .and_then(|a| a.as_str())
            .unwrap_or("")
            .to_string(),
    })
}

pub struct Parse {
    input: text_editor::Content,
    output_view: OutputView,
    parsed: Option<Result<JwtParts, String>>,
    verify: bool,
    key: text_editor::Content,
}

#[derive(Debug, Clone)]
pub enum Message {
    InputEdit(text_editor::Action),
    SetOutputView(OutputView),
    OutputEditorAction(text_editor::Action),
    SetVerify(bool),
    KeyEdit(text_editor::Action),
}

impl Parse {
    pub fn new() -> Self {
        Self {
            input: text_editor::Content::new(),
            output_view: OutputView::Json,
            parsed: None,
            verify: false,
            key: text_editor::Content::new(),
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::InputEdit(action) => {
                self.input.perform(action);
                let s = self.input.text();
                self.parsed = if s.trim().is_empty() {
                    None
                } else {
                    Some(parse_jwt(&s))
                };
            }
            Message::SetOutputView(view) => self.output_view = view,
            Message::SetVerify(enabled) => self.verify = enabled,
            Message::KeyEdit(action) => {
                let single_line =
                    matches!(&self.parsed, Some(Ok(parts)) if is_shared_secret(&parts.algorithm));
                perform_key_action(&mut self.key, action, single_line);
            }
            Message::OutputEditorAction(action) => {
                if !action.is_edit() {
                    if let Some(Ok(parts)) = &mut self.parsed {
                        parts.header_json.perform(action.clone());
                        parts.payload_json.perform(action);
                    }
                }
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        Responsive::new(move |size| {
            let status_label: Element<Message> = match &self.parsed {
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
                text_editor(&self.input)
                    .placeholder("Paste a JWT here...")
                    .on_action(Message::InputEdit)
                    .font(crate::theme::monospace())
                    .wrapping(Wrapping::Glyph)
                    .height(Fill),
                status_label,
            ]
            .spacing(4);

            let output_pane: Element<Message> = match &self.parsed {
                Some(Ok(parts)) => self.view_output(parts),
                _ => column![].into(),
            };

            if size.width > WIDE_LAYOUT_MIN_WIDTH {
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

    fn view_output<'a>(&'a self, parts: &'a JwtParts) -> Element<'a, Message> {
        let view_toggle = view_output_toggle(self.output_view);

        let content: Element<Message> = match self.output_view {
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

        scrollable(
            column![view_toggle, content, self.view_signature(parts)]
                .spacing(12)
                .padding(4),
        )
        .height(Fill)
        .into()
    }

    fn view_signature<'a>(&'a self, parts: &'a JwtParts) -> Element<'a, Message> {
        if is_unsigned(&parts.algorithm) {
            return text("No signature").size(14).into();
        }

        let verify_control: Element<Message> = if self.verify {
            checkbox(self.verify)
                .label("Verify signature")
                .on_toggle(Message::SetVerify)
                .into()
        } else {
            button(text("Verify signature"))
                .on_press(Message::SetVerify(true))
                .into()
        };

        if !self.verify {
            return column![
                text("Signature").size(14),
                // Without on_input iced ignores all typing but still allows selecting and
                // copying. It also draws the input as disabled, which the style undoes.
                text_input("", &parts.signature)
                    .font(crate::theme::monospace())
                    .style(|theme: &Theme, status| {
                        let status = match status {
                            text_input::Status::Disabled => text_input::Status::Active,
                            other => other,
                        };
                        text_input::default(theme, status)
                    }),
                verify_control,
            ]
            .spacing(4)
            .into();
        }

        let shared = is_shared_secret(&parts.algorithm);
        let key_text = self.key.text();
        let key_text = key_text.trim_end_matches(['\r', '\n']);
        let result: Element<Message> = if key_text.is_empty() {
            text("").into()
        } else {
            match verify_signature(parts, key_text) {
                Verification::Valid => text("Signature valid")
                    .style(|theme: &Theme| text::Style {
                        color: Some(theme.extended_palette().success.base.color),
                    })
                    .into(),
                Verification::Invalid => text("Signature invalid")
                    .style(|theme: &Theme| text::Style {
                        color: Some(theme.extended_palette().danger.base.color),
                    })
                    .into(),
                Verification::Error(message) => text(message)
                    .style(|theme: &Theme| text::Style {
                        color: Some(theme.extended_palette().danger.base.color),
                    })
                    .into(),
            }
        };
        let key_input = key_editor(
            &self.key,
            shared,
            if shared {
                "Enter secret key..."
            } else {
                "Paste PEM public key or certificate..."
            },
            Message::KeyEdit,
        );
        column![
            verify_control,
            text(format!(
                "{} ({})",
                if shared { "Secret key" } else { "Public key" },
                parts.algorithm
            ))
            .size(14),
            key_input,
            result,
        ]
        .spacing(4)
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
