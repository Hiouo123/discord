//! Connected Apps, as Discord's settings have it under Games & Apps: the
//! accounts on other services linked to this one, with a grid to link more,
//! then the apps it authorized; and what their buttons do. See "Connected
//! Apps" in docs/discord/people.md.

use iced::{
    Alignment, Element, Length,
    widget::{Space, column, container, row, text},
};
use yapfast_core::{
    application::{Action, account_key},
    chat::{ADDABLE_SERVICES, AuthorizedApp, LinkedAccount, service_colour, service_name},
};

use crate::settings::{Event, Page, Settings};
use crate::{
    app::Message,
    controls::{Kind, action},
    ctx::Cx,
    fonts::{BOLD, SEMIBOLD},
    form::{self, switch},
    pictures::Icon,
};

/// The search field over the authorized apps.
const SEARCH: &str = "settings-apps-search";
/// A service's tile in the grid, and in a linked account's card.
const TILE: f32 = 44.0;
const CARD_TILE: f32 = 32.0;

/// What the page keeps of its own: the search, the app opened to show
/// what it may do, and the account or app whose unlinking or
/// deauthorizing asks to be sure.
#[derive(Default)]
pub struct AppsView {
    pub search: String,
    pub expanded: Option<String>,
    /// A linked account's [`account_key`] or an app's id.
    pub confirming: Option<String>,
}

#[derive(Clone, Debug)]
pub enum AppsEvent {
    Link(String),
    Remove {
        kind: String,
        id: String,
    },
    OnProfile {
        kind: String,
        id: String,
        on: bool,
    },
    Activity {
        kind: String,
        id: String,
        on: bool,
    },
    Search(String),
    Expand(String),
    /// Ask to be sure before unlinking the account or deauthorizing the
    /// app with this key, as Discord's client does; or, with none, don't.
    Confirm(Option<String>),
    Deauthorize(String),
    Retry,
    Open(String),
}

fn message(event: AppsEvent) -> Message {
    crate::app::settings(Event::Apps(event))
}

impl Settings {
    pub(in crate::settings) fn apps_event(&mut self, event: AppsEvent, cx: &mut Cx<'_>) {
        let action = match event {
            AppsEvent::Link(kind) => Action::LinkAccount(kind),
            AppsEvent::Remove { kind, id } => {
                self.apps.confirming = None;
                Action::RemoveLinkedAccount { kind, id }
            }
            AppsEvent::OnProfile { kind, id, on } => Action::SetLinkedAccount {
                kind,
                id,
                on_profile: Some(on),
                show_activity: None,
            },
            AppsEvent::Activity { kind, id, on } => Action::SetLinkedAccount {
                kind,
                id,
                on_profile: None,
                show_activity: Some(on),
            },
            AppsEvent::Search(search) => {
                self.apps.search = search;
                return;
            }
            AppsEvent::Expand(id) => {
                self.apps.expanded = (self.apps.expanded.as_ref() != Some(&id)).then_some(id);
                return;
            }
            AppsEvent::Confirm(key) => {
                self.apps.confirming = key;
                return;
            }
            AppsEvent::Deauthorize(id) => {
                self.apps.confirming = None;
                Action::Deauthorize(id)
            }
            AppsEvent::Retry => Action::LoadConnectedApps,
            AppsEvent::Open(url) => {
                crate::browser::open(&url);
                return;
            }
        };
        cx.dispatch(action);
    }
}

/// A service's tile: its initials on its brand colour.
fn tile<'a>(kind: &str, side: f32) -> Element<'a, Message> {
    let name = service_name(kind);
    let initials: String = name
        .split([' ', '.'])
        .filter_map(|word| word.chars().next())
        .take(2)
        .collect();
    let [r, g, b] = {
        let colour = service_colour(kind);
        [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8]
    };
    let ground = iced::Color::from_rgb8(r, g, b);
    container(
        text(initials)
            .size(side * 0.36)
            .font(BOLD)
            .color(iced::Color::WHITE),
    )
    .center_x(side)
    .center_y(side)
    .style(move |_| crate::style::rounded(ground, side * 0.25))
    .into()
}

