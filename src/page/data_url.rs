use crate::page::{PageMeta, PageMode};
use crate::widgets::copiable_field;
use base64::prelude::*;
use iced::Length::Fixed;
use iced::widget::text::Wrapping;
use iced::widget::{button, center, column, container, row, scrollable, text, text_editor};
use iced::{Border, Element, Fill, Theme};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    FileToUrl,
    FileFromUrl,
}

impl PageMode for Mode {
    fn title(&self) -> &'static str {
        match self {
            Mode::FileToUrl => "File to URL",
            Mode::FileFromUrl => "File from URL",
        }
    }
    fn keywords(&self) -> &'static [&'static str] {
        match self {
            Mode::FileToUrl => &["encode", "file", "data", "url", "base64"],
            Mode::FileFromUrl => &["decode", "file", "data", "url", "base64"],
        }
    }
}

pub fn meta() -> PageMeta<Mode> {
    PageMeta {
        title: "Data URL Encode",
        keywords: &["data", "url", "encode", "decode", "file", "base64", "mime"],
        modes: &[Mode::FileToUrl, Mode::FileFromUrl],
    }
}

enum PageState {
    FileToUrl {
        file: Option<LoadedFile>,
        hovering: bool,
        output_base64: String,
        output_percent: String,
    },
    FileFromUrl {
        input: text_editor::Content,
        result: Result<ParsedDataUrl, String>,
        save_status: Option<String>,
    },
}

struct ParsedDataUrl {
    mime: String,
    bytes: Vec<u8>,
}

struct LoadedFile {
    path: PathBuf,
    bytes: Vec<u8>,
}

pub struct DataUrl {
    mode: Mode,
    state: PageState,
}

