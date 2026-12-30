use iced::border::Radius;
use iced::widget::{button, column, row, svg, text, text_input};
use iced::{Element, Theme};

/// A row of buttons for switching between a page's tabs. The active tab is highlighted and not clickable.
pub fn tab_bar<'a, Message: Clone + 'a, Tab: Clone + PartialEq + 'a>(
    tabs: impl IntoIterator<Item = (Tab, &'static str)>,
    active: &Tab,
    on_select: impl Fn(Tab) -> Message,
) -> Element<'a, Message> {
    row(tabs.into_iter().map(|(tab, title)| {
        let is_active = *active == tab;
        button(text(title))
            .padding([4, 12])
            .on_press_maybe((!is_active).then(|| on_select(tab)))
            .style(move |theme: &Theme, status| {
                if is_active {
                    button::primary(theme, button::Status::Active)
                } else {
                    button::secondary(theme, status)
                }
            })
            .into()
    }))
    .spacing(4)
    .into()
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
