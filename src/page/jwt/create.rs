use super::{WIDE_LAYOUT_MIN_WIDTH, is_shared_secret, key_editor, perform_key_action};
use base64::prelude::*;
use chrono::{DateTime, Datelike, Local, NaiveDateTime, NaiveTime, TimeZone};
use iced::widget::text::{LineHeight, Wrapping};
use iced::widget::{
    Responsive, button, checkbox, column, container, pick_list, row, scrollable, svg, text,
    text_editor, text_input,
};
use iced::{Center, Element, Fill, Length, Pixels, Task, Theme};
use iced_aw::date_picker::Date as PickerDate;
use iced_aw::time_picker::Time as PickerTime;
use iced_aw::{DatePicker, TimePicker};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use std::fmt;
use uuid::Uuid;

// The theme has no font size setting yet. If one is added, TEXT_SIZE should
// come from it. MONOSPACE_ADVANCE assumes glyphs are 0.6em wide, which is typical
// for monospace fonts but not guaranteed.
const TEXT_SIZE: f32 = 16.0;
const INPUT_PADDING: f32 = 5.0;
const MONOSPACE_ADVANCE: f32 = 0.6;
const TIMESTAMP_CHARS: f32 = 10.0;
const UUID_CHARS: f32 = 36.0;

/// Height of a one-line control (text input, button) so that rows containing
/// them keep the same height whether or not those controls are shown.
fn control_height() -> f32 {
    LineHeight::default().to_absolute(Pixels(TEXT_SIZE)).0 + 2.0 * INPUT_PADDING
}

fn monospace_input_width(chars: f32) -> f32 {
    chars * TEXT_SIZE * MONOSPACE_ADVANCE + 2.0 * INPUT_PADDING
}
const ONE_HOUR: i64 = 3600;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeClaim {
    Iat,
    Exp,
    Nbf,
}

impl TimeClaim {
    const ALL: [Self; 3] = [Self::Iat, Self::Exp, Self::Nbf];

    fn name(self) -> &'static str {
        match self {
            Self::Iat => "iat",
            Self::Exp => "exp",
            Self::Nbf => "nbf",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigningAlgorithm {
    None,
    Hs256,
    Hs384,
    Hs512,
    Rs256,
    Rs384,
    Rs512,
    Ps256,
    Ps384,
    Ps512,
    Es256,
    Es384,
    EdDsa,
}

impl SigningAlgorithm {
    const ALL: &[Self] = &[
        Self::None,
        Self::Hs256,
        Self::Hs384,
        Self::Hs512,
        Self::Rs256,
        Self::Rs384,
        Self::Rs512,
        Self::Ps256,
        Self::Ps384,
        Self::Ps512,
        Self::Es256,
        Self::Es384,
        Self::EdDsa,
    ];

    fn algorithm(self) -> Option<Algorithm> {
        match self {
            Self::None => None,
            Self::Hs256 => Some(Algorithm::HS256),
            Self::Hs384 => Some(Algorithm::HS384),
            Self::Hs512 => Some(Algorithm::HS512),
            Self::Rs256 => Some(Algorithm::RS256),
            Self::Rs384 => Some(Algorithm::RS384),
            Self::Rs512 => Some(Algorithm::RS512),
            Self::Ps256 => Some(Algorithm::PS256),
            Self::Ps384 => Some(Algorithm::PS384),
            Self::Ps512 => Some(Algorithm::PS512),
            Self::Es256 => Some(Algorithm::ES256),
            Self::Es384 => Some(Algorithm::ES384),
            Self::EdDsa => Some(Algorithm::EdDSA),
        }
    }

    fn is_shared_secret(self) -> bool {
        self.algorithm()
            .is_some_and(|algorithm| is_shared_secret(&format!("{algorithm:?}")))
    }
}

impl fmt::Display for SigningAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.algorithm() {
            None => write!(f, "None"),
            Some(algorithm) => write!(f, "{algorithm:?}"),
        }
    }
}

