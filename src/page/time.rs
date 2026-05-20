use crate::page::{PageMeta, PageMode};
use crate::widgets::copiable_field;
use chrono::{
    DateTime, Datelike, Local, NaiveDateTime, NaiveTime, SecondsFormat, TimeZone, Timelike, Utc,
};
use iced::widget::{button, column, row, scrollable, svg, text_input};
use iced::{Element, Fill, Task, Theme};
use iced_aw::date_picker::Date as PickerDate;
use iced_aw::time_picker::Time as PickerTime;
use iced_aw::{DatePicker, TimePicker};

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
        title: "Time",
        keywords: &[
            "time",
            "date",
            "timestamp",
            "unix",
            "epoch",
            "iso",
            "utc",
            "rfc",
        ],
        modes: &[],
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Format {
    UnixSeconds,
    UnixMilliseconds,
    Iso8601Utc,
    Iso8601Local,
    Iso8601Condensed,
    Rfc2822,
    HumanReadable,
}

impl Format {
    const ALL: &[Self] = &[
        Self::UnixSeconds,
        Self::UnixMilliseconds,
        Self::Iso8601Utc,
        Self::Iso8601Local,
        Self::Iso8601Condensed,
        Self::Rfc2822,
        Self::HumanReadable,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::UnixSeconds => "Unix Timestamp (seconds)",
            Self::UnixMilliseconds => "Unix Timestamp (milliseconds)",
            Self::Iso8601Utc => "RFC 3339 / ISO 8601 (UTC)",
            Self::Iso8601Local => "ISO 8601 (Local)",
            Self::Iso8601Condensed => "ISO 8601 Basic",
            Self::Rfc2822 => "RFC 2822",
            Self::HumanReadable => "Human Readable (Local)",
        }
    }

    fn format(self, now: DateTime<Local>) -> String {
        let utc: DateTime<Utc> = now.into();
        match self {
            Self::UnixSeconds => now.timestamp().to_string(),
            Self::UnixMilliseconds => now.timestamp_millis().to_string(),
            Self::Iso8601Utc => utc.to_rfc3339_opts(SecondsFormat::Secs, true),
            Self::Iso8601Local => now.format("%Y-%m-%dT%H:%M:%S%:z").to_string(),
            Self::Iso8601Condensed => utc.format("%Y%m%dT%H%M%SZ").to_string(),
            Self::Rfc2822 => now.format("%a, %d %b %Y %H:%M:%S %z").to_string(),
            Self::HumanReadable => {
                let day = now.day();
                let suffix = match (day % 10, day % 100) {
                    (1, 11) | (2, 12) | (3, 13) => "th",
                    (1, _) => "st",
                    (2, _) => "nd",
                    (3, _) => "rd",
                    _ => "th",
                };
                format!(
                    "{}, {} {}{} {} at {}:{:02} {}",
                    now.format("%A"),
                    now.format("%B"),
                    day,
                    suffix,
                    now.format("%Y"),
                    now.format("%-I"),
                    now.minute(),
                    now.format("%P"),
                )
            }
        }
    }
}

pub struct Time {
    live: bool,
    now: DateTime<Local>,
    selected: DateTime<Local>,
    input: String,
    show_date_picker: bool,
    show_time_picker: bool,
    picked_date: PickerDate,
}

