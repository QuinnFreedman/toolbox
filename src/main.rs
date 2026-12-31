mod command_palette;
mod page;
mod theme;
mod widgets;

use command_palette::CommandPalette;
use page::{CurrentPage, NavigationTarget, PageId, PaletteEntry, SidebarEntry};

use std::time::Duration;

use iced::event;
use iced::keyboard;
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Element, Fill, Subscription, Task, Theme};

fn main() -> iced::Result {
    let icon = iced::window::icon::from_file_data(include_bytes!("../icon.png"), None)
        .expect("invalid icon");

    let loaded = theme::load();

    iced::application(App::boot, update, view)
        .title("devtools-rs")
        .theme(loaded.colorscheme)
        .default_font(loaded.font)
        .subscription(subscription)
        .font(iced_aw::ICED_AW_FONT_BYTES)
        .window(iced::window::Settings {
            icon: Some(icon),
            ..Default::default()
        })
        .run()
}

struct App {
    current_page: CurrentPage,
    active_page_id: PageId,
    sidebar: Vec<SidebarEntry>,
    palette_entries: Vec<PaletteEntry>,
    palette: CommandPalette,
}

impl App {
    fn boot() -> (Self, Task<Message>) {
        let registry = page::registry();
        let default_target = &registry.sidebar[0].default_target;
        (
            Self {
                active_page_id: default_target.page_id(),
                current_page: CurrentPage::new(default_target),
                sidebar: registry.sidebar,
                palette_entries: registry.palette,
                palette: CommandPalette::new(),
            },
            Task::none(),
        )
    }
}

#[derive(Debug, Clone)]
enum Message {
    DataUrl(page::data_url::Message),
    Encodings(page::encodings::Message),
    Hash(page::hash::Message),
    // Json(page::json::Message),
    Jwt(page::jwt::Message),
    Keycode(page::keycode::Message),
    LoremIpsum(page::lorem_ipsum::Message),
    QueryBuilder(page::query_builder::Message),
    QrCode(page::qr_code::Message),
    Time(page::time::Message),
    Uuid(page::uuid_page::Message),
    FileDropped(std::path::PathBuf),
    FileHovered,
    FilesHoveredLeft,
    NavigateTo(NavigationTarget),
    PaletteToggle,
    PaletteSearch(String),
    PaletteSelect,
    PaletteDismiss,
    KeyboardEvent(keyboard::Event, event::Status),
}