impl<'a> Page<'a> {
    /// Two cards: Connections, with what they're for, the services to
    /// link and the accounts linked, a row each; and the authorized apps
    /// under their search.
    pub(in crate::settings) fn connected_apps_page(self) -> Element<'a, Message> {
        let look = self.cx.look;
        let theme = look.theme;
        let page = &self.cx.state.connected_apps;
        let mut about = column![form::note(
            theme,
            "這些是其他平台的帳號。在此連結它們可以解鎖 Discord 的新功能，例如分享你正在聆聽的內容、安全地收款等。",
        )]
        .spacing(form::TIGHT);
        if let Some(error) = page.error.as_deref() {
            about = about.push(
                row![
                    container(form::error(theme, error)).width(Length::Fill),
                    action(
                        theme,
                        "再試一次",
                        Kind::Plain,
                        Some(message(AppsEvent::Retry))
                    )
                    .small()
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            );
        }
        let mut add = column![
            text("新增連結")
                .size(14)
                .font(SEMIBOLD)
                .color(theme.text),
            self.service_grid(),
        ]
        .spacing(form::TIGHT);
        if let Some(kind) = page.linked_in_browser.as_deref() {
            add = add.push(form::note(
                theme,
                format!(
                    "請在瀏覽器中完成 {} 的連結，並在那裡登入 Discord。Discord 取得連結後就會顯示在此處。",
                    service_name(kind)
                ),
            ));
        }
        let mut connections = form::section("連結")
            .push(form::padded(about))
            .push(form::padded(add));
        if page.loading && page.accounts.is_empty() && page.apps.is_empty() {
            connections = connections.push(form::padded(form::note(theme, "載入中…")));
            return form::sections(connections.view(look));
        }
        if page.accounts.is_empty() {
            connections = connections.push(form::padded(
                column![
                    text("尚無連結")
                        .size(15)
                        .font(SEMIBOLD)
                        .color(theme.text),
                    form::note(
                        theme,
                        "連結你的帳號以解鎖 Discord 的特殊整合功能"
                    ),
                ]
                .spacing(4),
            ));
        }
        for account in &page.accounts {
            connections = connections.push(self.account_card(account));
        }
        let mut apps_card = form::section("已授權的應用程式").push(form::padded(
            column![
                form::note(
                    theme,
                    "這些包含你已授權存取 Discord 帳號的第三方服務。你可以查看每個應用程式可執行的操作，並隨時撤銷存取權。",
                ),
                form::field(theme, SEARCH, "搜尋已安裝的應用程式", &self.s.apps.search)
                    .on_input(|search| message(AppsEvent::Search(search))),
            ]
            .spacing(form::GAP),
        ));
        let search = self.s.apps.search.trim().to_lowercase();
        let apps: Vec<&AuthorizedApp> = page
            .apps
            .iter()
            .filter(|app| search.is_empty() || app.name.to_lowercase().contains(&search))
            .collect();
        if apps.is_empty() {
            apps_card = apps_card.push(form::padded(form::note(
                theme,
                if page.apps.is_empty() {
                    "你尚未授權任何應用程式。"
                } else {
                    "沒有符合搜尋的應用程式。"
                },
            )));
        }
        for app in apps {
            apps_card = apps_card.push(self.app_card(app));
        }
        form::sections(
            connections
                .view(look)
                .into_iter()
                .chain(apps_card.view(look)),
        )
    }