struct TimeField {
    enabled: bool,
    input: String,
    show_date_picker: bool,
    show_time_picker: bool,
    picked_date: PickerDate,
}

impl TimeField {
    fn new(enabled: bool, timestamp: i64) -> Self {
        Self {
            enabled,
            input: timestamp.to_string(),
            show_date_picker: false,
            show_time_picker: false,
            picked_date: PickerDate::today(),
        }
    }

    fn timestamp(&self) -> Option<i64> {
        self.input.trim().parse().ok()
    }

    fn open_date_picker(&mut self) {
        self.picked_date = self
            .timestamp()
            .and_then(|ts| DateTime::from_timestamp(ts, 0))
            .map(|dt| {
                let local = dt.with_timezone(&Local);
                PickerDate::from_ymd(local.year(), local.month(), local.day())
            })
            .unwrap_or_else(PickerDate::today);
        self.show_date_picker = true;
    }

    fn submit_time(&mut self, time: PickerTime) {
        self.show_time_picker = false;
        let date: chrono::NaiveDate = self.picked_date.into();
        let time: NaiveTime = time.into();
        if let Some(dt) = Local
            .from_local_datetime(&NaiveDateTime::new(date, time))
            .single()
        {
            self.input = dt.timestamp().to_string();
        }
    }
}

enum Output {
    Token(String),
    NeedsKey,
    Error(String),
}

pub struct Create {
    iat: TimeField,
    exp: TimeField,
    nbf: TimeField,
    include_id: bool,
    jti: String,
    claims: Vec<(String, String)>,
    algorithm: SigningAlgorithm,
    key: text_editor::Content,
    output: Output,
    token: text_editor::Content,
}

#[derive(Debug, Clone)]
pub enum Message {
    ToggleTime(TimeClaim, bool),
    TimeInput(TimeClaim, String),
    OpenDatePicker(TimeClaim),
    CancelDate(TimeClaim),
    SubmitDate(TimeClaim, PickerDate),
    CancelTime(TimeClaim),
    SubmitTime(TimeClaim, PickerTime),
    ToggleId(bool),
    AddClaim,
    RemoveClaim(usize),
    ClaimKeyChanged(usize, String),
    ClaimValueChanged(usize, String),
    AlgorithmChanged(SigningAlgorithm),
    KeyEdit(text_editor::Action),
    TokenAction(text_editor::Action),
}

impl Create {
    pub fn new() -> Self {
        let now = Local::now().timestamp();
        let mut create = Self {
            iat: TimeField::new(false, now),
            exp: TimeField::new(false, now + ONE_HOUR),
            nbf: TimeField::new(false, now),
            include_id: false,
            jti: Uuid::new_v4().to_string(),
            claims: vec![(String::new(), String::new())],
            algorithm: SigningAlgorithm::None,
            key: text_editor::Content::new(),
            output: Output::NeedsKey,
            token: text_editor::Content::new(),
        };
        create.refresh_output();
        create
    }

    fn refresh_output(&mut self) {
        self.output = self.build_output();
        self.token = match &self.output {
            Output::Token(token) => text_editor::Content::with_text(token),
            _ => text_editor::Content::new(),
        };
    }

    fn field(&self, claim: TimeClaim) -> &TimeField {
        match claim {
            TimeClaim::Iat => &self.iat,
            TimeClaim::Exp => &self.exp,
            TimeClaim::Nbf => &self.nbf,
        }
    }

    fn field_mut(&mut self, claim: TimeClaim) -> &mut TimeField {
        match claim {
            TimeClaim::Iat => &mut self.iat,
            TimeClaim::Exp => &mut self.exp,
            TimeClaim::Nbf => &mut self.nbf,
        }
    }

    fn key_text(&self) -> String {
        self.key.text().trim_end_matches(['\r', '\n']).to_string()
    }

