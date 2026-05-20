use crate::Message;
use crate::page::PaletteEntry;

use iced::widget::{MouseArea, Stack, center, column, container, scrollable, text, text_input};
use iced::{Border, Color, Element, Fill, Length, Theme};

pub struct CommandPalette {
    pub is_open: bool,
    pub query: String,
    pub filtered: Vec<PaletteEntry>,
    pub selected_index: usize,
}

impl CommandPalette {
    pub fn new() -> Self {
        Self {
            is_open: false,
            query: String::new(),
            filtered: Vec::new(),
            selected_index: 0,
        }
    }

    pub fn toggle(&mut self, registry: &[PaletteEntry]) {
        if self.is_open {
            self.close();
        } else {
            self.open(registry);
        }
    }

    pub fn open(&mut self, registry: &[PaletteEntry]) {
        self.is_open = true;
        self.query.clear();
        self.filtered = registry.to_vec();
        self.selected_index = 0;
    }

    pub fn close(&mut self) {
        self.is_open = false;
        self.query.clear();
        self.filtered.clear();
        self.selected_index = 0;
    }

    pub fn set_query(&mut self, query: &str, registry: &[PaletteEntry]) {
        self.query = query.to_string();
        self.selected_index = 0;
        if query.is_empty() {
            self.filtered = registry.to_vec();
        } else {
            let q: Vec<String> = query
                .to_lowercase()
                .split_whitespace()
                .map(|s| s.to_string())
                .collect();
            self.filtered = registry
                .iter()
                .filter(|m| {
                    for segment in q.iter().cloned() {
                        if !(m.title.to_lowercase().contains(&segment)
                            || m.keywords
                                .iter()
                                .any(|k| k.to_lowercase().contains(&segment)))
                        {
                            return false;
                        }
                    }
                    return true;
                })
                .cloned()
                .collect();
        }
    }

    pub fn move_up(&mut self) {
        self.selected_index = self.selected_index.saturating_sub(1);
    }

    pub fn move_down(&mut self) {
        if !self.filtered.is_empty() {
            self.selected_index = (self.selected_index + 1).min(self.filtered.len() - 1);
        }
    }

    pub fn selected_entry(&self) -> Option<&PaletteEntry> {
        self.filtered.get(self.selected_index)
    }
}

pub fn view_overlay(palette: &CommandPalette) -> Element<Message> {
    let search_box = text_input("Search pages...", &palette.query)
        .id("palette-search-input")
        .on_input(Message::PaletteSearch)
        .on_submit(Message::PaletteSelect)
        .padding(10)
        .size(18);

    let results: Vec<Element<Message>> = palette
        .filtered
        .iter()
        .enumerate()
        .map(|(i, meta)| {
            let is_selected = i == palette.selected_index;
            let row = container(text(meta.title.clone())).padding(8).width(Fill);
            let highlight = Color::from_rgba(1.0, 1.0, 1.0, 0.1);
            let row = if is_selected {
                row.style(move |_theme: &Theme| container::Style {
                    background: Some(highlight.into()),
                    ..Default::default()
                })
            } else {
                row.style(container::transparent)
            };
            MouseArea::new(row)
                .on_press(Message::NavigateTo(meta.target.clone()))
                .into()
        })
        .collect();

    let palette_box = container(
        column![
            search_box,
            scrollable(column(results).spacing(2)).height(Length::Shrink)
        ]
        .spacing(4),
    )
    .width(400)
    .max_height(400)
    .padding(8)
    .style(|theme: &Theme| {
        let palette = theme.extended_palette();
        container::Style {
            background: Some(palette.background.base.color.into()),
            border: Border {
                radius: 8.0.into(),
                width: 1.0,
                color: palette.background.strong.color,
            },
            ..Default::default()
        }
    });

    let backdrop = MouseArea::new(container(Stack::new()).width(Fill).height(Fill).style(
        |_theme: &Theme| container::Style {
            background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.5).into()),
            ..Default::default()
        },
    ))
    .on_press(Message::PaletteDismiss);

    Stack::with_children(vec![backdrop.into(), center(palette_box).into()])
        .width(Fill)
        .height(Fill)
        .into()
}
