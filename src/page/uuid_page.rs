use crate::page::{PageMeta, PageMode};
use crate::widgets::copiable_field;
use iced::widget::{Responsive, button, column, pick_list, row, scrollable, text, text_input};
use iced::{Element, Fill, Length};
use std::fmt;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Generate,
    Parse,
}

impl PageMode for Mode {
    fn title(&self) -> &'static str {
        match self {
            Mode::Generate => "Generate",
            Mode::Parse => "Parse",
        }
    }
    fn keywords(&self) -> &'static [&'static str] {
        match self {
            Mode::Generate => &["generate", "create", "new", "random"],
            Mode::Parse => &["parse", "decode", "inspect", "info"],
        }
    }
}

pub fn meta() -> PageMeta<Mode> {
    PageMeta {
        title: "UUID",
        keywords: &["uuid", "guid", "unique", "identifier", "generate", "parse"],
        modes: &[Mode::Generate, Mode::Parse],
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Namespace {
    Dns,
    Url,
    Oid,
    X500,
    Custom,
}

const NAMESPACES: &[Namespace] = &[
    Namespace::Dns,
    Namespace::Url,
    Namespace::Oid,
    Namespace::X500,
    Namespace::Custom,
];

impl fmt::Display for Namespace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Namespace::Dns => write!(f, "DNS"),
            Namespace::Url => write!(f, "URL"),
            Namespace::Oid => write!(f, "OID"),
            Namespace::X500 => write!(f, "X500"),
            Namespace::Custom => write!(f, "Custom"),
        }
    }
}

impl Namespace {
    fn to_uuid(self, custom_uuid: &str) -> Option<Uuid> {
        match self {
            Namespace::Dns => Some(Uuid::NAMESPACE_DNS),
            Namespace::Url => Some(Uuid::NAMESPACE_URL),
            Namespace::Oid => Some(Uuid::NAMESPACE_OID),
            Namespace::X500 => Some(Uuid::NAMESPACE_X500),
            Namespace::Custom => Uuid::try_parse(custom_uuid).ok(),
        }
    }
}