impl Default for Time {
    fn default() -> Self {
        let now = Local::now().with_nanosecond(0).unwrap();
        Self {
            live: true,
            now,
            selected: now,
            input: String::new(),
            show_date_picker: false,
            show_time_picker: false,
            picked_date: PickerDate::today(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    Copy(Format),
    CopyString(String),
    InputChanged(String),
    Now,
    OpenDatePicker,
    CancelDate,
    SubmitDate(PickerDate),
    CancelTime,
    SubmitTime(PickerTime),
}

impl Time {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => {
                self.now = Local::now().with_nanosecond(0).unwrap();
                if self.live {
                    self.selected = self.now;
                }
                Task::none()
            }
            Message::Copy(fmt) => iced::clipboard::write(fmt.format(self.selected)),
            Message::CopyString(s) => iced::clipboard::write(s),
            Message::InputChanged(s) => {
                self.live = false;
                self.input = s.clone();
                if let Some(dt) = parse_datetime(&s) {
                    self.selected = dt;
                }
                Task::none()
            }
            Message::Now => {
                self.live = true;
                self.input = String::new();
                self.now = Local::now().with_nanosecond(0).unwrap();
                self.selected = self.now;
                Task::none()
            }
            Message::OpenDatePicker => {
                self.picked_date = PickerDate::from_ymd(
                    self.selected.year(),
                    self.selected.month(),
                    self.selected.day(),
                );
                self.show_date_picker = true;
                Task::none()
            }
            Message::CancelDate => {
                self.show_date_picker = false;
                Task::none()
            }
            Message::SubmitDate(date) => {
                self.picked_date = date;
                self.show_date_picker = false;
                self.show_time_picker = true;
                Task::none()
            }
            Message::CancelTime => {
                self.show_time_picker = false;
                Task::none()
            }
            Message::SubmitTime(time) => {
                self.show_time_picker = false;
                let naive_date: chrono::NaiveDate = self.picked_date.into();
                let naive_time: NaiveTime = time.into();
                let naive_dt = NaiveDateTime::new(naive_date, naive_time);
                if let Some(dt) = Local.from_local_datetime(&naive_dt).single() {
                    self.live = false;
                    self.selected = dt;
                    self.input = dt.format("%Y-%m-%dT%H:%M:%S").to_string();
                }
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let fields: Vec<Element<Message>> = Format::ALL
            .iter()
            .map(|&fmt| {
                copiable_field(
                    Some(fmt.label()),
                    &fmt.format(self.selected),
                    Message::Copy(fmt),
                )
            })
            .collect();

        let toolbar_height = 30;

        let now_button = button("Now")
            .height(toolbar_height)
            .on_press_maybe(if self.live { None } else { Some(Message::Now) });

        let calendar_icon = svg(svg::Handle::from_memory(
            include_bytes!("../assets/calendar.svg").as_slice(),
        ))
        .width(Fill)
        .height(Fill)
        .style(|theme: &Theme, _status| svg::Style {
            color: Some(theme.extended_palette().secondary.base.text),
        });
        let pick_btn = button(calendar_icon)
            .on_press(Message::OpenDatePicker)
            .padding(4)
            .width(toolbar_height)
            .height(toolbar_height);
        let pick_element: Element<Message> = if self.show_date_picker {
            DatePicker::new(
                true,
                self.picked_date,
                pick_btn,
                Message::CancelDate,
                Message::SubmitDate,
            )
            .into()
        } else if self.show_time_picker {
            let current_time = PickerTime::now_hms(true);
            TimePicker::new(
                true,
                current_time,
                pick_btn,
                Message::CancelTime,
                Message::SubmitTime,
            )
            .use_24h()
            .show_seconds()
            .into()
        } else {
            pick_btn.into()
        };

        let input = text_input(
            "Enter date/time (ISO 8601, unix timestamp, ...)",
            &self.input,
        )
        .on_input(Message::InputChanged);
        let toolbar = row![now_button, pick_element, input]
            .spacing(8)
            .height(toolbar_height);

        let mut content = column![toolbar].spacing(8).padding(8);
        for field in fields {
            content = content.push(field);
        }
        if !self.live {
            let diff = (self.selected - self.now).num_seconds();

            let relative_time_str = format_relative(diff);
            content = content.push(copiable_field(
                Some("Relative Time"),
                &relative_time_str,
                Message::CopyString(relative_time_str.clone()),
            ));

            let relative_seconds_str = format!("{diff}");
            content = content.push(copiable_field(
                Some("Relative Seconds"),
                &relative_seconds_str,
                Message::CopyString(relative_seconds_str.clone()),
            ));
        }

        scrollable(content).height(Fill).into()
    }
}

fn format_relative(total_seconds: i64) -> String {
    let sign = if total_seconds < 0 { "ago" } else { "hence" };
    let mut rem = total_seconds.unsigned_abs();
    let days = rem / 86400;
    rem %= 86400;
    let hours = rem / 3600;
    rem %= 3600;
    let minutes = rem / 60;
    let seconds = rem % 60;

    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{days}d"));
    }
    if hours > 0 {
        parts.push(format!("{hours}h"));
    }
    if minutes > 0 {
        parts.push(format!("{minutes}m"));
    }
    parts.push(format!("{seconds}s"));

    format!("{} {sign}", parts.join(" "))
}

fn parse_datetime(s: &str) -> Option<DateTime<Local>> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }

    // Unix timestamp (seconds or milliseconds)
    if let Ok(n) = s.parse::<i64>() {
        let (secs, nanos) = if n.abs() > 1_000_000_000_000 {
            (n / 1000, ((n % 1000) * 1_000_000) as u32)
        } else {
            (n, 0)
        };
        return DateTime::from_timestamp(secs, nanos).map(|dt| dt.with_timezone(&Local));
    }

    // RFC 3339 / ISO 8601 with timezone
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Some(dt.with_timezone(&Local));
    }

    // ISO 8601 without timezone (assume local)
    if let Ok(ndt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M:%S") {
        return Local.from_local_datetime(&ndt).single();
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M") {
        return Local.from_local_datetime(&ndt).single();
    }

    // ISO 8601 date only (assume midnight local)
    if let Ok(ndt) = NaiveDateTime::parse_from_str(&format!("{s}T00:00:00"), "%Y-%m-%dT%H:%M:%S") {
        return Local.from_local_datetime(&ndt).single();
    }

    // RFC 2822
    if let Ok(dt) = DateTime::parse_from_rfc2822(s) {
        return Some(dt.with_timezone(&Local));
    }

    None
}
