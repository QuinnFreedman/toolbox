use super::{
    AztecLayers, Code128CodeSet, CreateState, DataMatrixShape, EncodableFormat, MarginOption,
    Message, Mode, OptionChange, PageState, Pdf417Compaction, QrCode, QrEcLevel, QrVersion,
    ScanState,
};
use crate::page::PageMode;
use crate::widgets::copiable_field;
use iced::widget::{
    button, center, checkbox, column, container, pick_list, row, scrollable, text, text_input,
};
use iced::{Border, Element, Fill, Theme};
use iced_aw::Wrap;

impl QrCode {
    fn view_tabs(&self) -> Element<Message> {
        let active = match &self.state {
            PageState::Scan { .. } => Mode::Scan,
            PageState::Create(_) => Mode::Create,
        };
        let tab = |mode: Mode| {
            let is_active = active == mode;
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
        row![tab(Mode::Scan), tab(Mode::Create)].spacing(4).into()
    }

    pub fn view(&self) -> Element<Message> {
        let tabs = self.view_tabs();
        let content: Element<Message> = match &self.state {
            PageState::Create(create) => Self::view_create(create),
            PageState::Scan { tool_warning, scan } => Self::view_scan(tool_warning, scan),
        };

        column![tabs, content]
            .spacing(8)
            .padding(8)
            .height(Fill)
            .into()
    }

    fn view_create(create: &CreateState) -> Element<Message> {
        let format_picker = column![
            text("Format").size(12),
            pick_list(
                EncodableFormat::ALL,
                Some(create.format),
                Message::CreateFormatChanged,
            ),
        ]
        .spacing(2);

        let mut controls = column![format_picker].spacing(8);

        // Format-specific options — all laid out with Wrap for horizontal flow
        let mut opts_wrap = Wrap::new().spacing(8.0).line_spacing(8.0);
        opts_wrap = opts_wrap.push(margin_picker(create));

        match create.format {
            EncodableFormat::QrCode => {
                opts_wrap = opts_wrap
                    .push(labeled_pick_list(
                        "Error Correction",
                        QrEcLevel::ALL,
                        Some(create.options.qr_ec_level),
                        |v| Message::FormatOptionChanged(OptionChange::QrEcLevel(v)),
                    ))
                    .push(labeled_pick_list(
                        "Version",
                        QrVersion::ALL,
                        Some(create.options.qr_version),
                        |v| Message::FormatOptionChanged(OptionChange::QrVersion(v)),
                    ))
                    .push(wrapped_checkbox(
                        "Compact",
                        create.options.qr_compact,
                        |v| Message::FormatOptionChanged(OptionChange::QrCompact(v)),
                    ));
            }
            EncodableFormat::Aztec => {
                opts_wrap = opts_wrap
                    .push(labeled_input(
                        "EC %",
                        "25",
                        &create.options.aztec_ec_percent,
                        60,
                        |v| Message::FormatOptionChanged(OptionChange::AztecEcPercent(v)),
                    ))
                    .push(labeled_pick_list(
                        "Layers",
                        AztecLayers::ALL,
                        Some(create.options.aztec_layers),
                        |v| Message::FormatOptionChanged(OptionChange::AztecLayers(v)),
                    ));
            }
            EncodableFormat::DataMatrix => {
                opts_wrap = opts_wrap
                    .push(labeled_pick_list(
                        "Shape",
                        DataMatrixShape::ALL,
                        Some(create.options.data_matrix_shape),
                        |v| Message::FormatOptionChanged(OptionChange::DataMatrixShape(v)),
                    ))
                    .push(wrapped_checkbox(
                        "Compact",
                        create.options.data_matrix_compact,
                        |v| Message::FormatOptionChanged(OptionChange::DataMatrixCompact(v)),
                    ))
                    .push(wrapped_checkbox(
                        "Force C40",
                        create.options.data_matrix_force_c40,
                        |v| Message::FormatOptionChanged(OptionChange::DataMatrixForceC40(v)),
                    ));
            }
            EncodableFormat::Pdf417 => {
                opts_wrap = opts_wrap
                    .push(labeled_input(
                        "EC Level",
                        "0-8",
                        &create.options.pdf417_ec_level,
                        50,
                        |v| Message::FormatOptionChanged(OptionChange::Pdf417EcLevel(v)),
                    ))
                    .push(labeled_pick_list(
                        "Compaction",
                        Pdf417Compaction::ALL,
                        Some(create.options.pdf417_compaction),
                        |v| Message::FormatOptionChanged(OptionChange::Pdf417Compaction(v)),
                    ))
                    .push(wrapped_checkbox(
                        "Compact",
                        create.options.pdf417_compact,
                        |v| Message::FormatOptionChanged(OptionChange::Pdf417Compact(v)),
                    ))
                    .push(wrapped_checkbox(
                        "Auto ECI",
                        create.options.pdf417_auto_eci,
                        |v| Message::FormatOptionChanged(OptionChange::Pdf417AutoEci(v)),
                    ))
                    .push(labeled_input(
                        "Min cols",
                        "",
                        &create.options.pdf417_min_cols,
                        50,
                        |v| Message::FormatOptionChanged(OptionChange::Pdf417MinCols(v)),
                    ))
                    .push(labeled_input(
                        "Max cols",
                        "",
                        &create.options.pdf417_max_cols,
                        50,
                        |v| Message::FormatOptionChanged(OptionChange::Pdf417MaxCols(v)),
                    ))
                    .push(labeled_input(
                        "Min rows",
                        "",
                        &create.options.pdf417_min_rows,
                        50,
                        |v| Message::FormatOptionChanged(OptionChange::Pdf417MinRows(v)),
                    ))
                    .push(labeled_input(
                        "Max rows",
                        "",
                        &create.options.pdf417_max_rows,
                        50,
                        |v| Message::FormatOptionChanged(OptionChange::Pdf417MaxRows(v)),
                    ));
            }
            EncodableFormat::Code128 => {
                opts_wrap = opts_wrap
                    .push(labeled_pick_list(
                        "Code Set",
                        Code128CodeSet::ALL,
                        Some(create.options.code128_code_set),
                        |v| Message::FormatOptionChanged(OptionChange::Code128CodeSet(v)),
                    ))
                    .push(wrapped_checkbox(
                        "Compact",
                        create.options.code128_compact,
                        |v| Message::FormatOptionChanged(OptionChange::Code128Compact(v)),
                    ));
            }
            EncodableFormat::Telepen => {
                opts_wrap = opts_wrap.push(wrapped_checkbox(
                    "Numeric",
                    create.options.telepen_as_numeric,
                    |v| Message::FormatOptionChanged(OptionChange::TelepenAsNumeric(v)),
                ));
            }
            _ => {}
        }

        controls = controls.push(opts_wrap);

        let input =
            text_input("Text to encode", &create.input).on_input(Message::CreateInputChanged);

        let mut content = column![controls, input].spacing(8);

        if let Some(err) = &create.error {
            content = content.push(
                text(err.as_str())
                    .size(14)
                    .color(iced::Color::from_rgb(0.9, 0.2, 0.2)),
            );
        }

        if let Some(handle) = &create.image_handle {
            let img = container(iced::widget::image(handle.clone()).height(250)).center_x(Fill);

            let png_export = row![
                button(text("Export PNG"))
                    .on_press(Message::ExportPng)
                    .style(button::secondary),
                text_input("Width", &create.export_width)
                    .on_input(Message::ExportWidthChanged)
                    .width(80),
                text("x").size(14),
                text_input("Height", &create.export_height)
                    .on_input(Message::ExportHeightChanged)
                    .width(80),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center);

            let svg_export = button(text("Export SVG"))
                .on_press(Message::ExportSvg)
                .style(button::secondary);

            content = content
                .push(img)
                .push(row![png_export, svg_export].spacing(16))
                .push(copiable_field(
                    Some("Data URL"),
                    truncate_for_display(&create.data_url),
                    Message::CopyDataUrl,
                ));
        }

        scrollable(content.height(Fill)).height(Fill).into()
    }

    fn view_input<'a>(
        tool_warning: &'a Option<String>,
        scan: &'a ScanState,
    ) -> Element<'a, Message> {
        let is_hovering = matches!(scan, ScanState::Empty { hovering: true });

