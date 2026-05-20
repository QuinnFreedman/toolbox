use super::screenshot::take_screenshot;
use super::{
    Code128CodeSet, CreateState, DataMatrixShape, DecodedSymbol, EncodableFormat, FormatOptions,
    Message, OptionChange, PageState, QrCode, ScannedResult, ScannedSymbol, ScanState,
};
use base64::prelude::BASE64_STANDARD;
use base64::Engine;

impl QrCode {
    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::SwitchMode(_) => iced::Task::none(),

            // --- Scan messages ---
            Message::CaptureScreenshot => {
                if let PageState::Scan { scan, .. } = &mut self.state {
                    *scan = ScanState::Capturing;
                }
                iced::Task::future(async { Message::ImageLoaded(take_screenshot().await) })
            }
            Message::ImageLoaded(result) => {
                let PageState::Scan { scan, .. } = &mut self.state else {
                    return iced::Task::none();
                };
                match result {
                    Ok(bytes) => {
                        *scan = ScanState::Scanning;
                        iced::Task::future(async move {
                            Message::ImageScanned(process_image(bytes))
                        })
                    }
                    Err(e) => {
                        *scan = ScanState::Error(e);
                        iced::Task::none()
                    }
                }
            }
            Message::ImageScanned(result) => {
                let PageState::Scan { scan, .. } = &mut self.state else {
                    return iced::Task::none();
                };
                match result {
                    Ok(scanned) => {
                        let handle =
                            iced::widget::image::Handle::from_bytes(scanned.image_bytes);
                        let symbol = scanned.symbol.map(|s| {
                            let link = if s.data.starts_with("http://")
                                || s.data.starts_with("https://")
                            {
                                Some(s.data.clone())
                            } else {
                                None
                            };
                            DecodedSymbol {
                                symbol_type: s.symbol_type,
                                data: s.data,
                                link,
                            }
                        });
                        *scan = ScanState::Scanned {
                            image_handle: handle,
                            symbol,
                        };
                    }
                    Err(e) => *scan = ScanState::Error(e),
                }
                iced::Task::none()
            }
            Message::FileDropped(path) => {
                let PageState::Scan { scan, .. } = &mut self.state else {
                    return iced::Task::none();
                };
                match std::fs::read(&path) {
                    Ok(bytes) => {
                        *scan = ScanState::Scanning;
                        iced::Task::future(async move {
                            Message::ImageScanned(process_image(bytes))
                        })
                    }
                    Err(e) => {
                        *scan = ScanState::Error(format!("Failed to read file: {e}"));
                        iced::Task::none()
                    }
                }
            }
            Message::FileHovered => {
                if let PageState::Scan {
                    scan: ScanState::Empty { hovering },
                    ..
                } = &mut self.state
                {
                    *hovering = true;
                }
                iced::Task::none()
            }
            Message::FilesHoveredLeft => {
                if let PageState::Scan {
                    scan: ScanState::Empty { hovering },
                    ..
                } = &mut self.state
                {
                    *hovering = false;
                }
                iced::Task::none()
            }
            Message::OpenLink(url) => {
                let _ = open::that(&url);
                iced::Task::none()
            }
            Message::CopyData => {
                if let PageState::Scan {
                    scan:
                        ScanState::Scanned {
                            symbol: Some(sym), ..
                        },
                    ..
                } = &self.state
                {
                    return iced::clipboard::write(sym.data.clone());
                }
                iced::Task::none()
            }