fn update(app: &mut App, message: Message) -> Task<Message> {
    match message {
        Message::DataUrl(page::data_url::Message::SwitchMode(mode)) => {
            return update(app, Message::NavigateTo(NavigationTarget::DataUrl(mode)));
        }
        Message::DataUrl(msg) => {
            if let CurrentPage::DataUrl(p) = &mut app.current_page {
                return p.update(msg).map(Message::DataUrl);
            }
            Task::none()
        }
        Message::Encodings(msg) => {
            if let CurrentPage::Encodings(p) = &mut app.current_page {
                p.update(msg);
            }
            Task::none()
        }
        Message::Hash(page::hash::Message::SwitchMode(mode)) => {
            return update(app, Message::NavigateTo(NavigationTarget::Hash(mode)));
        }
        Message::Hash(msg) => {
            if let CurrentPage::Hash(p) = &mut app.current_page {
                return p.update(msg).map(Message::Hash);
            }
            Task::none()
        }
        // Message::Json(msg) => {
        //     if let CurrentPage::Json(p) = &mut app.current_page {
        //         p.update(msg);
        //     }
        //     Task::none()
        // }
        Message::Jwt(page::jwt::Message::SwitchMode(mode)) => {
            return update(app, Message::NavigateTo(NavigationTarget::Jwt(mode)));
        }
        #[allow(unreachable_patterns)]
        Message::Jwt(msg) => {
            if let CurrentPage::Jwt(p) = &mut app.current_page {
                return p.update(msg).map(Message::Jwt);
            }
            Task::none()
        }
        Message::Keycode(msg) => {
            if let CurrentPage::Keycode(p) = &mut app.current_page {
                return p.update(msg).map(Message::Keycode);
            }
            Task::none()
        }
        Message::LoremIpsum(msg) => {
            if let CurrentPage::LoremIpsum(p) = &mut app.current_page {
                p.update(msg);
            }
            Task::none()
        }
        Message::QueryBuilder(msg) => {
            if let CurrentPage::QueryBuilder(p) = &mut app.current_page {
                p.update(msg);
            }
            Task::none()
        }
        Message::QrCode(page::qr_code::Message::SwitchMode(mode)) => {
            return update(app, Message::NavigateTo(NavigationTarget::QrCode(mode)));
        }
        Message::QrCode(msg) => {
            if let CurrentPage::QrCode(p) = &mut app.current_page {
                return p.update(msg).map(Message::QrCode);
            }
            Task::none()
        }
        Message::Time(msg) => {
            if let CurrentPage::Time(p) = &mut app.current_page {
                return p.update(msg).map(Message::Time);
            }
            Task::none()
        }
        Message::Uuid(page::uuid_page::Message::SwitchMode(mode)) => {
            return update(app, Message::NavigateTo(NavigationTarget::Uuid(mode)));
        }
        Message::Uuid(msg) => {
            if let CurrentPage::Uuid(p) = &mut app.current_page {
                return p.update(msg).map(Message::Uuid);
            }
            Task::none()
        }

        Message::FileDropped(path) => {
            match &mut app.current_page {
                CurrentPage::Hash(p) => {
                    return p
                        .update(page::hash::Message::FileDropped(path))
                        .map(Message::Hash);
                }
                CurrentPage::DataUrl(p) => {
                    return p
                        .update(page::data_url::Message::FileDropped(path))
                        .map(Message::DataUrl);
                }
                CurrentPage::QrCode(p) => {
                    return p
                        .update(page::qr_code::Message::FileDropped(path))
                        .map(Message::QrCode);
                }
                _ => {}
            }
            Task::none()
        }
        Message::FileHovered => {
            match &mut app.current_page {
                CurrentPage::Hash(p) => {
                    return p
                        .update(page::hash::Message::FileHovered)
                        .map(Message::Hash);
                }
                CurrentPage::DataUrl(p) => {
                    return p
                        .update(page::data_url::Message::FileHovered)
                        .map(Message::DataUrl);
                }
                CurrentPage::QrCode(p) => {
                    return p
                        .update(page::qr_code::Message::FileHovered)
                        .map(Message::QrCode);
                }
                _ => {}
            }
            Task::none()
        }
        Message::FilesHoveredLeft => {
            match &mut app.current_page {
                CurrentPage::Hash(p) => {
                    return p
                        .update(page::hash::Message::FilesHoveredLeft)
                        .map(Message::Hash);
                }
                CurrentPage::DataUrl(p) => {
                    return p
                        .update(page::data_url::Message::FilesHoveredLeft)
                        .map(Message::DataUrl);
                }
                CurrentPage::QrCode(p) => {
                    return p
                        .update(page::qr_code::Message::FilesHoveredLeft)
                        .map(Message::QrCode);
                }
                _ => {}
            }
            Task::none()
        }

        Message::NavigateTo(ref target) => {
            app.active_page_id = target.page_id();
            app.current_page = CurrentPage::new(target);
            app.palette.close();
            Task::none()
        }

        Message::PaletteToggle => {
            app.palette.toggle(&app.palette_entries);
            if app.palette.is_open {
                iced::widget::operation::focus("palette-search-input")
            } else {
                Task::none()
            }
        }
        Message::PaletteSearch(query) => {
            app.palette.set_query(&query, &app.palette_entries);
            Task::none()
        }
        Message::PaletteSelect => {
            if let Some(entry) = app.palette.selected_entry() {
                app.active_page_id = entry.target.page_id();
                app.current_page = CurrentPage::new(&entry.target);
                app.palette.close();
            }
            Task::none()
        }
        Message::PaletteDismiss => {
            app.palette.close();
            Task::none()
        }

        Message::KeyboardEvent(kb_event, status) => {
            if let keyboard::Event::KeyPressed {
                key: keyboard::Key::Character(ref c),
                modifiers,
                ..
            } = kb_event
            {
                if modifiers.control() && c.as_ref() == "p" {
                    return update(app, Message::PaletteToggle);
                }
            }

            if app.palette.is_open {
                if let keyboard::Event::KeyPressed { ref key, .. } = kb_event {
                    match key {
                        keyboard::Key::Named(keyboard::key::Named::Escape) => {
                            app.palette.close();
                            return Task::none();
                        }
                        keyboard::Key::Named(keyboard::key::Named::ArrowUp) => {
                            app.palette.move_up();
                            return Task::none();
                        }
                        keyboard::Key::Named(keyboard::key::Named::ArrowDown) => {
                            app.palette.move_down();
                            return Task::none();
                        }
                        _ => {}
                    }
                }
            }

            if let CurrentPage::Keycode(_) = app.current_page {
                if !app.palette.is_open {
                    if let Some(msg) = page::keycode::message_from_event(&kb_event) {
                        return update(app, Message::Keycode(msg));
                    }
                }
            }

            if matches!(status, event::Status::Captured) {
                return Task::none();
            }

            Task::none()
        }
    }
}

