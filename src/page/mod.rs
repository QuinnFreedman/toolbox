pub mod data_url;
pub mod encodings;
pub mod hash;
pub mod json;
pub mod jwt;
pub mod keycode;
pub mod lorem_ipsum;
pub mod qr_code;
pub mod query_builder;
pub mod time;
pub mod uuid_page;

use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PageId {
    DataUrl,
    Encodings,
    Hash,
    Json,
    Jwt,
    Keycode,
    LoremIpsum,
    QueryBuilder,
    QrCode,
    Time,
    Uuid,
}

pub trait PageMode: 'static {
    fn title(&self) -> &'static str;
    fn keywords(&self) -> &'static [&'static str];
}

pub struct PageMeta<M: PageMode> {
    pub title: &'static str,
    pub keywords: &'static [&'static str],
    pub modes: &'static [M],
}

#[derive(Debug, Clone)]
pub enum NavigationTarget {
    DataUrl(data_url::Mode),
    Encodings(encodings::Mode),
    Hash(hash::Mode),
    // Json,
    Jwt(jwt::Mode),
    Keycode,
    LoremIpsum,
    QrCode(qr_code::Mode),
    QueryBuilder,
    Time,
    Uuid(uuid_page::Mode),
}

impl NavigationTarget {
    pub fn page_id(&self) -> PageId {
        match self {
            Self::DataUrl(_) => PageId::DataUrl,
            Self::Encodings(_) => PageId::Encodings,
            Self::Hash(_) => PageId::Hash,
            // Self::Json => PageId::Json,
            Self::Jwt(_) => PageId::Jwt,
            Self::Keycode => PageId::Keycode,
            Self::LoremIpsum => PageId::LoremIpsum,
            Self::QueryBuilder => PageId::QueryBuilder,
            Self::QrCode(_) => PageId::QrCode,
            Self::Time => PageId::Time,
            Self::Uuid(_) => PageId::Uuid,
        }
    }
}

/// A page entry for the sidebar (one per page).
#[derive(Debug, Clone)]
pub struct SidebarEntry {
    pub id: PageId,
    pub title: &'static str,
    pub default_target: NavigationTarget,
}

/// A searchable entry for the command palette (one per mode).
#[derive(Debug, Clone)]
pub struct PaletteEntry {
    pub title: Cow<'static, str>,
    pub keywords: &'static [&'static str],
    pub target: NavigationTarget,
}

impl<M: PageMode> PageMeta<M> {
    pub fn palette_entries(&self, wrap: impl Fn(&M) -> NavigationTarget) -> Vec<PaletteEntry> {
        self.modes
            .iter()
            .map(|mode| PaletteEntry {
                title: Cow::Owned(format!("{} > {}", self.title, mode.title())),
                keywords: mode.keywords(),
                target: wrap(mode),
            })
            .collect()
    }
}

pub struct Registry {
    pub sidebar: Vec<SidebarEntry>,
    pub palette: Vec<PaletteEntry>,
}

