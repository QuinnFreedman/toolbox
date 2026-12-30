mod screenshot;
mod update;
mod view;

use crate::page::{PageMeta, PageMode};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    Scan,
    Create,
}

impl PageMode for Mode {
    fn title(&self) -> &'static str {
        match self {
            Mode::Scan => "Scan",
            Mode::Create => "Create",
        }
    }
    fn keywords(&self) -> &'static [&'static str] {
        match self {
            Mode::Scan => &["scan", "read", "decode", "screenshot", "barcode"],
            Mode::Create => &["create", "generate", "encode"],
        }
    }
}

pub fn meta() -> PageMeta<Mode> {
    PageMeta {
        title: "QR Code",
        keywords: &["qr", "barcode", "scan", "create", "encode", "decode"],
        modes: &[Mode::Scan, Mode::Create],
    }
}

pub(crate) struct DecodedSymbol {
    pub symbol_type: String,
    pub data: String,
    pub link: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ScannedResult {
    pub(crate) image_bytes: Vec<u8>,
    pub(crate) symbol: Option<ScannedSymbol>,
}

#[derive(Debug, Clone)]
pub struct ScannedSymbol {
    pub(crate) symbol_type: String,
    pub(crate) data: String,
}

pub(crate) enum ScanState {
    Empty {
        hovering: bool,
    },
    Capturing,
    Scanning,
    Scanned {
        image_handle: iced::widget::image::Handle,
        symbol: Option<DecodedSymbol>,
    },
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum EncodableFormat {
    QrCode,
    Aztec,
    Code128,
    Code39,
    Code93,
    Codabar,
    DataMatrix,
    Ean8,
    Ean13,
    Itf,
    Pdf417,
    Telepen,
    UpcA,
    UpcE,
}

impl EncodableFormat {
    pub fn is_2d(self) -> bool {
        matches!(
            self,
            Self::QrCode | Self::Aztec | Self::DataMatrix | Self::Pdf417
        )
    }

    pub const ALL: &[EncodableFormat] = &[
        Self::QrCode,
        Self::Aztec,
        Self::Code128,
        Self::Code39,
        Self::Code93,
        Self::Codabar,
        Self::DataMatrix,
        Self::Ean8,
        Self::Ean13,
        Self::Itf,
        Self::Pdf417,
        Self::Telepen,
        Self::UpcA,
        Self::UpcE,
    ];

    pub fn to_rxing(self) -> rxing::BarcodeFormat {
        match self {
            Self::QrCode => rxing::BarcodeFormat::QR_CODE,
            Self::Aztec => rxing::BarcodeFormat::AZTEC,
            Self::Code128 => rxing::BarcodeFormat::CODE_128,
            Self::Code39 => rxing::BarcodeFormat::CODE_39,
            Self::Code93 => rxing::BarcodeFormat::CODE_93,
            Self::Codabar => rxing::BarcodeFormat::CODABAR,
            Self::DataMatrix => rxing::BarcodeFormat::DATA_MATRIX,
            Self::Ean8 => rxing::BarcodeFormat::EAN_8,
            Self::Ean13 => rxing::BarcodeFormat::EAN_13,
            Self::Itf => rxing::BarcodeFormat::ITF,
            Self::Pdf417 => rxing::BarcodeFormat::PDF_417,
            Self::Telepen => rxing::BarcodeFormat::TELEPEN,
            Self::UpcA => rxing::BarcodeFormat::UPC_A,
            Self::UpcE => rxing::BarcodeFormat::UPC_E,
        }
    }
}

impl std::fmt::Display for EncodableFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::QrCode => "QR Code",
            Self::Aztec => "Aztec",
            Self::Code128 => "Code 128",
            Self::Code39 => "Code 39",
            Self::Code93 => "Code 93",
            Self::Codabar => "Codabar",
            Self::DataMatrix => "Data Matrix",
            Self::Ean8 => "EAN-8",
            Self::Ean13 => "EAN-13",
            Self::Itf => "ITF",
            Self::Pdf417 => "PDF 417",
            Self::Telepen => "Telepen",
            Self::UpcA => "UPC-A",
            Self::UpcE => "UPC-E",
        })
    }
}

// --- Shared option enums ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarginOption {
    Auto,
    Value(u8),
}
impl MarginOption {
    pub const ALL: &[Self] = &[
        Self::Auto,
        Self::Value(0),
        Self::Value(1),
        Self::Value(2),
        Self::Value(3),
        Self::Value(4),
        Self::Value(5),
        Self::Value(6),
        Self::Value(7),
        Self::Value(8),
        Self::Value(9),
        Self::Value(10),
        Self::Value(11),
        Self::Value(12),
        Self::Value(13),
        Self::Value(14),
        Self::Value(15),
        Self::Value(16),
    ];
}
impl std::fmt::Display for MarginOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Auto => f.write_str("Auto"),
            Self::Value(v) => write!(f, "{v}"),
        }
    }
}