        let mut btn_col = column![
            button(text("Take Screenshot"))
                .on_press(Message::CaptureScreenshot)
                .style(button::primary),
        ]
        .spacing(8)
        .align_x(iced::Alignment::Center);
        if let Some(w) = tool_warning {
            btn_col = btn_col.push(
                text(w.as_str())
                    .size(13)
                    .color(iced::Color::from_rgb(0.8, 0.6, 0.0)),
            );
        }
        let screenshot_btn = center(btn_col).width(Fill).height(Fill);

        let separator: Element<Message> = container(text("OR")).center_x(Fill).padding(8).into();

        let drop_zone = center(text("Drop an image here").size(16))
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
            });

        column![screenshot_btn, separator, drop_zone]
            .spacing(4)
            .height(Fill)
            .into()
    }

    fn view_scan<'a>(
        tool_warning: &'a Option<String>,
        scan: &'a ScanState,
    ) -> Element<'a, Message> {
        match scan {
            ScanState::Empty { .. } => Self::view_input(tool_warning, scan),
            ScanState::Capturing => center(text("Select an area...").size(16))
                .width(Fill)
                .height(Fill)
                .into(),
            ScanState::Scanning => center(text("Scanning...").size(16))
                .width(Fill)
                .height(Fill)
                .into(),
            ScanState::Scanned {
                image_handle,
                symbol,
            } => {
                let img = iced::widget::image(image_handle.clone()).height(300);

                let details: Element<Message> = match symbol {
                    None => text("No barcodes or QR codes found in the image.")
                        .size(14)
                        .color(iced::Color::from_rgb(0.9, 0.2, 0.2))
                        .into(),
                    Some(sym) => {
                        let mut items: Vec<Element<Message>> = vec![
                            text(format!("Format: {}", sym.symbol_type)).size(14).into(),
                            copiable_field(Some("Data"), &sym.data, Message::CopyData),
                        ];
                        if let Some(link) = &sym.link {
                            items.push(
                                button(
                                    text(link.as_str())
                                        .size(13)
                                        .color(iced::Color::from_rgb(0.3, 0.5, 0.9)),
                                )
                                .on_press(Message::OpenLink(link.clone()))
                                .padding(0)
                                .style(|_theme, _status| button::Style::default())
                                .into(),
                            );
                        }
                        column(items).spacing(8).into()
                    }
                };

                scrollable(column![img, details].spacing(12))
                    .height(Fill)
                    .into()
            }
            ScanState::Error(msg) => column![
                Self::view_input(tool_warning, scan),
                text(msg.as_str())
                    .size(14)
                    .color(iced::Color::from_rgb(0.9, 0.2, 0.2)),
            ]
            .spacing(8)
            .height(Fill)
            .into(),
        }
    }
}