fn subscription(app: &App) -> Subscription<Message> {
    let mut subs: Vec<Subscription<Message>> = Vec::new();

    if let CurrentPage::Time(_) = app.current_page {
        subs.push(
            iced::time::every(Duration::from_millis(1000))
                .map(|_| Message::Time(page::time::Message::Tick)),
        );
    }

    subs.push(iced::event::listen_with(
        |event, status, _window| match event {
            iced::Event::Keyboard(kb_event) => Some(Message::KeyboardEvent(kb_event, status)),
            iced::Event::Window(iced::window::Event::FileDropped(path)) => {
                Some(Message::FileDropped(path))
            }
            iced::Event::Window(iced::window::Event::FileHovered(_)) => Some(Message::FileHovered),
            iced::Event::Window(iced::window::Event::FilesHoveredLeft) => {
                Some(Message::FilesHoveredLeft)
            }
            _ => None,
        },
    ));

    Subscription::batch(subs)
}

fn view(app: &App) -> Element<Message> {
    let sidebar = view_sidebar(app);
    let content = view_page(app);

    let main_layout: Element<Message> = row![sidebar, container(content).width(Fill).height(Fill),]
        .height(Fill)
        .into();

    if app.palette.is_open {
        iced::widget::stack![main_layout, command_palette::view_overlay(&app.palette),]
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        main_layout
    }
}

fn view_sidebar(app: &App) -> Element<Message> {
    let items: Vec<Element<Message>> = app
        .sidebar
        .iter()
        .map(|entry| {
            let is_active = entry.id == app.active_page_id;
            button(text(entry.title))
                .on_press(Message::NavigateTo(entry.default_target.clone()))
                .width(Fill)
                .padding([8, 12])
                .style(move |theme: &Theme, status| {
                    widgets::nav_item_style(theme, status, is_active)
                })
                .into()
        })
        .collect();

    container(scrollable(column(items).spacing(2).padding(8)))
        .width(200)
        .height(Fill)
        .style(|theme: &Theme| container::Style {
            background: Some(iced::Background::Color(
                theme.extended_palette().background.weak.color,
            )),
            ..container::Style::default()
        })
        .into()
}

fn view_page(app: &App) -> Element<Message> {
    match &app.current_page {
        CurrentPage::DataUrl(p) => p.view().map(Message::DataUrl),
        CurrentPage::Encodings(p) => p.view().map(Message::Encodings),
        CurrentPage::Hash(p) => p.view().map(Message::Hash),
        // CurrentPage::Json(p) => p.view().map(Message::Json),
        CurrentPage::Jwt(p) => p.view().map(Message::Jwt),
        CurrentPage::Keycode(p) => p.view().map(Message::Keycode),
        CurrentPage::LoremIpsum(p) => p.view().map(Message::LoremIpsum),
        CurrentPage::QueryBuilder(p) => p.view().map(Message::QueryBuilder),
        CurrentPage::QrCode(p) => p.view().map(Message::QrCode),
        CurrentPage::Time(p) => p.view().map(Message::Time),
        CurrentPage::Uuid(p) => p.view().map(Message::Uuid),
    }
}