// --- Format-specific option enums ---

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AztecLayers {
    Auto,
    Layer(i8),
}
impl AztecLayers {
    pub const ALL: &[Self] = &[
        Self::Auto,
        Self::Layer(-4),
        Self::Layer(-3),
        Self::Layer(-2),
        Self::Layer(-1),
        Self::Layer(1),
        Self::Layer(2),
        Self::Layer(3),
        Self::Layer(4),
        Self::Layer(5),
        Self::Layer(6),
        Self::Layer(7),
        Self::Layer(8),
        Self::Layer(9),
        Self::Layer(10),
        Self::Layer(11),
        Self::Layer(12),
        Self::Layer(13),
        Self::Layer(14),
        Self::Layer(15),
        Self::Layer(16),
        Self::Layer(17),
        Self::Layer(18),
        Self::Layer(19),
        Self::Layer(20),
        Self::Layer(21),
        Self::Layer(22),
        Self::Layer(23),
        Self::Layer(24),
        Self::Layer(25),
        Self::Layer(26),
        Self::Layer(27),
        Self::Layer(28),
        Self::Layer(29),
        Self::Layer(30),
        Self::Layer(31),
        Self::Layer(32),
    ];
}
impl std::fmt::Display for AztecLayers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Auto => f.write_str("Auto"),
            Self::Layer(v) if *v < 0 => write!(f, "{v} (compact)"),
            Self::Layer(v) => write!(f, "{v}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QrVersion {
    Auto,
    Version(u8),
}
impl QrVersion {
    pub const ALL: &[Self] = &[
        Self::Auto,
        Self::Version(1),
        Self::Version(2),
        Self::Version(3),
        Self::Version(4),
        Self::Version(5),
        Self::Version(6),
        Self::Version(7),
        Self::Version(8),
        Self::Version(9),
        Self::Version(10),
        Self::Version(11),
        Self::Version(12),
        Self::Version(13),
        Self::Version(14),
        Self::Version(15),
        Self::Version(16),
        Self::Version(17),
        Self::Version(18),
        Self::Version(19),
        Self::Version(20),
        Self::Version(21),
        Self::Version(22),
        Self::Version(23),
        Self::Version(24),
        Self::Version(25),
        Self::Version(26),
        Self::Version(27),
        Self::Version(28),
        Self::Version(29),
        Self::Version(30),
        Self::Version(31),
        Self::Version(32),
        Self::Version(33),
        Self::Version(34),
        Self::Version(35),
        Self::Version(36),
        Self::Version(37),
        Self::Version(38),
        Self::Version(39),
        Self::Version(40),
    ];
}
impl std::fmt::Display for QrVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Auto => f.write_str("Auto"),
            Self::Version(v) => write!(f, "{v}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum QrEcLevel {
    Low,
    Medium,
    Quartile,
    High,
}
impl QrEcLevel {
    pub const ALL: &[Self] = &[Self::Low, Self::Medium, Self::Quartile, Self::High];
    pub fn hint_value(self) -> &'static str {
        match self {
            Self::Low => "L",
            Self::Medium => "M",
            Self::Quartile => "Q",
            Self::High => "H",
        }
    }
}
impl std::fmt::Display for QrEcLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Low => "Low (L) ~7%",
            Self::Medium => "Medium (M) ~15%",
            Self::Quartile => "Quartile (Q) ~25%",
            Self::High => "High (H) ~30%",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DataMatrixShape {
    Auto,
    ForceSquare,
    ForceRectangle,
}
impl DataMatrixShape {
    pub const ALL: &[Self] = &[Self::Auto, Self::ForceSquare, Self::ForceRectangle];
}
impl std::fmt::Display for DataMatrixShape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Auto => "Auto",
            Self::ForceSquare => "Force Square",
            Self::ForceRectangle => "Force Rectangle",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Pdf417Compaction {
    Auto,
    Text,
    Byte,
    Numeric,
}
impl Pdf417Compaction {
    pub const ALL: &[Self] = &[Self::Auto, Self::Text, Self::Byte, Self::Numeric];
    pub fn hint_value(self) -> &'static str {
        match self {
            Self::Auto => "0",
            Self::Text => "1",
            Self::Byte => "2",
            Self::Numeric => "3",
        }
    }
}
impl std::fmt::Display for Pdf417Compaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Auto => "Auto",
            Self::Text => "Text",
            Self::Byte => "Byte",
            Self::Numeric => "Numeric",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Code128CodeSet {
    Auto,
    A,
    B,
    C,
}
impl Code128CodeSet {
    pub const ALL: &[Self] = &[Self::Auto, Self::A, Self::B, Self::C];
}
impl std::fmt::Display for Code128CodeSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Auto => "Auto",
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
        })
    }
}