    /// The services to link, as Discord's client lays them out, those
    /// already linked last, each naming itself under the pointer.
    fn service_grid(self) -> Element<'a, Message> {
        let page = &self.cx.state.connected_apps;
        let linking = page.linking.as_deref();
        let mut kinds: Vec<&str> = ADDABLE_SERVICES.to_vec();
        kinds.sort_by_key(|kind| page.accounts.iter().any(|account| account.kind == *kind));
        let mut grid = row![].spacing(8);
        for kind in kinds {
            let ask = linking
                .is_none()
                .then(|| message(AppsEvent::Link(kind.to_owned())));
            let face = container(tile(kind, TILE)).padding(4);
            grid = grid.push(
                self.cx
                    .look
                    .face_button(face, TILE + 8.0, service_name(kind), ask),
            );
        }
        grid.wrap().vertical_spacing(8).into()
    }

    fn account_card(self, account: &'a LinkedAccount) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let busy = self
            .cx
            .state
            .connected_apps
            .busy
            .contains(&account_key(&account.kind, &account.id));
        let (kind, id) = (account.kind.clone(), account.id.clone());
        let key = account_key(&account.kind, &account.id);
        let confirming = self.s.apps.confirming.as_deref() == Some(key.as_str());
        let remove = (!busy && !confirming).then(|| message(AppsEvent::Confirm(Some(key))));
        let mut name = row![
            text(account.name.as_str())
                .size(16)
                .font(SEMIBOLD)
                .color(theme.text)
                .wrapping(text::Wrapping::None)
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        if account.verified {
            name = name.push(self.cx.look.glyph(Icon::Check, 14, theme.secondary));
        }
        let head = row![
            tile(&account.kind, CARD_TILE),
            column![
                container(name).width(Length::Fill).clip(true),
                text(service_name(&account.kind))
                    .size(13)
                    .color(theme.secondary)
            ]
            .spacing(2)
            .width(Length::Fill),
            self.cx
                .look
                .icon_button(Icon::X, "中斷連結", remove)
                .size(28.0, 16),
        ]
        .spacing(12)
        .align_y(Alignment::Center);
        let mut body = column![head].spacing(12);
        if confirming {
            let service = service_name(&account.kind);
            let unlink = (!busy).then(|| {
                message(AppsEvent::Remove {
                    kind: kind.clone(),
                    id: id.clone(),
                })
            });
            body = body.push(self.confirm(
                format!("取消連結 {service}"),
                format!(
                    "你將無法再使用 Discord 帳號上「{service}」連結的功能。你也會被移出需要此連結的伺服器。"
                ),
                "取消連結",
                unlink,
            ));
        }
        if account.revoked {
            body = body.push(form::error(
                theme,
                "Discord 不再信任此連結。請將其移除並重新連結帳號。",
            ));
        }
        let profile = {
            let (kind, id, on) = (kind.clone(), id.clone(), !account.on_profile);
            (!busy).then(|| message(AppsEvent::OnProfile { kind, id, on }))
        };
        body =
            body.push(switch("在個人檔案上顯示", account.on_profile, profile).view(self.cx.look));
        if account.has_activity {
            let status = (!busy).then(|| {
                message(AppsEvent::Activity {
                    kind,
                    id,
                    on: !account.show_activity,
                })
            });
            body = body.push(
                switch(
                    format!("將 {} 顯示為你的狀態", service_name(&account.kind)),
                    account.show_activity,
                    status,
                )
                .view(self.cx.look),
            );
        }
        form::padded(body)
    }

    fn app_card(self, app: &'a AuthorizedApp) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let expanded = self.s.apps.expanded.as_deref() == Some(app.id.as_str());
        let busy = self.cx.state.connected_apps.busy.contains(&app.id);
        let confirming = self.s.apps.confirming.as_deref() == Some(app.id.as_str());
        let authorized = yapfast_core::clock::day(app.authorized_ms / 1000);
        let head = row![
            self.cx
                .avatar(app.icon.as_deref(), &app.name, 40.0, 12.0, 1.0),
            column![
                text(app.name.as_str())
                    .size(16)
                    .font(SEMIBOLD)
                    .color(theme.text)
                    .wrapping(text::Wrapping::None),
                text(format!("授權日期：{authorized}"))
                    .size(13)
                    .color(theme.secondary)
            ]
            .spacing(2)
            .width(Length::Fill),
            self.cx
                .look
                .icon_button(
                    if expanded {
                        Icon::ChevronDown
                    } else {
                        Icon::Ellipsis
                    },
                    if expanded { "收合" } else { "更多" },
                    message(AppsEvent::Expand(app.id.clone())),
                )
                .size(32.0, 18),
        ]
        .spacing(12)
        .align_y(Alignment::Center);
        let mut body = column![head].spacing(12);
        if expanded {
            if !app.description.is_empty() {
                body = body.push(form::heading(theme, "關於"));
                body = body.push(text(app.description.as_str()).size(14).color(theme.text));
            }
            let mut links = row![].spacing(8);
            for (label, url) in [
                ("服務條款", app.terms_url.as_ref()),
                ("隱私權政策", app.privacy_url.as_ref()),
            ] {
                if let Some(url) = url {
                    links = links.push(
                        action(
                            theme,
                            label,
                            Kind::Ghost,
                            Some(message(AppsEvent::Open(url.clone()))),
                        )
                        .small(),
                    );
                }
            }
            if app.terms_url.is_some() || app.privacy_url.is_some() {
                body = body.push(links);
            }
            let count = app.permissions.len();
            body = body.push(form::heading(
                theme,
                format!(
                    "權限：{count} {}",
                    if count == 1 {
                        "項已啟用"
                    } else {
                        "項已啟用"
                    }
                ),
            ));
            let mut permissions = column![].spacing(6);
            for permission in &app.permissions {
                permissions = permissions.push(
                    row![
                        self.cx.look.glyph(Icon::Check, 14, theme.secondary),
                        text(permission.as_str()).size(14).color(theme.text)
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                );
            }
            body = body.push(permissions);
            body = body.push(row![
                Space::new().width(Length::Fill),
                action(
                    theme,
                    if busy {
                        "正在取消授權…"
                    } else {
                        "取消授權"
                    },
                    Kind::Danger,
                    (!busy && !confirming)
                        .then(|| message(AppsEvent::Confirm(Some(app.id.clone())))),
                )
                .small()
            ]);
            if confirming {
                body = body.push(self.confirm(
                    "取消授權應用程式".to_owned(),
                    format!(
                        "此操作將移除你的 Discord 帳號與 {} 之間的連結",
                        app.name
                    ),
                    "取消授權",
                    (!busy).then(|| message(AppsEvent::Deauthorize(app.id.clone()))),
                ));
            }
        }
        form::padded(body)
    }

    /// The question Discord's client asks before unlinking or
    /// deauthorizing, in the card: its title, what it means, Cancel and
    /// the red button that does it.
    fn confirm(
        self,
        title: String,
        words: String,
        label: &'static str,
        sure: Option<Message>,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        column![
            text(title).size(16).font(SEMIBOLD).color(theme.text),
            form::note(theme, words),
            row![
                Space::new().width(Length::Fill),
                action(
                    theme,
                    "取消",
                    Kind::Ghost,
                    Some(message(AppsEvent::Confirm(None)))
                )
                .small(),
                action(theme, label, Kind::Danger, sure).small(),
            ]
            .spacing(8),
        ]
        .spacing(8)
        .into()
    }
}