enum PageState {
    Generate {
        namespace: Namespace,
        custom_namespace: String,
        name: String,
        node_id: String,
        uuids: Vec<(&'static str, String)>,
    },
    Parse {
        input: String,
        result: Option<ParseResult>,
    },
}

struct ParseResult {
    metadata_fields: Vec<(&'static str, String)>,
    data_fields: Vec<(&'static str, String)>,
    error: Option<String>,
}

pub struct UuidPage {
    mode: Mode,
    state: PageState,
}

impl UuidPage {
    pub fn new(mode: &Mode) -> Self {
        Self {
            mode: mode.clone(),
            state: match mode {
                Mode::Generate => {
                    let namespace = Namespace::Url;
                    let name = "example.com".to_string();
                    let ns_uuid = namespace.to_uuid("");
                    let node_id = default_node_id();
                    let node_bytes = parse_node_id(&node_id);
                    PageState::Generate {
                        uuids: generate_all(ns_uuid.as_ref(), name.as_bytes(), node_bytes.as_ref()),
                        namespace,
                        custom_namespace: String::new(),
                        name,
                        node_id,
                    }
                }
                Mode::Parse => PageState::Parse {
                    input: String::new(),
                    result: None,
                },
            },
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    SwitchMode(Mode),
    GenerateNew,
    CopyUuid(usize),
    NamespaceChanged(Namespace),
    CustomNamespaceChanged(String),
    NameChanged(String),
    NodeIdChanged(String),
    ParseInput(String),
    CopyField(usize),
}

impl UuidPage {
    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::SwitchMode(_) => iced::Task::none(),
            Message::GenerateNew => {
                self.regenerate();
                iced::Task::none()
            }
            Message::NamespaceChanged(ns) => {
                if let PageState::Generate { namespace, .. } = &mut self.state {
                    *namespace = ns;
                }
                self.regenerate();
                iced::Task::none()
            }
            Message::CustomNamespaceChanged(val) => {
                if let PageState::Generate {
                    custom_namespace, ..
                } = &mut self.state
                {
                    *custom_namespace = val;
                }
                self.regenerate();
                iced::Task::none()
            }
            Message::NameChanged(val) => {
                if let PageState::Generate { name, .. } = &mut self.state {
                    *name = val;
                }
                self.regenerate();
                iced::Task::none()
            }
            Message::NodeIdChanged(val) => {
                if let PageState::Generate { node_id, .. } = &mut self.state {
                    *node_id = val;
                }
                self.regenerate();
                iced::Task::none()
            }
            Message::CopyUuid(idx) => {
                if let PageState::Generate { uuids, .. } = &self.state {
                    if let Some((_, value)) = uuids.get(idx) {
                        return iced::clipboard::write(value.clone());
                    }
                }
                iced::Task::none()
            }
            Message::ParseInput(input) => {
                if let PageState::Parse { input: i, result } = &mut self.state {
                    *i = input.clone();
                    let trimmed = input.trim();
                    if trimmed.is_empty() {
                        *result = None;
                    } else {
                        *result = Some(parse_uuid(trimmed));
                    }
                }
                iced::Task::none()
            }
            Message::CopyField(idx) => {
                if let PageState::Parse {
                    result: Some(res), ..
                } = &self.state
                {
                    if let Some((_, value)) = res.data_fields.get(idx) {
                        return iced::clipboard::write(value.clone());
                    }
                }
                iced::Task::none()
            }
        }
    }

    fn regenerate(&mut self) {
        if let PageState::Generate {
            namespace,
            custom_namespace,
            name,
            node_id,
            uuids,
        } = &mut self.state
        {
            let ns_uuid = namespace.to_uuid(custom_namespace);
            let node_bytes = parse_node_id(node_id);
            *uuids = generate_all(ns_uuid.as_ref(), name.as_bytes(), node_bytes.as_ref());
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
        row![tab(Mode::Generate), tab(Mode::Parse)]
            .spacing(4)
            .into()
    }

    pub fn view(&self) -> Element<Message> {
        let tabs = self.view_tabs();
        match &self.state {
            PageState::Generate {
                namespace,
                custom_namespace,
                name,
                node_id,
                uuids,
            } => {
                let fields: Vec<Element<Message>> = uuids
                    .iter()
                    .enumerate()
                    .map(|(i, (label, value))| {
                        copiable_field(Some(label), value, Message::CopyUuid(i))
                    })
                    .collect();

                let ns = *namespace;
                let custom_ns = custom_namespace.clone();
                let name = name.clone();
                let node_id = node_id.clone();

                let inputs = Responsive::new(move |size| {
                    let mut ns_items: Vec<Element<Message>> = vec![
                        text("Namespace").size(14).into(),
                        pick_list(NAMESPACES, Some(ns), Message::NamespaceChanged).into(),
                    ];
                    if ns == Namespace::Custom {
                        ns_items.push(
                            text_input("Custom namespace UUID...", &custom_ns)
                                .on_input(Message::CustomNamespaceChanged)
                                .into(),
                        );
                    }

                    let name_items: Vec<Element<Message>> = vec![
                        text("Name").size(14).into(),
                        text_input("Name for v3/v5...", &name)
                            .on_input(Message::NameChanged)
                            .into(),
                    ];

                    let node_items: Vec<Element<Message>> = vec![
                        text("Node ID").size(14).into(),
                        text_input("aabbccddeeff", &node_id)
                            .on_input(Message::NodeIdChanged)
                            .into(),
                    ];

                    if size.width > 600.0 {
                        let mut r = row![].spacing(8).align_y(iced::Alignment::Center);
                        for item in ns_items {
                            r = r.push(item);
                        }
                        for item in name_items {
                            r = r.push(item);
                        }
                        for item in node_items {
                            r = r.push(item);
                        }
                        r.into()
                    } else {
                        column![
                            row(ns_items).spacing(8).align_y(iced::Alignment::Center),
                            row(name_items).spacing(8).align_y(iced::Alignment::Center),
                            row(node_items).spacing(8).align_y(iced::Alignment::Center),
                        ]
                        .spacing(8)
                        .into()
                    }
                });

                column![
                    tabs,
                    iced::widget::container(inputs)
                        .width(Fill)
                        .height(Length::Shrink),
                    button(text("New UUIDs"))
                        .on_press(Message::GenerateNew)
                        .style(button::primary),
                    scrollable(column(fields).spacing(8)).height(Fill),
                ]
                .spacing(16)
                .padding(8)
                .height(Fill)
                .into()
            }
            PageState::Parse { input, result } => {
                let output: Element<Message> = match result {
                    None => text("").into(),
                    Some(res) => {
                        let mut items: Vec<Element<Message>> = Vec::new();
                        if let Some(err) = &res.error {
                            items.push(
                                text(err.as_str())
                                    .size(14)
                                    .color(iced::Color::from_rgb(0.9, 0.2, 0.2))
                                    .into(),
                            );
                        }
                        for (label, value) in &res.metadata_fields {
                            let bold = iced::Font {
                                weight: iced::font::Weight::Bold,
                                ..iced::Font::DEFAULT
                            };
                            items.push(
                                row![
                                    text(format!("{label}: ")).size(14).font(bold),
                                    text(value).size(14),
                                ]
                                .into(),
                            );
                        }
                        for (i, (label, value)) in res.data_fields.iter().enumerate() {
                            items.push(copiable_field(Some(label), value, Message::CopyField(i)));
                        }
                        column(items).spacing(8).into()
                    }
                };

                column![
                    tabs,
                    text_input("Paste a UUID here...", input).on_input(Message::ParseInput),
                    scrollable(column![output].padding(8)).height(Fill),
                ]
                .spacing(8)
                .padding(8)
                .height(Fill)
                .into()
            }
        }
    }
}

fn extract_data_bits(bytes: &[u8; 16]) -> String {
    let mut val: u128 = 0;
    for &b in &bytes[0..6] {
        val = (val << 8) | b as u128;
    }
    val = (val << 4) | (bytes[6] & 0x0f) as u128;
    val = (val << 8) | bytes[7] as u128;
    val = (val << 6) | (bytes[8] & 0x3f) as u128;
    for &b in &bytes[9..16] {
        val = (val << 8) | b as u128;
    }
    format!("{val:031x}")
}

fn extract_rand_62(bytes: &[u8; 16]) -> String {
    let mut val: u64 = (bytes[8] & 0x3f) as u64;
    for &b in &bytes[9..16] {
        val = (val << 8) | b as u64;
    }
    format!("{val:016x}")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn generate_all(
    ns_uuid: Option<&Uuid>,
    name: &[u8],
    node_id: Option<&[u8; 6]>,
) -> Vec<(&'static str, String)> {
    let context = uuid::timestamp::context::NoContext;
    let ts = uuid::Timestamp::now(context);
    let invalid_node = "(invalid node ID)".to_string();

    let mut uuids = vec![(
        "v1 (Timestamp + Node)",
        match node_id {
            Some(node) => Uuid::new_v1(ts, node).to_string(),
            None => invalid_node.clone(),
        },
    )];

    if let Some(ns) = ns_uuid {
        uuids.push(("v3 (MD5)", Uuid::new_v3(ns, name).to_string()));
    } else {
        uuids.push(("v3 (MD5)", "(invalid namespace)".to_string()));
    }

    uuids.push(("v4 (Random)", Uuid::new_v4().to_string()));

    if let Some(ns) = ns_uuid {
        uuids.push(("v5 (SHA-1)", Uuid::new_v5(ns, name).to_string()));
    } else {
        uuids.push(("v5 (SHA-1)", "(invalid namespace)".to_string()));
    }

    uuids.extend([
        (
            "v6 (Sortable Timestamp + Node)",
            match node_id {
                Some(node) => Uuid::new_v6(ts, node).to_string(),
                None => invalid_node,
            },
        ),
        ("v7 (Unix Timestamp + Random)", Uuid::new_v7(ts).to_string()),
        ("v8 (Custom)", Uuid::new_v8(rand_bytes()).to_string()),
    ]);

    uuids
}

fn default_node_id() -> String {
    mac_address::get_mac_address()
        .ok()
        .flatten()
        .map(|mac| hex(&mac.bytes()))
        .unwrap_or_default()
}

fn parse_node_id(input: &str) -> Option<[u8; 6]> {
    let clean: String = input
        .chars()
        .filter(|c| !c.is_ascii_whitespace() && *c != ':' && *c != '-')
        .collect();
    if clean.len() != 12 {
        return None;
    }
    let mut bytes = [0u8; 6];
    for (i, chunk) in clean.as_bytes().chunks(2).enumerate() {
        let s = std::str::from_utf8(chunk).ok()?;
        bytes[i] = u8::from_str_radix(s, 16).ok()?;
    }
    Some(bytes)
}

fn rand_bytes() -> [u8; 16] {
    *Uuid::new_v4().as_bytes()
}

fn parse_uuid(input: &str) -> ParseResult {
    let uuid = match Uuid::try_parse(input) {
        Ok(u) => u,
        Err(e) => {
            return ParseResult {
                data_fields: Vec::new(),
                metadata_fields: Vec::new(),
                error: Some(format!("Invalid UUID: {e}")),
            };
        }
    };

    let variant = match uuid.get_variant() {
        uuid::Variant::NCS => "Apollo NCS (variant 0)",
        uuid::Variant::RFC4122 => "RFC 4122/DCE 1.1 (variant 1)",
        uuid::Variant::Microsoft => "Microsoft COM/DCOM (variant 2)",
        uuid::Variant::Future => "Future (variant 3)",
        _ => unreachable!(),
    };
    let version_num = uuid.get_version_num();
    let version = match uuid.get_version() {
        Some(v) => format!("{v:?} (v{version_num})"),
        None => format!("Unknown ({version_num:x})"),
    };

    let bytes = uuid.as_bytes();
    let is_nil = uuid.is_nil();
    let is_max = uuid.is_max();
    let mut metadata_fields: Vec<(&'static str, String)> = Vec::new();
    if !is_nil && !is_max {
        metadata_fields.push(("Variant", variant.to_string()));
    }
    metadata_fields.push((
        "Version",
        if is_nil {
            "Nil".to_string()
        } else if is_max {
            "Max".to_string()
        } else {
            version
        },
    ));

    let data_fields: Vec<(&'static str, String)> = match uuid.get_version() {
        Some(uuid::Version::Mac) => {
            let mut f = Vec::new();
            if let Some(ts) = uuid.get_timestamp() {
                let (secs, nanos) = ts.to_unix();
                f.push(("Timestamp (Unix)", format!("{secs}.{nanos:09}")));
            }
            let clock_seq = ((bytes[8] & 0x3f) as u16) << 8 | bytes[9] as u16;
            f.push(("Clock Sequence", format!("{clock_seq:04x}")));
            if let Some(node) = uuid.get_node_id() {
                f.push(("Node ID", hex(&node)));
            }
            f
        }
        Some(uuid::Version::Md5) => {
            vec![("Hash (MD5, truncated)", extract_data_bits(bytes))]
        }
        Some(uuid::Version::Random) => {
            vec![("Random data", extract_data_bits(bytes))]
        }
        Some(uuid::Version::Sha1) => {
            vec![("Hash (SHA-1, truncated)", extract_data_bits(bytes))]
        }
        Some(uuid::Version::SortMac) => {
            let mut f = Vec::new();
            if let Some(ts) = uuid.get_timestamp() {
                let (secs, nanos) = ts.to_unix();
                f.push(("Timestamp (Unix)", format!("{secs}.{nanos:09}")));
            }
            let clock_seq = ((bytes[8] & 0x3f) as u16) << 8 | bytes[9] as u16;
            f.push(("Clock Sequence", format!("{clock_seq:04x}")));
            if let Some(node) = uuid.get_node_id() {
                f.push(("Node ID", hex(&node)));
            }
            f
        }
        Some(uuid::Version::SortRand) => {
            let mut f = Vec::new();
            if let Some(ts) = uuid.get_timestamp() {
                let (secs, nanos) = ts.to_unix();
                f.push(("Timestamp (Unix)", format!("{secs}.{nanos:09}")));
            }
            f.push(("Random data", extract_rand_62(bytes)));
            f
        }
        Some(uuid::Version::Custom) => {
            vec![("Custom data", extract_data_bits(bytes))]
        }
        _ => {
            vec![]
        }
    };

    ParseResult {
        metadata_fields,
        data_fields,
        error: None,
    }
}