            // --- Create messages ---
            Message::CreateInputChanged(text) => {
                if let PageState::Create(create) = &mut self.state {
                    create.input = text;
                    regenerate_preview(create);
                }
                iced::Task::none()
            }
            Message::CreateFormatChanged(format) => {
                if let PageState::Create(create) = &mut self.state {
                    create.format = format;
                    regenerate_preview(create);
                }
                iced::Task::none()
            }
            Message::FormatOptionChanged(change) => {
                if let PageState::Create(create) = &mut self.state {
                    apply_option_change(&mut create.options, change);
                    regenerate_preview(create);
                }
                iced::Task::none()
            }
            Message::ExportWidthChanged(w) => {
                if let PageState::Create(create) = &mut self.state {
                    create.export_width = w;
                }
                iced::Task::none()
            }
            Message::ExportHeightChanged(h) => {
                if let PageState::Create(create) = &mut self.state {
                    create.export_height = h;
                }
                iced::Task::none()
            }
            Message::CopyDataUrl => {
                if let PageState::Create(create) = &self.state {
                    return iced::clipboard::write(create.data_url.clone());
                }
                iced::Task::none()
            }
            Message::ExportPng => {
                let PageState::Create(create) = &self.state else {
                    return iced::Task::none();
                };
                let input = create.input.trim().to_string();
                let format = create.format;
                let options = create.options.clone();
                let width: i32 = create.export_width.parse().unwrap_or(600);
                let height: i32 = create.export_height.parse().unwrap_or(600);
                iced::Task::future(async move {
                    let result = export_png(&input, format, &options, width, height);
                    match result {
                        Err(e) => Message::ExportSaved(Err(e)),
                        Ok(bytes) => {
                            let dialog = rfd::AsyncFileDialog::new()
                                .set_file_name("barcode.png")
                                .add_filter("PNG Image", &["png"]);
                            match dialog.save_file().await {
                                Some(handle) => match std::fs::write(handle.path(), &bytes) {
                                    Ok(()) => Message::ExportSaved(Ok(())),
                                    Err(e) => {
                                        Message::ExportSaved(Err(format!("Failed to write: {e}")))
                                    }
                                },
                                None => Message::ExportSaved(Ok(())),
                            }
                        }
                    }
                })
            }
            Message::ExportSvg => {
                let PageState::Create(create) = &self.state else {
                    return iced::Task::none();
                };
                let input = create.input.trim().to_string();
                let format = create.format;
                let options = create.options.clone();
                iced::Task::future(async move {
                    let result = export_svg(&input, format, &options);
                    match result {
                        Err(e) => Message::ExportSaved(Err(e)),
                        Ok(svg_str) => {
                            let dialog = rfd::AsyncFileDialog::new()
                                .set_file_name("barcode.svg")
                                .add_filter("SVG Image", &["svg"]);
                            match dialog.save_file().await {
                                Some(handle) => {
                                    match std::fs::write(handle.path(), svg_str.as_bytes()) {
                                        Ok(()) => Message::ExportSaved(Ok(())),
                                        Err(e) => Message::ExportSaved(Err(format!(
                                            "Failed to write: {e}"
                                        ))),
                                    }
                                }
                                None => Message::ExportSaved(Ok(())),
                            }
                        }
                    }
                })
            }
            Message::ExportSaved(_result) => iced::Task::none(),
        }
    }
}

fn apply_option_change(opts: &mut FormatOptions, change: OptionChange) {
    match change {
        OptionChange::Margin(v) => opts.margin = v,
        OptionChange::QrEcLevel(v) => opts.qr_ec_level = v,
        OptionChange::QrVersion(v) => opts.qr_version = v,
        OptionChange::QrCompact(v) => opts.qr_compact = v,
        OptionChange::AztecEcPercent(v) => opts.aztec_ec_percent = v,
        OptionChange::AztecLayers(v) => opts.aztec_layers = v,
        OptionChange::DataMatrixShape(v) => opts.data_matrix_shape = v,
        OptionChange::DataMatrixCompact(v) => opts.data_matrix_compact = v,
        OptionChange::DataMatrixForceC40(v) => opts.data_matrix_force_c40 = v,
        OptionChange::Pdf417EcLevel(v) => opts.pdf417_ec_level = v,
        OptionChange::Pdf417Compact(v) => opts.pdf417_compact = v,
        OptionChange::Pdf417Compaction(v) => opts.pdf417_compaction = v,
        OptionChange::Pdf417AutoEci(v) => opts.pdf417_auto_eci = v,
        OptionChange::Pdf417MinCols(v) => opts.pdf417_min_cols = v,
        OptionChange::Pdf417MaxCols(v) => opts.pdf417_max_cols = v,
        OptionChange::Pdf417MinRows(v) => opts.pdf417_min_rows = v,
        OptionChange::Pdf417MaxRows(v) => opts.pdf417_max_rows = v,
        OptionChange::Code128CodeSet(v) => opts.code128_code_set = v,
        OptionChange::Code128Compact(v) => opts.code128_compact = v,
        OptionChange::TelepenAsNumeric(v) => opts.telepen_as_numeric = v,
    }
}