fn margin_picker(create: &CreateState) -> Element<Message> {
    labeled_pick_list(
        "Margin",
        MarginOption::ALL,
        Some(create.options.margin),
        |v| Message::FormatOptionChanged(OptionChange::Margin(v)),
    )
}

/// A checkbox aligned to sit beside labeled pick_lists/inputs in a Wrap.
/// Adds an invisible label for vertical alignment and centers within the dropdown height.
fn wrapped_checkbox<'a>(
    label: &'a str,
    is_checked: bool,
    on_toggle: impl Fn(bool) -> Message + 'a,
) -> Element<'a, Message> {
    column![
        text(" ").size(12),
        container(checkbox_labeled(label, is_checked).on_toggle(on_toggle)).center_y(30),
    ]
    .spacing(2)
    .width(iced::Length::Shrink)
    .into()
}

fn checkbox_labeled<'a>(label: &'a str, is_checked: bool) -> iced::widget::Checkbox<'a, Message> {
    checkbox(is_checked).label(label)
}

fn labeled_pick_list<'a, T: ToString + PartialEq + Copy + 'a>(
    label: &'a str,
    options: &'a [T],
    selected: Option<T>,
    on_selected: impl Fn(T) -> Message + 'a,
) -> Element<'a, Message> {
    column![
        text(label).size(12),
        pick_list(options, selected, on_selected),
    ]
    .spacing(2)
    .width(iced::Length::Shrink)
    .into()
}

fn labeled_input<'a>(
    label: &'a str,
    placeholder: &'a str,
    value: &'a str,
    width: u32,
    on_input: impl Fn(String) -> Message + 'a,
) -> Element<'a, Message> {
    column![
        text(label).size(12),
        text_input(placeholder, value)
            .on_input(on_input)
            .width(width),
    ]
    .spacing(2)
    .width(iced::Length::Shrink)
    .into()
}

const DISPLAY_LIMIT: usize = 1000;

fn truncate_for_display(s: &str) -> &str {
    if s.len() <= DISPLAY_LIMIT {
        s
    } else {
        &s[..DISPLAY_LIMIT]
    }
}