impl DataUrl {
    pub fn new(mode: &Mode) -> Self {
        Self {
            mode: mode.clone(),
            state: match mode {
                Mode::FileToUrl => PageState::FileToUrl {
                    file: None,
                    hovering: false,
                    output_base64: String::new(),
                    output_percent: String::new(),
                },
                Mode::FileFromUrl => PageState::FileFromUrl {
                    input: text_editor::Content::new(),
                    result: Err(String::new()),
                    save_status: None,
                },
            },
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    FileDropped(PathBuf),
    FileHovered,
    FilesHoveredLeft,
    CopyBase64,
    CopyPercent,
    SwitchMode(Mode),
    UrlInput(text_editor::Action),
    SaveFile,
    FileSaved(Result<(), String>),
}

impl DataUrl {
    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::FileDropped(path) => {
                if let PageState::FileToUrl {
                    file,
                    hovering,
                    output_base64,
                    output_percent,
                } = &mut self.state
                {
                    *hovering = false;
                    match std::fs::read(&path) {
                        Ok(bytes) => {
                            let mime = mime_from_extension(&path);
                            let b64 = BASE64_STANDARD.encode(&bytes);
                            *output_base64 = format!("data:{mime};base64,{b64}");
                            let pct = percent_encode(&bytes);
                            *output_percent = format!("data:{mime},{pct}");
                            *file = Some(LoadedFile { path, bytes });
                        }
                        Err(e) => {
                            let err = format!("Failed to read file: {e}");
                            *output_base64 = err.clone();
                            *output_percent = err;
                            *file = None;
                        }
                    }
                }
                iced::Task::none()
            }
            Message::FileHovered => {
                if let PageState::FileToUrl { hovering, .. } = &mut self.state {
                    *hovering = true;
                }
                iced::Task::none()
            }
            Message::FilesHoveredLeft => {
                if let PageState::FileToUrl { hovering, .. } = &mut self.state {
                    *hovering = false;
                }
                iced::Task::none()
            }
            Message::CopyBase64 => {
                if let PageState::FileToUrl { output_base64, .. } = &self.state {
                    return iced::clipboard::write(output_base64.clone());
                }
                iced::Task::none()
            }
            Message::CopyPercent => {
                if let PageState::FileToUrl { output_percent, .. } = &self.state {
                    return iced::clipboard::write(output_percent.clone());
                }
                iced::Task::none()
            }
            Message::SwitchMode(_) => {
                // Handled by the app-level update
                iced::Task::none()
            }
            Message::SaveFile => {
                if let PageState::FileFromUrl {
                    result: Ok(parsed), ..
                } = &self.state
                {
                    let bytes = parsed.bytes.clone();
                    let default_name = default_filename(&parsed.mime);
                    return iced::Task::future(async move {
                        let dialog = rfd::AsyncFileDialog::new().set_file_name(&default_name);
                        match dialog.save_file().await {
                            Some(handle) => {
                                let path = handle.path();
                                match std::fs::write(path, &bytes) {
                                    Ok(()) => Message::FileSaved(Ok(())),
                                    Err(e) => {
                                        Message::FileSaved(Err(format!("Failed to write: {e}")))
                                    }
                                }
                            }
                            None => Message::FileSaved(Ok(())),
                        }
                    });
                }
                iced::Task::none()
            }
            Message::FileSaved(result) => {
                if let PageState::FileFromUrl { save_status, .. } = &mut self.state {
                    *save_status = match result {
                        Ok(()) => None,
                        Err(e) => Some(e),
                    };
                }
                iced::Task::none()
            }
            Message::UrlInput(action) => {
                if let PageState::FileFromUrl { input, result, .. } = &mut self.state {
                    let is_edit = action.is_edit();
                    input.perform(action);
                    if is_edit {
                        let src = input.text();
                        let trimmed = src.trim();
                        if trimmed.is_empty() {
                            *result = Err(String::new());
                        } else {
                            *result = parse_data_url(trimmed);
                        }
                    }
                }
                iced::Task::none()
            }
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
        row![tab(Mode::FileToUrl), tab(Mode::FileFromUrl)]
            .spacing(4)
            .into()
    }

    pub fn view(&self) -> Element<Message> {
        let tabs = self.view_tabs();
        let content: Element<Message> = match &self.state {
            PageState::FileToUrl {
                file,
                hovering,
                output_base64,
                output_percent,
            } => {
                let label = if let Some(f) = file {
                    let name = f
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_else(|| f.path.display().to_string());
                    format!("{name}\n{}", format_bytes(f.bytes.len()))
                } else {
                    "Drop a file here".to_string()
                };

                let is_hovering = *hovering;
                let drop_zone = center(text(label).size(16))
                    .width(Fill)
                    .height(Fixed(200.0))
                    .style(move |theme: &Theme| {
                        let palette = theme.extended_palette();
                        let border_color = if is_hovering {
                            palette.primary.base.color
                        } else {
                            palette.background.strong.color
                        };
                        container::Style {
                            border: Border {
                                color: border_color,
                                width: 2.0,
                                radius: 8.0.into(),
                            },
                            ..Default::default()
                        }
                    });

                let base64_label = if file.is_some() {
                    format!("Base64 ({})", format_bytes(output_base64.len()))
                } else {
                    "Base64".to_string()
                };

                let percent_label = if file.is_some() {
                    format!("Percent-encoded ({})", format_bytes(output_percent.len()))
                } else {
                    "Percent-encoded".to_string()
                };

                scrollable(
                    column![
                        drop_zone,
                        column![
                            text(base64_label).size(12),
                            copiable_field(
                                None,
                                truncate_for_display(output_base64),
                                Message::CopyBase64
                            ),
                        ]
                        .spacing(2),
                        column![
                            text(percent_label).size(12),
                            copiable_field(
                                None,
                                truncate_for_display(output_percent),
                                Message::CopyPercent
                            ),
                        ]
                        .spacing(2),
                    ]
                    .spacing(8)
                    .height(Fill),
                )
                .height(Fill)
                .into()
            }
            PageState::FileFromUrl {
                input,
                result,
                save_status,
            } => {
                let status: Element<Message> = match result {
                    Ok(parsed) => {
                        let mut col = column![
                            row![
                                text(format!("MIME type: {}", parsed.mime)).size(14),
                                text(format!("Size: {}", format_bytes(parsed.bytes.len())))
                                    .size(14),
                            ]
                            .spacing(16),
                            button(text("Save file"))
                                .on_press(Message::SaveFile)
                                .style(button::primary),
                        ]
                        .spacing(8);
                        if let Some(err) = save_status {
                            col = col.push(
                                text(err.as_str())
                                    .size(14)
                                    .color(iced::Color::from_rgb(0.9, 0.2, 0.2)),
                            );
                        }
                        col.into()
                    }
                    Err(msg) if msg.is_empty() => text("").into(),
                    Err(msg) => text(msg.as_str())
                        .size(14)
                        .color(iced::Color::from_rgb(0.9, 0.2, 0.2))
                        .into(),
                };

                column![
                    text_editor(input)
                        .placeholder("Paste a data URL here (e.g. data:image/png;base64,...)")
                        .wrapping(Wrapping::Glyph)
                        .on_action(Message::UrlInput)
                        .height(Fill),
                    status,
                ]
                .spacing(8)
                .height(Fill)
                .into()
            }
        };

        column![tabs, content]
            .spacing(16)
            .padding(8)
            .height(Fill)
            .into()
    }
}

fn mime_from_extension(path: &std::path::Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("ico") => "image/x-icon",
        Some("bmp") => "image/bmp",
        Some("tiff" | "tif") => "image/tiff",
        Some("avif") => "image/avif",
        Some("pdf") => "application/pdf",
        Some("json") => "application/json",
        Some("xml") => "application/xml",
        Some("zip") => "application/zip",
        Some("gz") => "application/gzip",
        Some("wasm") => "application/wasm",
        Some("js" | "mjs") => "text/javascript",
        Some("css") => "text/css",
        Some("html" | "htm") => "text/html",
        Some("txt") => "text/plain",
        Some("csv") => "text/csv",
        Some("mp3") => "audio/mpeg",
        Some("ogg") => "audio/ogg",
        Some("wav") => "audio/wav",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        _ => "application/octet-stream",
    }
}

