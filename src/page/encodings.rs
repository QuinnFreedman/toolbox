use crate::page::{PageMeta, PageMode};
use base64::prelude::*;
use iced::widget::text::Wrapping;
use iced::widget::{column, pick_list, text_editor};
use iced::{Element, Fill, Font, Theme};
use std::fmt;

#[derive(Debug, Clone)]
pub enum Mode {
    Base64Encode,
    Base64Decode,
    HexEncode,
    HexDecode,
}

impl PageMode for Mode {
    fn title(&self) -> &'static str {
        match self {
            Mode::Base64Encode => "Base64 Encode",
            Mode::Base64Decode => "Base64 Decode",
            Mode::HexEncode => "Hex Encode",
            Mode::HexDecode => "Hex Decode",
        }
    }
    fn keywords(&self) -> &'static [&'static str] {
        match self {
            Mode::Base64Encode => &["encode", "base64", "b64"],
            Mode::Base64Decode => &["decode", "base64", "b64"],
            Mode::HexEncode => &["encode", "hex", "hexadecimal"],
            Mode::HexDecode => &["decode", "hex", "hexadecimal"],
        }
    }
}

pub fn meta() -> PageMeta<Mode> {
    PageMeta {
        title: "Encodings",
        keywords: &["encode", "decode", "base64", "b64", "hex", "hexadecimal"],
        modes: &[
            Mode::Base64Encode,
            Mode::Base64Decode,
            Mode::HexEncode,
            Mode::HexDecode,
        ],
    }
}

pub struct Encodings {
    input_encoding: Encoding,
    output_encoding: Encoding,
    input: text_editor::Content,
    output: text_editor::Content,
    has_error: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Base64Standard,
    Base64Url,
    Binary,
    Hex,
    Utf8,
    Utf16Be,
    Utf16Le,
    Utf32Be,
    Utf32Le,
    Ucs2Be,
    Ucs2Le,
    Windows1252,
    Cp437,
    Decimal,
    Utf8Octal,
}

const INPUT_ENCODINGS: &[Encoding] = &[
    Encoding::Base64Standard,
    Encoding::Base64Url,
    Encoding::Hex,
    Encoding::Binary,
    Encoding::Utf8,
    Encoding::Utf16Be,
    Encoding::Utf16Le,
    Encoding::Utf32Be,
    Encoding::Utf32Le,
    Encoding::Ucs2Be,
    Encoding::Ucs2Le,
    Encoding::Windows1252,
    Encoding::Cp437,
];

const OUTPUT_ENCODINGS: &[Encoding] = &[
    Encoding::Base64Standard,
    Encoding::Base64Url,
    Encoding::Hex,
    Encoding::Decimal,
    Encoding::Binary,
    Encoding::Utf8,
    Encoding::Utf16Be,
    Encoding::Utf16Le,
    Encoding::Utf32Be,
    Encoding::Utf32Le,
    Encoding::Ucs2Be,
    Encoding::Ucs2Le,
    Encoding::Windows1252,
    Encoding::Cp437,
    Encoding::Utf8Octal,
];

impl fmt::Display for Encoding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Encoding::Base64Standard => write!(f, "Base 64"),
            Encoding::Base64Url => write!(f, "Base 64 (URL-safe)"),
            Encoding::Binary => write!(f, "Binary"),
            Encoding::Hex => write!(f, "Hexadecimal"),
            Encoding::Utf8 => write!(f, "UTF-8"),
            Encoding::Utf16Be => write!(f, "UTF-16 BE"),
            Encoding::Utf16Le => write!(f, "UTF-16 LE"),
            Encoding::Utf32Be => write!(f, "UTF-32 BE"),
            Encoding::Utf32Le => write!(f, "UTF-32 LE"),
            Encoding::Ucs2Be => write!(f, "UCS-2 BE"),
            Encoding::Ucs2Le => write!(f, "UCS-2 LE"),
            Encoding::Windows1252 => write!(f, "Windows-1252 / Latin-1"),
            Encoding::Cp437 => write!(f, "CP437 / DOS Latin"),
            Encoding::Decimal => write!(f, "Decimal Bytes"),
            Encoding::Utf8Octal => write!(f, "UTF-8 Octal Codepoints"),
        }
    }
}