    fn payload(&self) -> Result<serde_json::Value, String> {
        let mut claims = serde_json::Map::new();
        for claim in TimeClaim::ALL {
            let field = self.field(claim);
            if field.enabled {
                let timestamp = field
                    .timestamp()
                    .ok_or_else(|| format!("Invalid {} timestamp", claim.name()))?;
                claims.insert(claim.name().to_string(), timestamp.into());
            }
        }
        if self.include_id {
            claims.insert("jti".to_string(), self.jti.clone().into());
        }
        for (key, value) in &self.claims {
            let key = key.trim();
            if key.is_empty() {
                continue;
            }
            let value = serde_json::from_str(value.trim())
                .unwrap_or_else(|_| serde_json::Value::String(value.clone()));
            claims.insert(key.to_string(), value);
        }
        Ok(serde_json::Value::Object(claims))
    }

    fn build_output(&self) -> Output {
        let payload = match self.payload() {
            Ok(payload) => payload,
            Err(e) => return Output::Error(e),
        };

        let Some(algorithm) = self.algorithm.algorithm() else {
            let header = serde_json::json!({ "alg": "none", "typ": "JWT" });
            return Output::Token(format!(
                "{}.{}.",
                BASE64_URL_SAFE_NO_PAD.encode(header.to_string()),
                BASE64_URL_SAFE_NO_PAD.encode(payload.to_string()),
            ));
        };

        let key_text = self.key_text();
        if key_text.is_empty() {
            return Output::NeedsKey;
        }
        let key = match algorithm {
            Algorithm::HS256 | Algorithm::HS384 | Algorithm::HS512 => {
                EncodingKey::from_secret(key_text.as_bytes())
            }
            Algorithm::ES256 | Algorithm::ES384 => EncodingKey::from_ec_pem(key_text.as_bytes()),
            Algorithm::EdDSA => EncodingKey::from_ed_pem(key_text.as_bytes()),
            _ => EncodingKey::from_rsa_pem(key_text.as_bytes()),
        };
        let key = match key {
            Ok(key) => key,
            Err(e) => return Output::Error(format!("Invalid key: {e}")),
        };
        match jsonwebtoken::encode(&Header::new(algorithm), &payload, &key) {
            Ok(token) => Output::Token(token),
            Err(e) => Output::Error(format!("Signing failed: {e}")),
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let rebuild = match message {
            Message::ToggleTime(claim, enabled) => {
                self.field_mut(claim).enabled = enabled;
                true
            }
            Message::TimeInput(claim, input) => {
                self.field_mut(claim).input = input;
                true
            }
            Message::OpenDatePicker(claim) => {
                self.field_mut(claim).open_date_picker();
                false
            }
            Message::CancelDate(claim) => {
                self.field_mut(claim).show_date_picker = false;
                false
            }
            Message::SubmitDate(claim, date) => {
                let field = self.field_mut(claim);
                field.picked_date = date;
                field.show_date_picker = false;
                field.show_time_picker = true;
                false
            }
            Message::CancelTime(claim) => {
                self.field_mut(claim).show_time_picker = false;
                false
            }
            Message::SubmitTime(claim, time) => {
                self.field_mut(claim).submit_time(time);
                true
            }
            Message::ToggleId(enabled) => {
                self.include_id = enabled;
                if enabled {
                    self.jti = Uuid::new_v4().to_string();
                }
                true
            }
            Message::AddClaim => {
                self.claims.push((String::new(), String::new()));
                false
            }
            Message::RemoveClaim(index) => {
                if index < self.claims.len() {
                    self.claims.remove(index);
                }
                true
            }
            Message::ClaimKeyChanged(index, key) => {
                if let Some(claim) = self.claims.get_mut(index) {
                    claim.0 = key;
                }
                true
            }
            Message::ClaimValueChanged(index, value) => {
                if let Some(claim) = self.claims.get_mut(index) {
                    claim.1 = value;
                }
                true
            }
            Message::AlgorithmChanged(algorithm) => {
                self.algorithm = algorithm;
                true
            }
            Message::KeyEdit(action) => {
                let is_edit = action.is_edit();
                perform_key_action(&mut self.key, action, self.algorithm.is_shared_secret());
                is_edit
            }
            Message::TokenAction(action) => {
                if !action.is_edit() {
                    self.token.perform(action);
                }
                false
            }
        };
        if rebuild {
            self.refresh_output();
        }
        Task::none()
    }

    pub fn view(&self) -> Element<Message> {
        Responsive::new(move |size| {
            let now = Local::now().timestamp();

            let form = scrollable(
                column![
                    self.view_options(now),
                    self.view_claims(),
                    self.view_signing()
                ]
                .spacing(12)
                .padding(4),
            )
            .height(Fill);
            let output = self.view_output();

            if size.width > WIDE_LAYOUT_MIN_WIDTH {
                row![
                    container(form).width(Length::FillPortion(1)).height(Fill),
                    container(output).width(Length::FillPortion(1)).height(Fill),
                ]
                .spacing(8)
                .height(Fill)
                .into()
            } else {
                column![
                    container(form).width(Fill).height(Length::FillPortion(1)),
                    container(output).width(Fill).height(Length::FillPortion(1)),
                ]
                .spacing(8)
                .height(Fill)
                .into()
            }
        })
        .into()
    }

    /// The checkbox options are laid out as two columns of equal-height cells:
    /// the checkboxes, then each option's inputs. The inputs line up because they
    /// all start at the same x, and each row's controls are sized independently so
    /// the wide ID input can't stretch the columns of the other rows.
    fn view_options(&self, now: i64) -> Element<Message> {
        let rows: Vec<[Element<Message>; 2]> = TimeClaim::ALL
            .into_iter()
            .map(|claim| self.time_cells(claim, now))
            .chain([self.id_cells()])
            .collect();

        let mut labels = Vec::new();
        let mut details = Vec::new();
        for [label, detail] in rows {
            for (column, cell) in [(&mut labels, label), (&mut details, detail)] {
                column.push(
                    container(cell)
                        .height(control_height())
                        .align_y(Center)
                        .into(),
                );
            }
        }

        scrollable(row![column(labels).spacing(4), column(details).spacing(4)].spacing(8))
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::default(),
            ))
            .into()
    }

    fn time_cells(&self, claim: TimeClaim, now: i64) -> [Element<Message>; 2] {
        let field = self.field(claim);
        let include = checkbox(field.enabled)
            .label(format!("Include {}", claim.name()))
            .on_toggle(move |enabled| Message::ToggleTime(claim, enabled));
        if !field.enabled {
            return [include.into(), text("").into()];
        }

        let calendar_button = button(
            svg(svg::Handle::from_memory(
                include_bytes!("../../assets/calendar.svg").as_slice(),
            ))
            .width(Fill)
            .height(Fill)
            .style(|theme: &Theme, _status| svg::Style {
                color: Some(theme.extended_palette().secondary.base.text),
            }),
        )
        .on_press(Message::OpenDatePicker(claim))
        .padding(INPUT_PADDING)
        .width(control_height())
        .height(control_height());

        let picker: Element<Message> = if field.show_date_picker {
            DatePicker::new(
                true,
                field.picked_date,
                calendar_button,
                Message::CancelDate(claim),
                move |date| Message::SubmitDate(claim, date),
            )
            .into()
        } else if field.show_time_picker {
            TimePicker::new(
                true,
                PickerTime::now_hms(true),
                calendar_button,
                Message::CancelTime(claim),
                move |time| Message::SubmitTime(claim, time),
            )
            .use_24h()
            .show_seconds()
            .into()
        } else {
            calendar_button.into()
        };

        let input = text_input("Timestamp", &field.input)
            .on_input(move |input| Message::TimeInput(claim, input))
            .font(crate::theme::monospace())
            .size(TEXT_SIZE)
            .padding(INPUT_PADDING)
            .width(monospace_input_width(TIMESTAMP_CHARS));

        let relative: Element<Message> = match field.timestamp() {
            Some(timestamp) => text(format!("({})", describe_relative(timestamp - now))).into(),
            None => text("(not a valid unix timestamp)")
                .style(text::danger)
                .into(),
        };

        [
            include.into(),
            row![input, picker, relative]
                .spacing(8)
                .align_y(Center)
                .into(),
        ]
    }

    fn id_cells(&self) -> [Element<Message>; 2] {
        let include = checkbox(self.include_id)
            .label("Include ID")
            .on_toggle(Message::ToggleId);
        if !self.include_id {
            return [include.into(), text("").into()];
        }
        let jti = text_input("", &self.jti)
            .font(crate::theme::monospace())
            .size(TEXT_SIZE)
            .padding(INPUT_PADDING)
            .width(monospace_input_width(UUID_CHARS));
        [include.into(), jti.into()]
    }

    fn view_claims(&self) -> Element<Message> {
        let mut claims = column![text("Claims").size(14)].spacing(4);
        for (index, (key, value)) in self.claims.iter().enumerate() {
            claims = claims.push(
                row![
                    text_input("Key", key)
                        .on_input(move |key| Message::ClaimKeyChanged(index, key))
                        .font(crate::theme::monospace()),
                    text_input("Value", value)
                        .on_input(move |value| Message::ClaimValueChanged(index, value))
                        .font(crate::theme::monospace()),
                    button(text("Remove")).on_press(Message::RemoveClaim(index)),
                ]
                .spacing(8),
            );
        }
        claims
            .push(button(text("Add claim")).on_press(Message::AddClaim))
            .into()
    }

    fn view_signing(&self) -> Element<Message> {
        let algorithm = pick_list(
            SigningAlgorithm::ALL,
            Some(self.algorithm),
            Message::AlgorithmChanged,
        );
        let mut signing = column![text("Algorithm").size(14), algorithm].spacing(4);
        if self.algorithm.algorithm().is_some() {
            let shared = self.algorithm.is_shared_secret();
            signing = signing
                .push(text(if shared { "Secret key" } else { "Private key" }).size(14))
                .push(key_editor(
                    &self.key,
                    shared,
                    if shared {
                        "Enter secret key..."
                    } else {
                        "Paste PEM private key..."
                    },
                    Message::KeyEdit,
                ));
        }
        signing.into()
    }

    fn view_output(&self) -> Element<Message> {
        let status: Element<Message> = match &self.output {
            Output::Token(_) => text("").into(),
            Output::NeedsKey => text("Enter a key to sign the token")
                .style(text::secondary)
                .into(),
            Output::Error(message) => text(message.as_str()).style(text::danger).into(),
        };
        column![
            text_editor(&self.token)
                .on_action(Message::TokenAction)
                .font(crate::theme::monospace())
                .wrapping(Wrapping::Glyph)
                .height(Fill),
            status,
        ]
        .spacing(4)
        .into()
    }
}

fn describe_relative(diff_seconds: i64) -> String {
    if diff_seconds == 0 {
        return "now".to_string();
    }
    let mut remaining = diff_seconds.unsigned_abs();
    if remaining >= 60 {
        remaining = (remaining + 30) / 60 * 60;
    }
    let units = [
        (remaining / 86400, "day"),
        (remaining % 86400 / 3600, "hour"),
        (remaining % 3600 / 60, "minute"),
        (remaining % 60, "second"),
    ];
    let description = units
        .iter()
        .filter(|(count, _)| *count > 0)
        .take(2)
        .map(|(count, unit)| format!("{count} {unit}{}", if *count == 1 { "" } else { "s" }))
        .collect::<Vec<_>>()
        .join(", ");
    if diff_seconds < 0 {
        format!("{description} ago")
    } else {
        format!("in {description}")
    }
}