fn percent_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 3);
    for &b in bytes {
        match b {
            // RFC 3986 unreserved characters
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push('%');
                out.push(HEX_UPPER[b as usize >> 4] as char);
                out.push(HEX_UPPER[b as usize & 0xF] as char);
            }
        }
    }
    out
}

const HEX_UPPER: &[u8; 16] = b"0123456789ABCDEF";

fn parse_data_url(input: &str) -> Result<ParsedDataUrl, String> {
    let rest = input
        .strip_prefix("data:")
        .ok_or("Data URL must start with \"data:\"")?;

    let comma_pos = rest
        .find(',')
        .ok_or("Missing comma separator in data URL")?;

    let meta = &rest[..comma_pos];
    let data = &rest[comma_pos + 1..];

    let (mime, is_base64) = if let Some(m) = meta.strip_suffix(";base64") {
        (m, true)
    } else {
        (meta, false)
    };

    let mime = if mime.is_empty() {
        "text/plain;charset=US-ASCII".to_string()
    } else {
        mime.to_string()
    };

    let bytes = if is_base64 {
        BASE64_STANDARD
            .decode(data)
            .map_err(|e| format!("Invalid base64: {e}"))?
    } else {
        percent_decode(data)?
    };

    Ok(ParsedDataUrl { mime, bytes })
}

fn percent_decode(input: &str) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    let mut chars = input.bytes();
    while let Some(b) = chars.next() {
        if b == b'%' {
            let hi = chars
                .next()
                .ok_or("Incomplete percent-encoding: expected two hex digits after %")?;
            let lo = chars
                .next()
                .ok_or("Incomplete percent-encoding: expected two hex digits after %")?;
            let val = u8::from_str_radix(&format!("{}{}", hi as char, lo as char), 16)
                .map_err(|_| format!("Invalid percent-encoding: %{}{}", hi as char, lo as char))?;
            bytes.push(val);
        } else {
            bytes.push(b);
        }
    }
    Ok(bytes)
}

fn default_filename(mime: &str) -> String {
    let ext = match mime {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/svg+xml" => "svg",
        "image/x-icon" => "ico",
        "image/bmp" => "bmp",
        "image/tiff" => "tiff",
        "image/avif" => "avif",
        "application/pdf" => "pdf",
        "application/json" => "json",
        "application/xml" => "xml",
        "application/zip" => "zip",
        "application/gzip" => "gz",
        "application/wasm" => "wasm",
        "application/octet-stream" => "bin",
        "text/javascript" => "js",
        "text/css" => "css",
        "text/html" => "html",
        "text/plain" | "text/plain;charset=US-ASCII" => "txt",
        "text/csv" => "csv",
        "audio/mpeg" => "mp3",
        "audio/ogg" => "ogg",
        "audio/wav" => "wav",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "font/woff" => "woff",
        "font/woff2" => "woff2",
        "font/ttf" => "ttf",
        "font/otf" => "otf",
        _ => "bin",
    };
    format!("file.{ext}")
}

const DISPLAY_LIMIT: usize = 1000;

fn truncate_for_display(s: &str) -> &str {
    if s.len() <= DISPLAY_LIMIT {
        s
    } else {
        &s[..DISPLAY_LIMIT]
    }
}

fn format_bytes(n: usize) -> String {
    if n < 1024 {
        format!("{n} B")
    } else if n < 1024 * 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else if n < 1024 * 1024 * 1024 {
        format!("{:.1} MB", n as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.1} GB", n as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}