fn to_buffer(text: &str, encoding: Encoding) -> Result<Box<[u8]>, String> {
    match encoding {
        Encoding::Base64Standard => BASE64_STANDARD
            .decode(text.trim())
            .map(|v| v.into_boxed_slice())
            .map_err(|e| format!("Invalid Base64: {e}")),
        Encoding::Base64Url => BASE64_URL_SAFE_NO_PAD
            .decode(text.trim())
            .map(|v| v.into_boxed_slice())
            .map_err(|e| format!("Invalid Base64 URL: {e}")),
        Encoding::Binary => {
            let bits: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            if bits.len() % 8 != 0 {
                return Err(format!(
                    "Binary must be a multiple of 8 bits (got {})",
                    bits.len()
                ));
            }
            bits.as_bytes()
                .chunks(8)
                .map(|chunk| {
                    let s = std::str::from_utf8(chunk).unwrap();
                    u8::from_str_radix(s, 2).map_err(|e| format!("Invalid binary: {e}"))
                })
                .collect::<Result<Vec<u8>, _>>()
                .map(|v| v.into_boxed_slice())
        }
        Encoding::Hex => {
            let hex: String = text.chars().filter(|c| !c.is_whitespace()).collect();
            if hex.len() % 2 == 1 {
                return Err(String::from("Hex must be even length"));
            }
            (0..hex.len())
                .step_by(2)
                .map(|i| {
                    u8::from_str_radix(&hex[i..i + 2], 16).map_err(|e| format!("Invalid hex: {e}"))
                })
                .collect::<Result<Vec<u8>, _>>()
                .map(|v| v.into_boxed_slice())
        }
        Encoding::Utf8 => Ok(text.as_bytes().into()),
        Encoding::Utf16Be => Ok(text
            .encode_utf16()
            .flat_map(|u| u.to_be_bytes())
            .collect::<Vec<u8>>()
            .into_boxed_slice()),
        Encoding::Utf16Le => Ok(text
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect::<Vec<u8>>()
            .into_boxed_slice()),
        Encoding::Utf32Be => Ok(text
            .chars()
            .flat_map(|c| (c as u32).to_be_bytes())
            .collect::<Vec<u8>>()
            .into_boxed_slice()),
        Encoding::Utf32Le => Ok(text
            .chars()
            .flat_map(|c| (c as u32).to_le_bytes())
            .collect::<Vec<u8>>()
            .into_boxed_slice()),
        Encoding::Ucs2Be | Encoding::Ucs2Le => {
            let be = matches!(encoding, Encoding::Ucs2Be);
            text.chars()
                .map(|c| {
                    let cp = c as u32;
                    if cp > 0xFFFF {
                        Err(format!(
                            "Character {c:?} (U+{cp:04X}) outside BMP, not representable in UCS-2"
                        ))
                    } else {
                        Ok(cp as u16)
                    }
                })
                .collect::<Result<Vec<u16>, _>>()
                .map(|units| {
                    units
                        .iter()
                        .flat_map(|u| if be { u.to_be_bytes() } else { u.to_le_bytes() })
                        .collect::<Vec<u8>>()
                        .into_boxed_slice()
                })
        }
        Encoding::Windows1252 => text
            .chars()
            .map(|c| {
                char_to_windows1252(c)
                    .ok_or_else(|| format!("Character {c:?} not representable in Windows-1252"))
            })
            .collect::<Result<Vec<u8>, _>>()
            .map(|v| v.into_boxed_slice()),
        Encoding::Cp437 => text
            .chars()
            .map(|c| {
                char_to_cp437(c)
                    .ok_or_else(|| format!("Character {c:?} not representable in CP437"))
            })
            .collect::<Result<Vec<u8>, _>>()
            .map(|v| v.into_boxed_slice()),
        Encoding::Decimal => Err(String::from("Decimal Bytes is output-only")),
        Encoding::Utf8Octal => Err(String::from("UTF-8 Octal Codepoints is output-only")),
    }
}