fn build_hints(format: EncodableFormat, opts: &FormatOptions) -> rxing::EncodeHints {
    let mut hints = rxing::EncodeHints::default();

    // Universal
    if let super::MarginOption::Value(m) = opts.margin {
        hints.Margin = Some(m.to_string());
    }

    match format {
        EncodableFormat::QrCode => {
            hints.ErrorCorrection = Some(opts.qr_ec_level.hint_value().to_string());
            if let super::QrVersion::Version(v) = opts.qr_version {
                hints.QrVersion = Some(v.to_string());
            }
            if opts.qr_compact {
                hints.QrCompact = Some("true".to_string());
            }
        }
        EncodableFormat::Aztec => {
            if !opts.aztec_ec_percent.is_empty() {
                hints.ErrorCorrection = Some(opts.aztec_ec_percent.clone());
            }
            if let super::AztecLayers::Layer(v) = opts.aztec_layers {
                hints.AztecLayers = Some(v as i32);
            }
        }
        EncodableFormat::DataMatrix => {
            match opts.data_matrix_shape {
                DataMatrixShape::Auto => {}
                DataMatrixShape::ForceSquare => {
                    hints.DataMatrixShape =
                        Some(rxing::datamatrix::encoder::SymbolShapeHint::FORCE_SQUARE);
                }
                DataMatrixShape::ForceRectangle => {
                    hints.DataMatrixShape =
                        Some(rxing::datamatrix::encoder::SymbolShapeHint::FORCE_RECTANGLE);
                }
            }
            if opts.data_matrix_compact {
                hints.DataMatrixCompact = Some(true);
            }
            if opts.data_matrix_force_c40 {
                hints.ForceC40 = Some(true);
            }
        }
        EncodableFormat::Pdf417 => {
            if !opts.pdf417_ec_level.is_empty() {
                hints.ErrorCorrection = Some(opts.pdf417_ec_level.clone());
            }
            if opts.pdf417_compact {
                hints.Pdf417Compact = Some("true".to_string());
            }
            if opts.pdf417_compaction != super::Pdf417Compaction::Auto {
                hints.Pdf417Compaction = Some(opts.pdf417_compaction.hint_value().to_string());
            }
            if opts.pdf417_auto_eci {
                hints.Pdf417AutoEci = Some("true".to_string());
            }
            if let (Ok(min_cols), Ok(max_cols), Ok(min_rows), Ok(max_rows)) = (
                opts.pdf417_min_cols.parse::<usize>(),
                opts.pdf417_max_cols.parse::<usize>(),
                opts.pdf417_min_rows.parse::<usize>(),
                opts.pdf417_max_rows.parse::<usize>(),
            ) {
                if max_cols > 0 && max_rows > 0 {
                    hints.Pdf417Dimensions = Some(rxing::pdf417::encoder::Dimensions::new(
                        min_cols, max_cols, min_rows, max_rows,
                    ));
                }
            }
        }
        EncodableFormat::Code128 => {
            match opts.code128_code_set {
                Code128CodeSet::Auto => {}
                Code128CodeSet::A => hints.ForceCodeSet = Some("A".to_string()),
                Code128CodeSet::B => hints.ForceCodeSet = Some("B".to_string()),
                Code128CodeSet::C => hints.ForceCodeSet = Some("C".to_string()),
            }
            if opts.code128_compact {
                hints.Code128Compact = Some(true);
            }
        }
        EncodableFormat::Telepen => {
            if opts.telepen_as_numeric {
                hints.TelepenAsNumeric = Some(true);
            }
        }
        _ => {}
    }

    hints
}

/// Generate a preview-sized image and data URL for display.
fn regenerate_preview(create: &mut CreateState) {
    let input = create.input.trim();
    if input.is_empty() {
        create.image_handle = None;
        create.data_url.clear();
        create.error = None;
        return;
    }

    let hints = build_hints(create.format, &create.options);
    let writer = rxing::MultiFormatWriter;
    let (display_w, display_h) = display_dimensions(create.format);

    let matrix = match rxing::Writer::encode_with_hints(
        &writer,
        input,
        &create.format.to_rxing(),
        display_w,
        display_h,
        &hints,
    ) {
        Ok(m) => m,
        Err(e) => {
            create.image_handle = None;
            create.data_url.clear();
            create.error = Some(format!("{e}"));
            return;
        }
    };

    let dyn_image: image::DynamicImage = (&matrix).into();
    let mut png_buf = std::io::Cursor::new(Vec::new());
    if dyn_image
        .write_to(&mut png_buf, image::ImageFormat::Png)
        .is_err()
    {
        create.error = Some("Failed to encode PNG".to_string());
        create.image_handle = None;
        return;
    }
    let png_bytes = png_buf.into_inner();

    let b64 = BASE64_STANDARD.encode(&png_bytes);
    create.data_url = format!("data:image/png;base64,{b64}");
    create.image_handle = Some(iced::widget::image::Handle::from_bytes(png_bytes));
    create.error = None;
}