pub fn registry() -> Registry {
    let durl = data_url::meta();
    let enc = encodings::meta();
    let hsh = hash::meta();
    let json = json::meta();
    let jwt = jwt::meta();
    let kc = keycode::meta();
    let li = lorem_ipsum::meta();
    let qb = query_builder::meta();
    let time = time::meta();
    let uid = uuid_page::meta();

    let sidebar = vec![
        SidebarEntry {
            id: PageId::DataUrl,
            title: durl.title,
            default_target: NavigationTarget::DataUrl(durl.modes[0].clone()),
        },
        SidebarEntry {
            id: PageId::Encodings,
            title: enc.title,
            default_target: NavigationTarget::Encodings(enc.modes[0].clone()),
        },
        SidebarEntry {
            id: PageId::Hash,
            title: hsh.title,
            default_target: NavigationTarget::Hash(hsh.modes[0].clone()),
        },
        // SidebarEntry {
        //     id: PageId::Json,
        //     title: json.title,
        //     default_target: NavigationTarget::Json,
        // },
        SidebarEntry {
            id: PageId::Jwt,
            title: jwt.title,
            default_target: NavigationTarget::Jwt(jwt.modes[0].clone()),
        },
        SidebarEntry {
            id: PageId::Keycode,
            title: kc.title,
            default_target: NavigationTarget::Keycode,
        },
        SidebarEntry {
            id: PageId::LoremIpsum,
            title: li.title,
            default_target: NavigationTarget::LoremIpsum,
        },
        SidebarEntry {
            id: PageId::QueryBuilder,
            title: qb.title,
            default_target: NavigationTarget::QueryBuilder,
        },
        SidebarEntry {
            id: PageId::QrCode,
            title: "QR Code",
            default_target: NavigationTarget::QrCode(qr_code::Mode::Scan),
        },
        SidebarEntry {
            id: PageId::Time,
            title: time.title,
            default_target: NavigationTarget::Time,
        },
        SidebarEntry {
            id: PageId::Uuid,
            title: uid.title,
            default_target: NavigationTarget::Uuid(uid.modes[0].clone()),
        },
    ];

    let mut palette = Vec::new();
    palette.extend(durl.palette_entries(|m| NavigationTarget::DataUrl(m.clone())));
    palette.extend(enc.palette_entries(|m| NavigationTarget::Encodings(m.clone())));
    palette.extend(hsh.palette_entries(|m| NavigationTarget::Hash(m.clone())));
    // palette.push(PaletteEntry {
    //     title: Cow::Borrowed(json.title),
    //     keywords: json.keywords,
    //     target: NavigationTarget::Json,
    // });
    palette.extend(jwt.palette_entries(|m| NavigationTarget::Jwt(m.clone())));
    palette.push(PaletteEntry {
        title: Cow::Borrowed(kc.title),
        keywords: kc.keywords,
        target: NavigationTarget::Keycode,
    });
    palette.push(PaletteEntry {
        title: Cow::Borrowed(li.title),
        keywords: li.keywords,
        target: NavigationTarget::LoremIpsum,
    });
    palette.push(PaletteEntry {
        title: Cow::Borrowed(qb.title),
        keywords: qb.keywords,
        target: NavigationTarget::QueryBuilder,
    });
    {
        let qrc = qr_code::meta();
        palette.extend(qrc.palette_entries(|m| NavigationTarget::QrCode(m.clone())));
    }
    palette.push(PaletteEntry {
        title: Cow::Borrowed(time.title),
        keywords: time.keywords,
        target: NavigationTarget::Time,
    });
    palette.extend(uid.palette_entries(|m| NavigationTarget::Uuid(m.clone())));

    Registry { sidebar, palette }
}

pub enum CurrentPage {
    DataUrl(data_url::DataUrl),
    Encodings(encodings::Encodings),
    Hash(hash::Hash),
    // Json(json::Json),
    Jwt(jwt::Jwt),
    Keycode(keycode::Keycode),
    LoremIpsum(lorem_ipsum::LoremIpsum),
    QueryBuilder(query_builder::QueryBuilder),
    QrCode(qr_code::QrCode),
    Time(time::Time),
    Uuid(uuid_page::UuidPage),
}

impl CurrentPage {
    pub fn new(target: &NavigationTarget) -> Self {
        match target {
            NavigationTarget::DataUrl(mode) => CurrentPage::DataUrl(data_url::DataUrl::new(mode)),
            NavigationTarget::Encodings(mode) => {
                CurrentPage::Encodings(encodings::Encodings::new(mode))
            }
            NavigationTarget::Hash(mode) => CurrentPage::Hash(hash::Hash::new(mode)),
            // NavigationTarget::Json => CurrentPage::Json(json::Json::default()),
            NavigationTarget::Jwt(mode) => CurrentPage::Jwt(jwt::Jwt::new(mode)),
            NavigationTarget::Keycode => CurrentPage::Keycode(keycode::Keycode::default()),
            NavigationTarget::LoremIpsum => {
                CurrentPage::LoremIpsum(lorem_ipsum::LoremIpsum::default())
            }
            NavigationTarget::QueryBuilder => {
                CurrentPage::QueryBuilder(query_builder::QueryBuilder::default())
            }
            NavigationTarget::QrCode(mode) => CurrentPage::QrCode(qr_code::QrCode::new(mode)),
            NavigationTarget::Time => CurrentPage::Time(time::Time::default()),
            NavigationTarget::Uuid(mode) => CurrentPage::Uuid(uuid_page::UuidPage::new(mode)),
        }
    }
}
