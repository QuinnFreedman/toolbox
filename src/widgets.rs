use iced::border::Radius;
use iced::widget::{button, column, container, row, svg, text, text_input};
use iced::{Background, Border, Color, Element, Fill, Theme};

/// A row of flat tabs with an accent underline beneath the active one. The active tab is not clickable.
pub fn tab_bar<'a, Message: Clone + 'a, Tab: Clone + PartialEq + 'a>(
    tabs: impl IntoIterator<Item = (Tab, &'static str)>,
    active: &Tab,
    on_select: impl Fn(Tab) -> Message,
) -> Element<'a, Message> {
    row(tabs.into_iter().map(|(tab, title)| {
        let is_active = *active == tab;
        let underline = container("")
            .width(Fill)
            .height(2)
            .style(move |theme: &Theme| container::Style {
                background: is_active
                    .then(|| Background::Color(theme.extended_palette().primary.base.color)),
                border: Border::default().rounded(1),
                ..container::Style::default()
            });
        let content = column![
            container(text(title)).padding([6, 12]).width(Fill),
            underline
        ]
        .width(Fill);
        button(content)
            .width(Fill)
            .padding(0)
            .on_press_maybe((!is_active).then(|| on_select(tab)))
            .style(move |theme: &Theme, status| tab_style(theme, status, is_active))
            .into()
    }))
    .spacing(4)
    .into()
}

fn tab_style(theme: &Theme, status: button::Status, is_active: bool) -> button::Style {
    let palette = theme.extended_palette();
    let color = if is_active {
        palette.primary.base.color
    } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
        palette.background.base.text
    } else {
        palette.background.strong.color
    };
    let background = (!is_active && matches!(status, button::Status::Hovered))
        .then(|| Background::Color(palette.background.weak.color));
    button::Style {
        background,
        text_color: color,
        border: Border::default().rounded(4),
        ..button::Style::default()
    }
}

/// Style for a sidebar navigation entry: flat, with a tinted pill behind the active one.
pub fn nav_item_style(theme: &Theme, status: button::Status, is_active: bool) -> button::Style {
    let palette = theme.extended_palette();
    let (background, text_color) = if is_active {
        (palette.primary.weak.color, palette.primary.weak.text)
    } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
        (palette.background.weak.color, palette.background.base.text)
    } else {
        (Color::TRANSPARENT, palette.background.base.text)
    };
    button::Style {
        background: Some(Background::Color(background)),
        text_color,
        border: Border::default().rounded(6),
        ..button::Style::default()
    }
}

/// A read-only monospace text field with a copy button attached to its right side.
/// The two elements share a border and appear as a single connected component.
pub fn copiable_field<'a, Message: Clone + 'a>(
    label: Option<&'a str>,
    value: &str,
    on_copy: Message,
) -> Element<'a, Message> {
    let input = row![
        text_input("", value)
            .font(crate::theme::monospace())
            .size(14)
            .padding(4)
            .style(|theme: &Theme, status| {
                let mut style = text_input::default(theme, status);
                style.border.radius = Radius::from(2.0).top_right(0.0).bottom_right(0.0);
                style
            }),
        button(
            svg(svg::Handle::from_memory(
                include_bytes!("assets/copy-icon.svg").as_slice(),
            ))
            .width(18)
            .height(18)
            .style(|theme: &Theme, _status| svg::Style {
                color: Some(theme.extended_palette().secondary.base.text),
            }),
        )
        .on_press(on_copy)
        .padding(4)
        .style(|theme: &Theme, status| {
            let mut style = button::primary(theme, status);
            style.border.radius = Radius::from(2.0).top_left(0.0).bottom_left(0.0);
            style
        }),
    ];
    if let Some(label) = label {
        return column![text(label).size(12), input,].spacing(2).into();
    }
    input.into()
}