/// Re-encode at the requested pixel dimensions and return PNG bytes.
fn export_png(
    input: &str,
    format: EncodableFormat,
    options: &FormatOptions,
    width: i32,
    height: i32,
) -> Result<Vec<u8>, String> {
    let hints = build_hints(format, options);
    let writer = rxing::MultiFormatWriter;
    let matrix = rxing::Writer::encode_with_hints(
        &writer,
        input,
        &format.to_rxing(),
        width,
        height,
        &hints,
    )
    .map_err(|e| format!("{e}"))?;

    let dyn_image: image::DynamicImage = (&matrix).into();
    let mut buf = std::io::Cursor::new(Vec::new());
    dyn_image
        .write_to(&mut buf, image::ImageFormat::Png)
        .map_err(|e| format!("Failed to encode PNG: {e}"))?;
    Ok(buf.into_inner())
}

/// Re-encode at logical size and build an SVG.
/// For 1D barcodes each bar is rendered 10x taller than it is wide.
fn export_svg(
    input: &str,
    format: EncodableFormat,
    options: &FormatOptions,
) -> Result<String, String> {
    let hints = build_hints(format, options);
    let writer = rxing::MultiFormatWriter;
    let matrix =
        rxing::Writer::encode_with_hints(&writer, input, &format.to_rxing(), 0, 0, &hints)
            .map_err(|e| format!("{e}"))?;

    let bar_height: u32 = if format.is_2d() { 1 } else { 10 };
    Ok(bit_matrix_to_svg_string(&matrix, bar_height))
}

fn process_image(bytes: Vec<u8>) -> Result<ScannedResult, String> {
    let img = image::load_from_memory(&bytes)
        .map_err(|e| format!("Failed to decode image: {e}"))?;

    let all_formats: std::collections::HashSet<rxing::BarcodeFormat> = [
        rxing::BarcodeFormat::AZTEC,
        rxing::BarcodeFormat::CODABAR,
        rxing::BarcodeFormat::CODE_39,
        rxing::BarcodeFormat::CODE_93,
        rxing::BarcodeFormat::CODE_128,
        rxing::BarcodeFormat::DATA_MATRIX,
        rxing::BarcodeFormat::EAN_8,
        rxing::BarcodeFormat::EAN_13,
        rxing::BarcodeFormat::ITF,
        rxing::BarcodeFormat::MAXICODE,
        rxing::BarcodeFormat::PDF_417,
        rxing::BarcodeFormat::QR_CODE,
        rxing::BarcodeFormat::MICRO_QR_CODE,
        rxing::BarcodeFormat::RECTANGULAR_MICRO_QR_CODE,
        rxing::BarcodeFormat::RSS_14,
        rxing::BarcodeFormat::RSS_EXPANDED,
        rxing::BarcodeFormat::TELEPEN,
        rxing::BarcodeFormat::UPC_A,
        rxing::BarcodeFormat::UPC_E,
        rxing::BarcodeFormat::UPC_EAN_EXTENSION,
        rxing::BarcodeFormat::DXFilmEdge,
    ]
    .into_iter()
    .collect();

    let make_hints = || {
        let mut h = rxing::DecodeHints::default();
        h.TryHarder = Some(true);
        h.AlsoInverted = Some(true);
        h.PossibleFormats = Some(all_formats.clone());
        h
    };

    // Try single-barcode reader first (better for 1D), then multi (better for 2D)
    let mut results = match rxing::helpers::detect_in_image_with_hints(
        img.clone(),
        None,
        &mut make_hints(),
    ) {
        Ok(r) => vec![r],
        Err(_) => {
            match rxing::helpers::detect_multiple_in_image_with_hints(
                img.clone(),
                &mut make_hints(),
            ) {
                Ok(r) if !r.is_empty() => r,
                _ => {
                    return Ok(ScannedResult {
                        image_bytes: bytes,
                        symbol: None,
                    });
                }
            }
        }
    };

    // Pick the largest barcode; break ties top-to-bottom, left-to-right
    results.sort_by(|a, b| {
        let area_a = bounding_area(a.getPoints());
        let area_b = bounding_area(b.getPoints());
        area_b
            .partial_cmp(&area_a)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                let ca = centroid(a.getPoints());
                let cb = centroid(b.getPoints());
                ca.1.partial_cmp(&cb.1)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| ca.0.partial_cmp(&cb.0).unwrap_or(std::cmp::Ordering::Equal))
            })
    });

    match results.first() {
        None => Ok(ScannedResult {
            image_bytes: bytes,
            symbol: None,
        }),
        Some(r) => {
            let data = r.getText().to_string();
            let points: Vec<(f32, f32)> = r.getPoints().iter().map(|p| (p.x, p.y)).collect();
            let image_bytes = crop_to_png(&img, &points).unwrap_or(bytes);
            let sym = ScannedSymbol {
                symbol_type: format!("{}", r.getBarcodeFormat()),
                data,
            };
            Ok(ScannedResult {
                image_bytes,
                symbol: Some(sym),
            })
        }
    }
}