fn from_buffer(buffer: &[u8], encoding: Encoding) -> String {
    match encoding {
        Encoding::Base64Standard => BASE64_STANDARD.encode(buffer),
        Encoding::Base64Url => BASE64_URL_SAFE_NO_PAD.encode(buffer),
        Encoding::Binary => buffer
            .iter()
            .map(|b| format!("{b:08b}"))
            .collect::<Vec<_>>()
            .join(" "),
        Encoding::Hex => buffer
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<Vec<_>>()
            .join(" "),
        Encoding::Utf8 => String::from_utf8_lossy(buffer).into_owned(),
        Encoding::Utf16Be => {
            if buffer.len() % 2 != 0 {
                return "Error: odd number of bytes for UTF-16".to_string();
            }
            let units: Vec<u16> = buffer
                .chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        Encoding::Utf16Le => {
            if buffer.len() % 2 != 0 {
                return "Error: odd number of bytes for UTF-16".to_string();
            }
            let units: Vec<u16> = buffer
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        Encoding::Utf32Be => {
            if buffer.len() % 4 != 0 {
                return "Error: byte count not a multiple of 4 for UTF-32".to_string();
            }
            buffer
                .chunks_exact(4)
                .map(|c| {
                    let code = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
                    char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER)
                })
                .collect()
        }
        Encoding::Utf32Le => {
            if buffer.len() % 4 != 0 {
                return "Error: byte count not a multiple of 4 for UTF-32".to_string();
            }
            buffer
                .chunks_exact(4)
                .map(|c| {
                    let code = u32::from_le_bytes([c[0], c[1], c[2], c[3]]);
                    char::from_u32(code).unwrap_or(char::REPLACEMENT_CHARACTER)
                })
                .collect()
        }
        Encoding::Ucs2Be | Encoding::Ucs2Le => {
            if buffer.len() % 2 != 0 {
                return "Error: odd number of bytes for UCS-2".to_string();
            }
            let be = matches!(encoding, Encoding::Ucs2Be);
            buffer
                .chunks_exact(2)
                .map(|c| {
                    let unit = if be {
                        u16::from_be_bytes([c[0], c[1]])
                    } else {
                        u16::from_le_bytes([c[0], c[1]])
                    };
                    // UCS-2: surrogates (0xD800–0xDFFF) are invalid
                    if (0xD800..=0xDFFF).contains(&unit) {
                        char::REPLACEMENT_CHARACTER
                    } else {
                        char::from_u32(unit as u32).unwrap_or(char::REPLACEMENT_CHARACTER)
                    }
                })
                .collect()
        }
        Encoding::Windows1252 => buffer.iter().map(|&b| windows1252_to_char(b)).collect(),
        Encoding::Cp437 => buffer.iter().map(|&b| cp437_to_char(b)).collect(),
        Encoding::Decimal => buffer
            .iter()
            .map(|b| b.to_string())
            .collect::<Vec<_>>()
            .join(" "),
        Encoding::Utf8Octal => {
            let s = String::from_utf8_lossy(buffer);
            s.chars()
                .map(|c| format!("\\{:o}", c as u32))
                .collect::<String>()
        }
    }
}

/// Windows-1252 bytes 0x80–0x9F mapped to Unicode code points.
/// All other bytes map directly to their Unicode code point.
const WINDOWS1252_80_9F: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

fn windows1252_to_char(b: u8) -> char {
    if (0x80..=0x9F).contains(&b) {
        WINDOWS1252_80_9F[(b - 0x80) as usize]
    } else {
        b as char
    }
}

/// Full CP437 to Unicode mapping for all 256 byte values.
const CP437_TABLE: [char; 256] = [
    // 0x00–0x0F
    '\0', '\u{263A}', '\u{263B}', '\u{2665}', '\u{2666}', '\u{2663}', '\u{2660}', '\u{2022}',
    '\u{25D8}', '\u{25CB}', '\u{25D9}', '\u{2642}', '\u{2640}', '\u{266A}', '\u{266B}', '\u{263C}',
    // 0x10–0x1F
    '\u{25BA}', '\u{25C4}', '\u{2195}', '\u{203C}', '\u{00B6}', '\u{00A7}', '\u{25AC}', '\u{21A8}',
    '\u{2191}', '\u{2193}', '\u{2192}', '\u{2190}', '\u{221F}', '\u{2194}', '\u{25B2}', '\u{25BC}',
    // 0x20–0x7E: standard ASCII
    ' ', '!', '"', '#', '$', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/', '0', '1', '2',
    '3', '4', '5', '6', '7', '8', '9', ':', ';', '<', '=', '>', '?', '@', 'A', 'B', 'C', 'D', 'E',
    'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X',
    'Y', 'Z', '[', '\\', ']', '^', '_', '`', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k',
    'l', 'm', 'n', 'o', 'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', '{', '|', '}', '~',
    '\u{2302}', // 0x80–0x8F
    '\u{00C7}', '\u{00FC}', '\u{00E9}', '\u{00E2}', '\u{00E4}', '\u{00E0}', '\u{00E5}', '\u{00E7}',
    '\u{00EA}', '\u{00EB}', '\u{00E8}', '\u{00EF}', '\u{00EE}', '\u{00EC}', '\u{00C4}', '\u{00C5}',
    // 0x90–0x9F
    '\u{00C9}', '\u{00E6}', '\u{00C6}', '\u{00F4}', '\u{00F6}', '\u{00F2}', '\u{00FB}', '\u{00F9}',
    '\u{00FF}', '\u{00D6}', '\u{00DC}', '\u{00A2}', '\u{00A3}', '\u{00A5}', '\u{20A7}', '\u{0192}',
    // 0xA0–0xAF
    '\u{00E1}', '\u{00ED}', '\u{00F3}', '\u{00FA}', '\u{00F1}', '\u{00D1}', '\u{00AA}', '\u{00BA}',
    '\u{00BF}', '\u{2310}', '\u{00AC}', '\u{00BD}', '\u{00BC}', '\u{00A1}', '\u{00AB}', '\u{00BB}',
    // 0xB0–0xBF
    '\u{2591}', '\u{2592}', '\u{2593}', '\u{2502}', '\u{2524}', '\u{2561}', '\u{2562}', '\u{2556}',
    '\u{2555}', '\u{2563}', '\u{2551}', '\u{2557}', '\u{255D}', '\u{255C}', '\u{255B}', '\u{2510}',
    // 0xC0–0xCF
    '\u{2514}', '\u{2534}', '\u{252C}', '\u{251C}', '\u{2500}', '\u{253C}', '\u{255E}', '\u{255F}',
    '\u{255A}', '\u{2554}', '\u{2569}', '\u{2566}', '\u{2560}', '\u{2550}', '\u{256C}', '\u{2567}',
    // 0xD0–0xDF
    '\u{2568}', '\u{2564}', '\u{2565}', '\u{2559}', '\u{2558}', '\u{2552}', '\u{2553}', '\u{256B}',
    '\u{256A}', '\u{2518}', '\u{250C}', '\u{2588}', '\u{2584}', '\u{258C}', '\u{2590}', '\u{2580}',
    // 0xE0–0xEF
    '\u{03B1}', '\u{00DF}', '\u{0393}', '\u{03C0}', '\u{03A3}', '\u{03C3}', '\u{00B5}', '\u{03C4}',
    '\u{03A6}', '\u{0398}', '\u{03A9}', '\u{03B4}', '\u{221E}', '\u{03C6}', '\u{03B5}', '\u{2229}',
    // 0xF0–0xFF
    '\u{2261}', '\u{00B1}', '\u{2265}', '\u{2264}', '\u{2320}', '\u{2321}', '\u{00F7}', '\u{2248}',
    '\u{00B0}', '\u{2219}', '\u{00B7}', '\u{221A}', '\u{207F}', '\u{00B2}', '\u{25A0}', '\u{00A0}',
];

fn cp437_to_char(b: u8) -> char {
    CP437_TABLE[b as usize]
}

fn char_to_cp437(c: char) -> Option<u8> {
    CP437_TABLE.iter().position(|&ch| ch == c).map(|i| i as u8)
}

fn char_to_windows1252(c: char) -> Option<u8> {
    let cp = c as u32;
    // Direct mapping for 0x00–0x7F and 0xA0–0xFF
    if cp < 0x80 || (0xA0..=0xFF).contains(&cp) {
        return Some(cp as u8);
    }
    // Reverse lookup in the 0x80–0x9F table
    WINDOWS1252_80_9F
        .iter()
        .position(|&ch| ch == c)
        .map(|i| (i + 0x80) as u8)
}

impl Encodings {
    pub fn new(mode: &Mode) -> Self {
        let (input, output) = match mode {
            Mode::Base64Encode => (Encoding::Utf8, Encoding::Base64Standard),
            Mode::Base64Decode => (Encoding::Base64Standard, Encoding::Utf8),
            Mode::HexEncode => (Encoding::Utf8, Encoding::Hex),
            Mode::HexDecode => (Encoding::Hex, Encoding::Utf8),
        };
        Self {
            input_encoding: input,
            output_encoding: output,
            input: text_editor::Content::new(),
            output: text_editor::Content::new(),
            has_error: false,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    InputEdit(text_editor::Action),
    OutputAction(text_editor::Action),
    InputEncodingChanged(Encoding),
    OutputEncodingChanged(Encoding),
}

impl Encodings {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::InputEdit(action) => {
                let is_edit = action.is_edit();
                self.input.perform(action);
                if is_edit {
                    self.recompute();
                }
            }
            Message::OutputAction(action) => {
                if !action.is_edit() {
                    self.output.perform(action);
                }
            }
            Message::InputEncodingChanged(enc) => {
                self.input_encoding = enc;
                self.recompute();
            }
            Message::OutputEncodingChanged(enc) => {
                self.output_encoding = enc;
                self.recompute();
            }
        }
    }

    pub fn view(&self) -> Element<Message> {
        column![
            pick_list(
                INPUT_ENCODINGS,
                Some(self.input_encoding),
                Message::InputEncodingChanged,
            ),
            text_editor(&self.input)
                .placeholder(format!("Paste {} text to convert", self.input_encoding))
                .font(Font::MONOSPACE)
                .wrapping(Wrapping::WordOrGlyph)
                .on_action(Message::InputEdit)
                .height(Fill),
            pick_list(
                OUTPUT_ENCODINGS,
                Some(self.output_encoding),
                Message::OutputEncodingChanged,
            ),
            {
                let has_error = self.has_error;
                let mut editor = text_editor(&self.output)
                    .font(Font::MONOSPACE)
                    .wrapping(Wrapping::WordOrGlyph)
                    .on_action(Message::OutputAction)
                    .height(Fill);
                if has_error {
                    editor = editor.style(|theme: &Theme, status| {
                        let mut style = text_editor::default(theme, status);
                        style.value = theme.extended_palette().danger.base.color;
                        style
                    });
                }
                editor
            },
        ]
        .spacing(4)
        .padding(8)
        .height(Fill)
        .into()
    }

    fn recompute(&mut self) {
        let input = self.input.text();
        let result = match to_buffer(input.as_str(), self.input_encoding) {
            Ok(buf) => {
                self.has_error = false;
                from_buffer(&buf, self.output_encoding)
            }
            Err(e) => {
                self.has_error = true;
                e
            }
        };
        self.output = text_editor::Content::with_text(&result);
    }
}