// --- Format options struct ---

#[derive(Debug, Clone)]
pub(crate) struct FormatOptions {
    // Universal
    pub margin: MarginOption,

    // QR Code
    pub qr_ec_level: QrEcLevel,
    pub qr_version: QrVersion,
    pub qr_compact: bool,

    // Aztec
    pub aztec_ec_percent: String,
    pub aztec_layers: AztecLayers,

    // Data Matrix
    pub data_matrix_shape: DataMatrixShape,
    pub data_matrix_compact: bool,
    pub data_matrix_force_c40: bool,

    // PDF 417
    pub pdf417_ec_level: String,
    pub pdf417_compact: bool,
    pub pdf417_compaction: Pdf417Compaction,
    pub pdf417_auto_eci: bool,
    pub pdf417_min_cols: String,
    pub pdf417_max_cols: String,
    pub pdf417_min_rows: String,
    pub pdf417_max_rows: String,

    // Code 128
    pub code128_code_set: Code128CodeSet,
    pub code128_compact: bool,

    // Telepen
    pub telepen_as_numeric: bool,
}

impl Default for FormatOptions {
    fn default() -> Self {
        Self {
            margin: MarginOption::Auto,
            qr_ec_level: QrEcLevel::Medium,
            qr_version: QrVersion::Auto,
            qr_compact: false,
            aztec_ec_percent: String::new(),
            aztec_layers: AztecLayers::Auto,
            data_matrix_shape: DataMatrixShape::Auto,
            data_matrix_compact: false,
            data_matrix_force_c40: false,
            pdf417_ec_level: String::new(),
            pdf417_compact: false,
            pdf417_compaction: Pdf417Compaction::Auto,
            pdf417_auto_eci: false,
            pdf417_min_cols: String::new(),
            pdf417_max_cols: String::new(),
            pdf417_min_rows: String::new(),
            pdf417_max_rows: String::new(),
            code128_code_set: Code128CodeSet::Auto,
            code128_compact: false,
            telepen_as_numeric: false,
        }
    }
}

/// Individual option change, used by the single `FormatOptionChanged` message.
#[derive(Debug, Clone)]
pub(crate) enum OptionChange {
    Margin(MarginOption),
    QrEcLevel(QrEcLevel),
    QrVersion(QrVersion),
    QrCompact(bool),
    AztecEcPercent(String),
    AztecLayers(AztecLayers),
    DataMatrixShape(DataMatrixShape),
    DataMatrixCompact(bool),
    DataMatrixForceC40(bool),
    Pdf417EcLevel(String),
    Pdf417Compact(bool),
    Pdf417Compaction(Pdf417Compaction),
    Pdf417AutoEci(bool),
    Pdf417MinCols(String),
    Pdf417MaxCols(String),
    Pdf417MinRows(String),
    Pdf417MaxRows(String),
    Code128CodeSet(Code128CodeSet),
    Code128Compact(bool),
    TelepenAsNumeric(bool),
}

pub(crate) struct CreateState {
    pub input: String,
    pub format: EncodableFormat,
    pub options: FormatOptions,
    pub export_width: String,
    pub export_height: String,
    pub data_url: String,
    pub image_handle: Option<iced::widget::image::Handle>,
    pub error: Option<String>,
}

impl Default for CreateState {
    fn default() -> Self {
        Self {
            input: String::new(),
            format: EncodableFormat::QrCode,
            options: FormatOptions::default(),
            export_width: "600".to_string(),
            export_height: "600".to_string(),
            data_url: String::new(),
            image_handle: None,
            error: None,
        }
    }
}

pub(crate) enum PageState {
    Scan {
        tool_warning: Option<String>,
        scan: ScanState,
    },
    Create(CreateState),
}

pub struct QrCode {
    pub(crate) state: PageState,
}

impl QrCode {
    pub fn new(mode: &Mode) -> Self {
        Self {
            state: match mode {
                Mode::Scan => PageState::Scan {
                    tool_warning: screenshot::detect_tool_warning(),
                    scan: ScanState::Empty { hovering: false },
                },
                Mode::Create => PageState::Create(CreateState::default()),
            },
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    SwitchMode(Mode),
    // Scan messages
    CaptureScreenshot,
    ImageLoaded(Result<Vec<u8>, String>),
    ImageScanned(Result<ScannedResult, String>),
    FileDropped(PathBuf),
    FileHovered,
    FilesHoveredLeft,
    CopyData,
    OpenLink(String),
    // Create messages
    CreateInputChanged(String),
    CreateFormatChanged(EncodableFormat),
    FormatOptionChanged(OptionChange),
    ExportWidthChanged(String),
    ExportHeightChanged(String),
    CopyDataUrl,
    ExportPng,
    ExportSvg,
    ExportSaved(#[allow(dead_code)] Result<(), String>),
}