fn bounding_area(points: &[rxing::Point]) -> f32 {
    if points.len() < 2 {
        return 0.0;
    }
    let min_x = points.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
    let max_x = points.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
    let min_y = points.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    let max_y = points.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
    (max_x - min_x) * (max_y - min_y)
}

fn centroid(points: &[rxing::Point]) -> (f32, f32) {
    if points.is_empty() {
        return (0.0, 0.0);
    }
    let n = points.len() as f32;
    let x = points.iter().map(|p| p.x).sum::<f32>() / n;
    let y = points.iter().map(|p| p.y).sum::<f32>() / n;
    (x, y)
}

fn crop_to_png(img: &image::DynamicImage, points: &[(f32, f32)]) -> Option<Vec<u8>> {
    if points.len() < 2 {
        return None;
    }

    let (w, h) = (img.width() as f32, img.height() as f32);
    let margin_frac = 0.1;

    let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
    let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
    let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);

    let bw = max_x - min_x;
    let bh = max_y - min_y;
    let margin_x = bw * margin_frac;
    let margin_y = bh * margin_frac;

    let x = (min_x - margin_x).max(0.0) as u32;
    let y = (min_y - margin_y).max(0.0) as u32;
    let x2 = ((max_x + margin_x).min(w) as u32).min(img.width());
    let y2 = ((max_y + margin_y).min(h) as u32).min(img.height());

    if x2 <= x || y2 <= y {
        return None;
    }

    let cropped = img.crop_imm(x, y, x2 - x, y2 - y);
    let mut buf = std::io::Cursor::new(Vec::new());
    cropped.write_to(&mut buf, image::ImageFormat::Png).ok()?;
    Some(buf.into_inner())
}

fn display_dimensions(format: EncodableFormat) -> (i32, i32) {
    if format.is_2d() {
        (300, 300)
    } else {
        (300, 80)
    }
}

/// Build an SVG string from the logical-size BitMatrix.
///
/// `bar_height` controls the height multiplier for each logical row.
/// For 2D codes pass 1 (square pixels). For 1D barcodes pass e.g. 10
/// so each bar is 10x taller than it is wide.
///
/// Horizontal runs of set bits are merged into a single `<rect>`.
fn bit_matrix_to_svg_string(matrix: &rxing::common::BitMatrix, bar_height: u32) -> String {
    let width = matrix.width();
    let height = matrix.height();
    let svg_height = height * bar_height;
    let mut svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {svg_height}" shape-rendering="crispEdges">"#
    );
    svg.push_str(&format!(
        r#"<rect width="{width}" height="{svg_height}" fill="white"/>"#
    ));
    for y in 0..height {
        let svg_y = y * bar_height;
        let mut x = 0;
        while x < width {
            if matrix.get(x, y) {
                let x_start = x;
                while x < width && matrix.get(x, y) {
                    x += 1;
                }
                let run = x - x_start;
                svg.push_str(&format!(
                    r#"<rect x="{x_start}" y="{svg_y}" width="{run}" height="{bar_height}" fill="black"/>"#
                ));
            } else {
                x += 1;
            }
        }
    }
    svg.push_str("</svg>");
    svg
}
