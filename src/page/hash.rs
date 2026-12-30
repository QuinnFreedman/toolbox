use crate::page::{PageMeta, PageMode};
use crate::widgets::copiable_field;
use base64::prelude::*;
use enum_map::{Enum, EnumMap, enum_map};
use iced::task::Handle;
use iced::widget::text::Wrapping;
use iced::widget::{
    Responsive, button, center, column, container, row, scrollable, text, text_editor,
};
use iced::{Border, Element, Fill, Length, Task, Theme};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Text,
    Buffer,
    File,
}

impl PageMode for Mode {
    fn title(&self) -> &'static str {
        match self {
            Mode::Text => "Text",
            Mode::Buffer => "Buffer",
            Mode::File => "File",
        }
    }
    fn keywords(&self) -> &'static [&'static str] {
        match self {
            Mode::Text => &["text", "string", "utf8"],
            Mode::Buffer => &["buffer", "base64", "binary"],
            Mode::File => &["file", "drop", "checksum"],
        }
    }
}

pub fn meta() -> PageMeta<Mode> {
    PageMeta {
        title: "Hash",
        keywords: &["hash", "checksum", "sha", "md5", "crc", "blake", "digest"],
        modes: &[Mode::Text, Mode::Buffer, Mode::File],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum Algorithm {
    Crc32,
    Md5,
    Sha1,
    Sha224,
    Sha256,
    Sha384,
    Sha512,
    Sha3_256,
    Sha3_512,
    Blake3,
}

impl Algorithm {
    fn name(self) -> &'static str {
        match self {
            Self::Crc32 => "CRC-32",
            Self::Md5 => "MD5",
            Self::Sha1 => "SHA-1",
            Self::Sha224 => "SHA-224",
            Self::Sha256 => "SHA-256",
            Self::Sha384 => "SHA-384",
            Self::Sha512 => "SHA-512",
            Self::Sha3_256 => "SHA3-256",
            Self::Sha3_512 => "SHA3-512",
            Self::Blake3 => "BLAKE3",
        }
    }
}

struct LoadedFile {
    path: PathBuf,
    bytes: Vec<u8>,
}

enum Input {
    Text(text_editor::Content),
    Buffer(text_editor::Content),
    File {
        file: Option<LoadedFile>,
        hovering: bool,
    },
}

pub struct Hash {
    mode: Mode,
    input: Input,
    results: Result<EnumMap<Algorithm, String>, String>,
    hash_handle: Option<Handle>,
}

impl Hash {
    pub fn new(mode: &Mode) -> Self {
        let input = match mode {
            Mode::Text => Input::Text(text_editor::Content::new()),
            Mode::Buffer => Input::Buffer(text_editor::Content::new()),
            Mode::File => Input::File {
                file: None,
                hovering: false,
            },
        };
        Self {
            mode: mode.clone(),
            input,
            results: Ok(compute_hashes(&[])),
            hash_handle: None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    SwitchMode(Mode),
    InputEdit(text_editor::Action),
    FileDropped(PathBuf),
    FileHovered,
    FilesHoveredLeft,
    HashesComputed(Box<EnumMap<Algorithm, String>>),
    CopyHash(Algorithm),
}

const ASYNC_HASH_THRESHOLD: usize = 256 * 1024;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn compute_hashes(input: &[u8]) -> EnumMap<Algorithm, String> {
    fn hash_010<D: md5::Digest>(input: &[u8]) -> String {
        let mut h = D::new();
        md5::Digest::update(&mut h, input);
        hex(&h.finalize())
    }

    fn hash_011<D: sha2::Digest>(input: &[u8]) -> String {
        let mut h = D::new();
        sha2::Digest::update(&mut h, input);
        hex(&h.finalize())
    }

    let crc = {
        let mut h = crc32fast::Hasher::new();
        h.update(input);
        h.finalize()
    };

    enum_map! {
        Algorithm::Crc32 => format!("{:08x}", crc),
        Algorithm::Md5 => hash_010::<md5::Md5>(input),
        Algorithm::Sha1 => hash_010::<sha1::Sha1>(input),
        Algorithm::Sha224 => hash_011::<sha2::Sha224>(input),
        Algorithm::Sha256 => hash_011::<sha2::Sha256>(input),
        Algorithm::Sha384 => hash_011::<sha2::Sha384>(input),
        Algorithm::Sha512 => hash_011::<sha2::Sha512>(input),
        Algorithm::Sha3_256 => hash_010::<sha3::Sha3_256>(input),
        Algorithm::Sha3_512 => hash_010::<sha3::Sha3_512>(input),
        Algorithm::Blake3 => blake3::hash(input).to_hex().to_string(),
    }
}

impl Hash {
    fn recompute(&mut self) -> Task<Message> {
        self.hash_handle = None;

        let bytes = match &self.input {
            Input::Text(content) => content.text().into_bytes(),
            Input::Buffer(content) => match BASE64_STANDARD.decode(content.text().trim()) {
                Ok(b) => b,
                Err(e) => {
                    self.results = Err(format!("Invalid base64: {e}"));
                    return Task::none();
                }
            },
            Input::File { file: Some(f), .. } => {
                if f.bytes.len() > ASYNC_HASH_THRESHOLD {
                    let bytes = f.bytes.clone();
                    let (task, handle) = Task::perform(
                        async move { Box::new(compute_hashes(&bytes)) },
                        Message::HashesComputed,
                    )
                    .abortable();
                    self.hash_handle = Some(handle.abort_on_drop());
                    self.results = Ok(EnumMap::default());
                    return task;
                }
                self.results = Ok(compute_hashes(&f.bytes));
                return Task::none();
            }
            Input::File { file: None, .. } => {
                self.results = Ok(EnumMap::default());
                return Task::none();
            }
        };

        if bytes.len() > ASYNC_HASH_THRESHOLD {
            let (task, handle) = Task::perform(
                async move { Box::new(compute_hashes(&bytes)) },
                Message::HashesComputed,
            )
            .abortable();
            self.hash_handle = Some(handle.abort_on_drop());
            self.results = Ok(EnumMap::default());
            task
        } else {
            self.results = Ok(compute_hashes(&bytes));
            Task::none()
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::SwitchMode(_) => {
                // Handled by the app-level update
                Task::none()
            }
            Message::InputEdit(action) => {
                let is_edit = action.is_edit();
                match &mut self.input {
                    Input::Text(content) | Input::Buffer(content) => content.perform(action),
                    Input::File { .. } => {}
                }
                if is_edit {
                    self.recompute()
                } else {
                    Task::none()
                }
            }
            Message::FileDropped(path) => {
                if !matches!(self.input, Input::File { .. }) {
                    return Task::none();
                }
                match std::fs::read(&path) {
                    Ok(bytes) => {
                        self.input = Input::File {
                            file: Some(LoadedFile { path, bytes }),
                            hovering: false,
                        };
                        self.recompute()
                    }
                    Err(e) => {
                        self.input = Input::File {
                            file: None,
                            hovering: false,
                        };
                        self.results = Err(format!("Failed to read file: {e}"));
                        Task::none()
                    }
                }
            }
            Message::FileHovered => {
                if let Input::File { hovering, .. } = &mut self.input {
                    *hovering = true;
                }
                Task::none()
            }
            Message::FilesHoveredLeft => {
                if let Input::File { hovering, .. } = &mut self.input {
                    *hovering = false;
                }
                Task::none()
            }
            Message::HashesComputed(table) => {
                self.hash_handle = None;
                self.results = Ok(*table);
                Task::none()
            }
            Message::CopyHash(algo) => {
                if let Ok(table) = &self.results {
                    let value = &table[algo];
                    if !value.is_empty() {
                        return iced::clipboard::write(value.clone());
                    }
                }
                Task::none()
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        let breakpoint = 600.0;

        column![
            self.view_tabs(),
            Responsive::new(move |size| {
                let input_pane = container(self.view_input()).height(Fill);

                let all_rows: Vec<Element<Message>> = if self.hash_handle.is_some() {
                    vec![text("Hashing...").into()]
                } else {
                    match &self.results {
                        Err(err) => vec![
                            text(err.as_str())
                                .style(|theme: &Theme| text::Style {
                                    color: Some(theme.extended_palette().danger.base.color),
                                })
                                .into(),
                        ],
                        Ok(table) => table
                            .iter()
                            .map(|(algo, value)| {
                                copiable_field(Some(algo.name()), value, Message::CopyHash(algo))
                            })
                            .collect(),
                    }
                };
                let output_pane = scrollable(column(all_rows).spacing(8).padding(4)).height(Fill);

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
                        container(input_pane)
                            .width(Fill)
                            .height(Length::FillPortion(1)),
                        container(output_pane)
                            .width(Fill)
                            .height(Length::FillPortion(2)),
                    ]
                    .spacing(8)
                    .height(Fill)
                    .into()
                }
            })
        ]
        .padding(8)
        .spacing(8)
        .into()
    }

    fn view_tab(&self, mode: Mode) -> Element<Message> {
        let is_active = self.mode == mode;
        button(text(mode.title()))
            .padding([4, 12])
            .on_press_maybe((!is_active).then(|| Message::SwitchMode(mode)))
            .style(move |theme, status| {
                if is_active {
                    button::primary(theme, button::Status::Active)
                } else {
                    button::secondary(theme, status)
                }
            })
            .into()
    }

    fn view_tabs(&self) -> Element<Message> {
        row![
            self.view_tab(Mode::Text),
            self.view_tab(Mode::Buffer),
            self.view_tab(Mode::File),
        ]
        .spacing(4)
        .into()
    }

    fn view_input(&self) -> Element<Message> {
        match &self.input {
            Input::Text(content) => text_editor(content)
                .placeholder("Paste text to hash...")
                .font(crate::theme::monospace())
                .wrapping(Wrapping::WordOrGlyph)
                .on_action(Message::InputEdit)
                .height(Fill)
                .into(),
            Input::Buffer(content) => text_editor(content)
                .placeholder("Paste base64-encoded data...")
                .font(crate::theme::monospace())
                .wrapping(Wrapping::WordOrGlyph)
                .on_action(Message::InputEdit)
                .height(Fill)
                .into(),
            Input::File { file, hovering } => {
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

                center(text(label).size(16))
                    .width(Fill)
                    .height(Fill)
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
                    })
                    .into()
            }
        }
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
