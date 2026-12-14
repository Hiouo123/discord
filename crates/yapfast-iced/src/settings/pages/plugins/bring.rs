//! Settings → Plugins → From another client: bringing plugins over from
//! Vencord, Equicord, Vesktop, Equibop or BetterDiscord, the way a browser
//! imports another's bookmarks.
//!
//! It is the person's own doing from start to end. The tab first says which
//! folders would be read and that they are only read; nothing is looked at
//! until Look for clients (or a folder they choose). The list that follows is
//! the review: a plugin ticked is installed from the marketplace at its
//! reviewed version, turned on and given the settings that line up, and a
//! feature Yapfast has itself is offered as its own switch. Closing the tab
//! forgets everything read (`Request::ForgetClients`); only the hint's close
//! and Advanced's switch that hides all of it are kept.

use std::collections::BTreeSet;

use iced::{
    Alignment, Color, Element, Length,
    widget::{Space, button, column, container, row, text},
};
use yapfast_core::plugins::bring::{self, Family, Found, Their};
use yapfast_core::plugins::page::{self, BringItem, BringRun, Catalog, Listing, Request};

use super::{PluginEvent, Tab, list_card, list_row, plugin_message, section};
use crate::app::Message;
use crate::controls::{self, Kind as ActionKind};
use crate::ctx::Cx;
use crate::fonts::BOLD;
use crate::form;
use crate::layout::Layout;
use crate::settings::pages::Pref;
use crate::settings::{Event, Page, Settings};
use crate::theme::Theme;

/// What the tab keeps while it is open: none of it is another client's
/// data, which the runtime holds until the tab closes.
#[derive(Debug, Default)]
pub struct BringPage {
    /// The client chosen from those found, by its place in the list.
    pub client: Option<usize>,
    /// Rows whose tick the person flipped from what it starts as (ticked when
    /// the plugin was on there), by [`key_port`] or [`key_built_in`].
    pub flipped: BTreeSet<String>,
    /// Groups whose fold the person flipped from how it starts (categories
    /// open, the rest shut).
    pub folds: BTreeSet<String>,
    /// "Also bring their settings" turned off.
    pub no_settings: bool,
    /// The box saying they understand what powerful plugins can do.
    pub powerful: bool,
    /// The built-in features turned on, as the summary lists them.
    pub built_ins_done: Vec<String>,
}

/// What the tab sends.
#[derive(Clone, Debug)]
pub enum BringEvent {
    /// The hint on Installed was closed.
    CloseHint,
    /// Advanced's switch: the tab and the hint show, or not.
    SetHidden(bool),
    Look,
    /// Opens the system's folder picker (`plugin_dialog`).
    ChooseFolder,
    Folder(std::path::PathBuf),
    Choose(usize),
    /// Back to the clients found.
    Clients,
    Tick(String),
    Fold(String),
    Settings(bool),
    Powerful(bool),
    Start,
    /// The summary's Done: everything read is forgotten.
    Finish,
    /// Opens the marketplace's page to ask for a port of this plugin.
    Ask(String),
}

fn bring_message(event: BringEvent) -> Message {
    plugin_message(PluginEvent::Bring(event))
}

/// A feature Yapfast has itself that another client gets from a plugin, and
/// the switch that turns it on: the same settings event its own switch
/// sends, so it takes effect at once. Only features checked in Yapfast's code
/// are here (`yapfast-work/plugin-import/BUILTINS.md` has each with its
/// cites, and those checked and found missing).
pub struct BuiltIn {
    pub names: &'static [(Family, &'static str)],
    /// What it is, as its own setting names it.
    pub what: &'static str,
    /// Where: the Settings page, or the part of the window.
    pub place: &'static str,
    /// What of the plugin Yapfast doesn't do, or nothing.
    pub partly: &'static str,
    /// The events that turn it on; `None` for one that is always on.
    pub turn: Option<fn() -> Vec<Event>>,
    /// Whether it is on already.
    pub on: fn(&Layout) -> bool,
}

const V: Family = Family::Vencord;
const E: Family = Family::Equicord;
const B: Family = Family::BetterDiscord;

fn always(_: &Layout) -> bool {
    true
}

fn cosmetics_off() -> Vec<Event> {
    use crate::settings::appearance::{Cosmetic, Event as Look};
    [
        Cosmetic::Decorations,
        Cosmetic::Nameplates,
        Cosmetic::Effects,
        Cosmetic::Frames,
        Cosmetic::ServerTags,
        Cosmetic::NameStyles,
    ]
    .into_iter()
    .map(|cosmetic| Event::Theme(Look::Profile(cosmetic, false)))
    .collect()
}

pub const BUILT_INS: &[BuiltIn] = &[
    BuiltIn {
        names: &[
            (V, "SilentTyping"),
            (E, "SilentTyping"),
            (B, "InvisibleTyping"),
        ],
        what: "讓其他人看到你正在輸入，已關閉",
        place: "設定 > 訊息",
        partly: "一個開關適用所有地方，沒有逐頻道清單",
        turn: Some(|| vec![Event::Pref(Pref::ShareTyping(false))]),
        on: |layout| layout.prefs.share_typing == Some(false),
    },
    BuiltIn {
        names: &[(V, "NoReplyMention"), (E, "NoReplyMention")],
        what: "提及你回覆的人，已關閉",
        place: "設定 > 訊息",
        partly: "一個預設值，沒有永遠提及的名單",
        turn: Some(|| vec![Event::Pref(Pref::ReplyPing(false))]),
        on: |layout| layout.prefs.reply_ping == Some(false),
    },
    BuiltIn {
        names: &[(V, "ClearURLs"), (E, "ClearURLs")],
        what: "移除你傳送的連結中的追蹤參數",
        place: "設定 > 訊息",
        partly: "Yapfast 自己的追蹤器清單，不是 ClearURLs 的規則",
        turn: Some(|| vec![Event::Pref(Pref::StripTracking(true))]),
        on: |layout| layout.prefs.strip_tracking.unwrap_or(true),
    },
    BuiltIn {
        names: &[
            (V, "ShowHiddenChannels"),
            (E, "ShowHiddenChannels"),
            (B, "ShowHiddenChannels"),
        ],
        what: "顯示你無法存取的頻道",
        place: "設定 > Discord",
        partly: "會顯示為鎖定，無法閱讀內容",
        turn: Some(|| vec![Event::Pref(Pref::ShowHiddenChannels(true))]),
        on: |layout| layout.prefs.show_hidden_channels,
    },
    BuiltIn {
        names: &[
            (V, "NoBlockedMessages"),
            (E, "NoBlockedMessages"),
            (B, "RemoveBlockedUsers"),
        ],
        what: "隱藏你封鎖的人的訊息",
        place: "設定 > Discord",
        partly: "",
        turn: Some(|| vec![Event::Pref(Pref::HideBlocked(true))]),
        on: |layout| layout.hide_blocked,
    },
    BuiltIn {
        names: &[(V, "AlwaysAnimate"), (E, "AlwaysAnimate")],
        what: "播放 GIF、表情符號和貼圖：永遠",
        place: "設定 > 協助工具",
        partly: "",
        turn: Some(|| vec![Event::Pref(Pref::Animate(1))]),
        on: |layout| layout.prefs.animate == crate::layout::Animate::Always,
    },
    BuiltIn {
        names: &[(E, "Declutter")],
        what: "個人資料裝飾、名牌、特效、相框、伺服器標籤和名稱樣式，已關閉",
        place: "設定 > 外觀",
        partly: "",
        turn: Some(cosmetics_off),
        on: |layout| {
            let prefs = &layout.prefs;
            [
                prefs.decorations,
                prefs.nameplates,
                prefs.profile_effects,
                prefs.profile_frames,
                prefs.server_tags,
                prefs.name_styles,
            ]
            .iter()
            .all(|on| *on == Some(false))
        },
    },
    BuiltIn {
        names: &[(B, "ChannelsPreview")],
        what: "偷看頻道（在頻道上按住 Alt）",
        place: "設定 > 訊息",
        partly: "",
        turn: Some(|| vec![Event::Pref(Pref::PeekChannels(true))]),
        on: |layout| layout.peek_channels,
    },
    BuiltIn {
        names: &[
            (V, "ShowConnections"),
            (E, "ShowConnections"),
            (B, "ShowConnections"),
        ],
        what: "在個人資料卡上顯示連結帳號",
        place: "設定 > 外觀",
        partly: "",
        turn: Some(|| {
            vec![Event::Theme(
                crate::settings::appearance::Event::CardConnections(true),
            )]
        }),
        on: |layout| layout.prefs.card_connections,
    },
    BuiltIn {
        names: &[(V, "PinDMs"), (E, "PinDMs"), (B, "PinDMs")],
        what: "從選單釘選私訊",
        place: "私訊清單",
        partly: "釘選保持順序，沒有分類",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[
            (V, "VolumeBooster"),
            (E, "VolumeBooster"),
            (B, "BetterVolume"),
        ],
        what: "個人和直播音量最高 400%",
        place: "通話中",
        partly: "",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[(V, "WhoReacted"), (E, "WhoReacted")],
        what: "誰做出了反應，懸停時和在「查看反應」中",
        place: "訊息",
        partly: "顯示名稱，不是一排頭像",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[
            (V, "PlatformIndicators"),
            (E, "PlatformIndicators"),
            (B, "PlatformIndicators"),
        ],
        what: "只用手機的人狀態上顯示手機圖示",
        place: "成員清單、私訊和個人資料",
        partly: "只顯示手機",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[(V, "AlwaysTrust"), (E, "AlwaysTrust")],
        what: "開啟連結時不詢問不受信任的網站",
        place: "連結",
        partly: "文字不是網址本身的連結仍會詢問",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[(V, "GifPaste"), (E, "GifPaste")],
        what: "按住 Shift 點擊 GIF，把它的連結放進訊息",
        place: "GIF 選擇器",
        partly: "",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[(V, "SilentMessageToggle"), (E, "SilentMessageToggle")],
        what: "訊息開頭加上 @silent 就不會通知對方",
        place: "訊息輸入框",
        partly: "用打字的，沒有按鈕",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[
            (V, "TypingIndicator"),
            (E, "TypingIndicator"),
            (B, "ChannelTypingIndicator"),
        ],
        what: "私訊清單中私訊的輸入中圓點",
        place: "私訊清單",
        partly: "只限私訊，不含伺服器頻道",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[(E, "MediaPlaybackSpeed")],
        what: "語音訊息上的速度按鈕",
        place: "語音訊息",
        partly: "只限語音訊息，不含影片",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[(E, "MicLoopbackTester")],
        what: "含噪音抑制的麥克風測試",
        place: "設定 > 語音與視訊",
        partly: "",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[(B, "DoNotTrack")],
        what: "不傳送分析資料或當機報告",
        place: "整個 Yapfast",
        partly: "",
        turn: None,
        on: always,
    },
    BuiltIn {
        names: &[(V, "FriendsSince")],
        what: "完整個人資料上的成為好友日期",
        place: "個人資料",
        partly: "只在完整個人資料，不在小卡片上",
        turn: None,
        on: always,
    },
];

pub fn key_port(id: &str) -> String {
    format!("port:{id}")
}

pub fn key_built_in(index: usize) -> String {
    format!("built-in:{index}")
}

/// One of their plugins, and what it is here.
pub struct Row<'f> {
    pub their: &'f Their,
    pub is: Is<'f>,
}

pub enum Is<'f> {
    Port(&'f Listing),
    BuiltIn(usize),
    Missing,
}

/// Their plugins, each matched to a port, a built-in feature or nothing. Two
/// of theirs that are one port here are one row: the one that was on.
pub fn plan<'f>(found: &'f Found, listings: &'f [Listing]) -> Vec<Row<'f>> {
    let ports: Vec<&Listing> = listings
        .iter()
        .filter(|listing| listing.kind == page::Kind::Plugin)
        .collect();
    let candidates: Vec<bring::Candidate<'_>> = ports
        .iter()
        .map(|listing| bring::Candidate {
            originals: &listing.ported_from,
            spec: listing.import.as_deref(),
            name: &listing.name,
        })
        .collect();
    let natives: Vec<bring::Native<'_>> = BUILT_INS
        .iter()
        .map(|built_in| bring::Native {
            names: built_in.names,
        })
        .collect();
    let mut rows: Vec<Row<'f>> = Vec::new();
    for their in &found.plugins {
        let is = match bring::find(&their.name, found.family, &candidates, &natives) {
            bring::Match::Port(index) => Is::Port(ports[index]),
            bring::Match::BuiltIn(index) => Is::BuiltIn(index),
            bring::Match::Missing => Is::Missing,
        };
        let twin = rows.iter().position(|row| match (&row.is, &is) {
            (Is::Port(a), Is::Port(b)) => a.id == b.id,
            (Is::BuiltIn(a), Is::BuiltIn(b)) => a == b,
            _ => false,
        });
        match twin {
            Some(at) => {
                if their.enabled && !rows[at].their.enabled {
                    rows[at].their = their;
                }
            }
            None => rows.push(Row { their, is }),
        }
    }
    rows
}

impl BringPage {
    /// A row's tick: on when the plugin was on there, unless flipped; a
    /// built-in that is on already, or always on, has none.
    fn ticked(&self, key: &str, starts: bool) -> bool {
        starts != self.flipped.contains(key)
    }

    fn open(&self, key: &str, starts: bool) -> bool {
        starts != self.folds.contains(key)
    }
}

/// What a row starts as: ticked when it was on there, and for a built-in
/// only when it can be switched and isn't on yet.
fn starts_ticked(row: &Row<'_>, layout: &Layout) -> bool {
    match row.is {
        Is::Port(_) => row.their.enabled,
        Is::BuiltIn(index) => {
            let built_in = &BUILT_INS[index];
            row.their.enabled && built_in.turn.is_some() && !(built_in.on)(layout)
        }
        Is::Missing => false,
    }
}

impl Settings {
    pub(in crate::settings) fn bring_event(&mut self, event: BringEvent, cx: &mut Cx<'_>) {
        match event {
            BringEvent::CloseHint => {
                cx.layout.plugin_bring_hint_closed = true;
                cx.keep("plugin_bring_hint_closed", true);
            }
            BringEvent::SetHidden(hidden) => {
                cx.layout.plugin_bring_hidden = hidden;
                cx.keep("plugin_bring_hidden", hidden);
                if hidden {
                    self.forget_clients(cx);
                }
            }
            BringEvent::Look => cx.plugin_request(Request::LookForClients),
            BringEvent::ChooseFolder => {}
            BringEvent::Folder(path) => {
                cx.plugin_request(Request::ReadClientFolder(path));
                // A folder chosen is the one client: straight to its list, or
                // back to the start, which says why it gave nothing.
                self.plugins.bring = BringPage {
                    client: Some(0),
                    ..BringPage::default()
                };
            }
            BringEvent::Choose(index) => {
                self.plugins.bring = BringPage {
                    client: Some(index),
                    ..BringPage::default()
                };
            }
            BringEvent::Clients => self.plugins.bring = BringPage::default(),
            BringEvent::Tick(key) => {
                if !self.plugins.bring.flipped.remove(&key) {
                    self.plugins.bring.flipped.insert(key);
                }
            }
            BringEvent::Fold(key) => {
                if !self.plugins.bring.folds.remove(&key) {
                    self.plugins.bring.folds.insert(key);
                }
            }
            BringEvent::Settings(on) => self.plugins.bring.no_settings = !on,
            BringEvent::Powerful(on) => self.plugins.bring.powerful = on,
            BringEvent::Start => self.bring_start(cx),
            BringEvent::Finish => {
                self.forget_clients(cx);
                self.plugins.tab = Tab::Installed;
            }
            BringEvent::Ask(name) => crate::browser::open(&ask_url(&name)),
        }
        self.plugins.forget();
    }

    fn forget_clients(&mut self, cx: &mut Cx<'_>) {
        self.plugins.bring = BringPage::default();
        cx.plugin_request(Request::ForgetClients);
    }

    /// Bring pressed: the built-ins ticked are switched on here, at once, and
    /// the ports ticked go to the runtime with the settings their maps make
    /// of theirs.
    fn bring_start(&mut self, cx: &mut Cx<'_>) {
        let view = self.plugins.view(&cx.client.app);
        let (Some(found), Some(index), Catalog::Ready(listings)) = (
            view.bring.found.as_deref(),
            self.plugins.bring.client,
            &view.catalog,
        ) else {
            return;
        };
        let Some(client) = found.get(index) else {
            return;
        };
        let rows = plan(client, listings);
        let mut items = Vec::new();
        let mut events = Vec::new();
        let mut built_ins_done = Vec::new();
        for row in &rows {
            match row.is {
                Is::Port(listing) => {
                    if !self
                        .plugins
                        .bring
                        .ticked(&key_port(&listing.id), starts_ticked(row, cx.layout))
                    {
                        continue;
                    }
                    let brought = if self.plugins.bring.no_settings {
                        bring::Brought::default()
                    } else {
                        bring::translate(
                            listing.import.as_deref(),
                            client.family,
                            &row.their.settings,
                        )
                    };
                    let mut unknown = brought.unknown;
                    unknown.extend(brought.dropped);
                    items.push(BringItem {
                        id: listing.id.clone(),
                        name: listing.name.clone(),
                        theirs: row.their.name.clone(),
                        settings: brought.values,
                        unknown,
                    });
                }
                Is::BuiltIn(at) => {
                    let built_in = &BUILT_INS[at];
                    let Some(turn) = built_in.turn else {
                        continue;
                    };
                    if !self
                        .plugins
                        .bring
                        .ticked(&key_built_in(at), starts_ticked(row, cx.layout))
                    {
                        continue;
                    }
                    events.extend(turn());
                    built_ins_done.push(format!("{} ({})", built_in.what, built_in.place));
                }
                Is::Missing => {}
            }
        }
        for event in events {
            // Their tasks are the switches' own (none for these): nothing
            // waits on them.
            drop(self.update(event, cx));
        }
        self.plugins.bring.built_ins_done = built_ins_done;
        let powerful = self.plugins.bring.powerful;
        cx.plugin_request(Request::Bring { items, powerful });
    }
}

/// Where a person asks for a plugin to be ported: a new issue on the
/// marketplace's repository, titled for it.
fn ask_url(name: &str) -> String {
    let title: String = format!("Port request: {name}")
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect();
    format!(
        "{}/issues/new?title={title}",
        yapfast_core::plugins::marketplace::REGISTRY
    )
}

impl<'a> Page<'a> {
    /// Installed's hint, until it's closed or the whole of it is hidden. It
    /// says nothing of what is on this computer: nothing has been looked at.
    pub(super) fn bring_hint(self, theme: &Theme) -> Option<Element<'a, Message>> {
        let layout = self.cx.layout;
        if layout.plugin_bring_hint_closed || layout.plugin_bring_hidden {
            return None;
        }
        let look = self.cx.look;
        let words = column![
            text("從 Vencord、Equicord 或 BetterDiscord 過來的嗎？")
                .size(15)
                .font(BOLD)
                .color(theme.text),
            form::note(
                theme,
                "把你的外掛帶過來。在你同意之前不會讀取任何東西。",
            ),
        ]
        .spacing(4)
        .width(Length::Fill);
        let body = row![
            look.glyph(crate::pictures::Icon::Plugins, 24, theme.secondary),
            words,
            controls::action(
                theme,
                "帶過來",
                ActionKind::Primary,
                Some(plugin_message(PluginEvent::Tab(Tab::FromClient))),
            )
            .small(),
            look.icon_button(
                crate::pictures::Icon::X,
                "關閉",
                bring_message(BringEvent::CloseHint),
            )
            .size(28.0, 16),
        ]
        .spacing(12)
        .align_y(Alignment::Center);
        Some(form::card(theme, body))
    }

    /// Advanced's switch for all of it.
    pub(super) fn bring_switch(self) -> Element<'a, Message> {
        let shown = !self.cx.layout.plugin_bring_hidden;
        section(
            self.cx.look.theme,
            "其他用戶端",
            [form::switch(
                "提供從其他用戶端帶入外掛",
                shown,
                Some(bring_message(BringEvent::SetHidden(shown))),
            )
            .description(
                "「從其他用戶端」分頁和它在「已安裝」上的提示。Yapfast 絕不會自行查看\
                 其他用戶端的資料夾：只有當你在那裡按下「尋找用戶端」時才會。",
            )
            .view(self.cx.look)],
        )
    }

    pub(super) fn bring_tab(
        self,
        theme: &'a Theme,
        view: &page::View,
    ) -> Vec<Element<'a, Message>> {
        if let BringRun::Working { done, total, name } = &view.bring.run {
            return vec![form::card(
                theme,
                form::group([
                    form::heading(theme, "正在帶入你的外掛"),
                    form::note(theme, format!("{name}（第 {} 個，共 {total} 個）⋯⋯", done + 1)),
                    form::note(
                        theme,
                        "每個都來自市集，使用其維護者審查過的版本。",
                    ),
                ]),
            )];
        }
        if let BringRun::Done(done) = &view.bring.run {
            return self.bring_summary(theme, view, done);
        }
        let found = view.bring.found.as_deref();
        match (found, self.s.plugins.bring.client) {
            (Some(found), Some(index)) if index < found.len() => {
                self.bring_list(theme, view, &found[index])
            }
            (Some(found), _) => self.bring_clients(theme, view, found),
            (None, _) => self.bring_intro(theme, view),
        }
    }

    /// Before anything is read: what pressing Look for clients will read,
    /// and the promise that it only reads.
    fn bring_intro(self, theme: &Theme, view: &page::View) -> Vec<Element<'a, Message>> {
        let look = self.cx.look;
        let folders = bring::places(&bring::Env::current());
        let key = "folders";
        let open = self.s.plugins.bring.open(key, false);
        let mut list = column![fold_head(
            look,
            "它會讀取哪些資料夾",
            folders.len().to_string(),
            open,
            key,
        )]
        .spacing(8);
        if open {
            for place in &folders {
                list = list.push(
                    row![
                        text(place.client.clone())
                            .size(13)
                            .color(theme.text)
                            .width(Length::Fixed(200.0)),
                        text(place.folder.display().to_string())
                            .size(13)
                            .color(theme.muted)
                            .wrapping(text::Wrapping::WordOrGlyph),
                    ]
                    .spacing(12),
                );
            }
        }
        let mut parts = vec![form::card(
            theme,
            form::group([
                form::heading(theme, "從其他用戶端帶入外掛"),
                text(
                    "Yapfast 可以讀取你在 Vencord、Equicord、Vesktop、Equibop\
                     或 BetterDiscord 使用哪些外掛，並開啟它自己的對應版本，設定也會在\
                     意思相同時一併帶過來。",
                )
                .size(14)
                .color(theme.secondary)
                .into(),
                form::note(
                    theme,
                    "當你按下「尋找用戶端」，Yapfast 只會讀取那些用戶端的外掛\
                     清單和外掛設定。它只會讀取：不會更改它們資料夾中的任何東西，\
                     沒有任何資料離開這台電腦，離開這個分頁後，讀到的內容也\
                     不會被保留。",
                ),
                list.into(),
                row![
                    controls::action(
                        theme,
                        "尋找用戶端",
                        ActionKind::Primary,
                        Some(bring_message(BringEvent::Look)),
                    ),
                    controls::action(
                        theme,
                        "我自己選擇資料夾",
                        ActionKind::Plain,
                        Some(bring_message(BringEvent::ChooseFolder)),
                    ),
                ]
                .spacing(8)
                .wrap()
                .vertical_spacing(8)
                .into(),
            ]),
        )];
        if let Some(problem) = &view.bring.problem {
            parts.push(form::note_in(problem.clone(), theme.danger));
        }
        parts
    }

    /// The clients found, each with what it has on, to choose one.
    fn bring_clients(
        self,
        theme: &Theme,
        view: &page::View,
        found: &[Found],
    ) -> Vec<Element<'a, Message>> {
        let mut parts = Vec::new();
        if let Some(problem) = &view.bring.problem {
            parts.push(form::note_in(problem.clone(), theme.danger));
        }
        let again = row![
            controls::action(
                theme,
                "再次尋找",
                ActionKind::Plain,
                Some(bring_message(BringEvent::Look)),
            )
            .small(),
            controls::action(
                theme,
                "我自己選擇資料夾",
                ActionKind::Plain,
                Some(bring_message(BringEvent::ChooseFolder)),
            )
            .small(),
        ]
        .spacing(8);
        if found.is_empty() {
            parts.push(form::card(
                theme,
                form::group([
                    form::heading(theme, "找不到用戶端"),
                    form::note(
                        theme,
                        "那些資料夾裡都沒有 Vencord、Equicord 或 BetterDiscord 外掛。\
                         可攜版或搬移過的安裝可以手動選擇它的資料夾。",
                    ),
                    again.into(),
                ]),
            ));
            return parts;
        }
        parts.push(form::heading(
            theme,
            format!("找到的用戶端 \u{b7} {}", found.len()),
        ));
        let rows = found
            .iter()
            .enumerate()
            .map(|(index, client)| {
                let words = column![
                    text(client.client.clone())
                        .size(15)
                        .font(BOLD)
                        .color(theme.text),
                    text(format!(
                        "{} 個開啟，{} 個關閉",
                        client.enabled(),
                        client.plugins.len() - client.enabled()
                    ))
                    .size(13)
                    .color(theme.secondary),
                    text(client.folder.display().to_string())
                        .size(12)
                        .color(theme.muted)
                        .wrapping(text::Wrapping::WordOrGlyph),
                ]
                .spacing(4);
                list_row(
                    words,
                    Some(
                        controls::action(
                            theme,
                            "選擇",
                            ActionKind::Primary,
                            Some(bring_message(BringEvent::Choose(index))),
                        )
                        .small()
                        .into(),
                    ),
                )
            })
            .collect();
        parts.push(list_card(theme, rows));
        parts.push(again.into());
        parts
    }

    /// One client's plugins as a checklist: built-in features, then the ports
    /// by the marketplace's categories, then those that were off there and
    /// those not available yet, each group folding down in place.
    fn bring_list(
        self,
        theme: &'a Theme,
        view: &page::View,
        client: &Found,
    ) -> Vec<Element<'a, Message>> {
        let look = self.cx.look;
        let layout = self.cx.layout;
        let state = &self.s.plugins.bring;
        let back = controls::action(
            theme,
            "用戶端",
            ActionKind::Ghost,
            Some(bring_message(BringEvent::Clients)),
        )
        .icon(look.icon(
            crate::pictures::Icon::ChevronLeft,
            16,
            crate::theme::rgb(theme.secondary),
        ))
        .small();
        let mut parts: Vec<Element<'a, Message>> = vec![
            column![
                back,
                row![
                    text(format!("來自 {}", client.client))
                        .size(24)
                        .font(BOLD)
                        .color(theme.text),
                    text(client.folder.display().to_string())
                        .size(13)
                        .color(theme.muted)
                        .wrapping(text::Wrapping::WordOrGlyph),
                ]
                .spacing(12)
                .align_y(Alignment::Center)
                .wrap(),
            ]
            .spacing(8)
            .into(),
        ];
        let listings = match &view.catalog {
            Catalog::Ready(listings) => listings,
            Catalog::Failed(error) => {
                parts.push(form::note(
                    theme,
                    format!("無法讀取市集，所以無法配對任何東西：{error}"),
                ));
                return parts;
            }
            Catalog::Unloaded | Catalog::Loading => {
                parts.push(form::note(theme, "正在讀取市集⋯⋯"));
                return parts;
            }
        };
        let rows = plan(client, listings);
        let ports_on: Vec<&Row<'_>> = rows
            .iter()
            .filter(|row| matches!(row.is, Is::Port(_)) && row.their.enabled)
            .collect();
        let ports_off: Vec<&Row<'_>> = rows
            .iter()
            .filter(|row| matches!(row.is, Is::Port(_)) && !row.their.enabled)
            .collect();
        let built_ins: Vec<&Row<'_>> = rows
            .iter()
            .filter(|row| matches!(row.is, Is::BuiltIn(_)) && row.their.enabled)
            .collect();
        let missing_on: Vec<&Row<'_>> = rows
            .iter()
            .filter(|row| matches!(row.is, Is::Missing) && row.their.enabled)
            .collect();
        let missing_off = rows
            .iter()
            .filter(|row| matches!(row.is, Is::Missing) && !row.their.enabled)
            .count();
        parts.push(form::note(
            theme,
            format!(
                "{} 個在 {} 中開啟的外掛裡：{} 個在市集中，{} 個已內建於 Yapfast，\
                 {} 個尚無法使用。勾選的會被帶過來。",
                ports_on.len() + built_ins.len() + missing_on.len(),
                client.client,
                ports_on.len(),
                built_ins.len(),
                missing_on.len(),
            ),
        ));
        let settings_too = !state.no_settings;
        let port_row = |row: &Row<'_>| -> Element<'a, Message> {
            let Is::Port(listing) = row.is else {
                return Space::new().into();
            };
            let key = key_port(&listing.id);
            let ticked = state.ticked(&key, starts_ticked(row, layout));
            let installed = view.plugin(&listing.id);
            let mut sub = format!("{} 中的 {}", client.client, row.their.name);
            match installed {
                Some(plugin) if plugin.enabled => sub.push_str(" \u{b7} 在 Yapfast 中已開啟"),
                Some(_) => sub.push_str(" \u{b7} 已安裝，關閉中"),
                None => {}
            }
            let mut words = column![
                text(listing.name.clone())
                    .size(15)
                    .font(BOLD)
                    .color(theme.text),
                text(sub).size(12).color(theme.muted),
            ]
            .spacing(2)
            .width(Length::Fill);
            if page::has_powerful(&listing.capabilities) {
                words = words.push(
                    text("要求強力權限")
                        .size(12)
                        .color(theme.danger),
                );
            }
            let brought = settings_too
                .then(|| {
                    bring::translate(
                        listing.import.as_deref(),
                        client.family,
                        &row.their.settings,
                    )
                })
                .filter(|brought| !brought.values.is_empty());
            let end: Element<'a, Message> = match brought {
                Some(brought) => text(match brought.values.len() {
                    1 => "1 項設定".to_owned(),
                    n => format!("{n} 項設定"),
                })
                .size(12)
                .color(theme.muted)
                .into(),
                None => Space::new().into(),
            };
            tick_row(
                look,
                ticked,
                words.into(),
                end,
                bring_message(BringEvent::Tick(key)),
            )
        };
        if !built_ins.is_empty() {
            let rows: Vec<Element<'a, Message>> = built_ins
                .iter()
                .map(|row| {
                    let Is::BuiltIn(at) = row.is else {
                        return Space::new().into();
                    };
                    let built_in = &BUILT_INS[at];
                    let on = (built_in.on)(layout);
                    let mut words = column![
                        text(row.their.name.clone())
                            .size(15)
                            .font(BOLD)
                            .color(theme.text),
                        text(format!(
                            "Yapfast 已內建此功能：{}（{}）",
                            built_in.what, built_in.place
                        ))
                        .size(12)
                        .color(theme.secondary),
                    ]
                    .spacing(2)
                    .width(Length::Fill);
                    if !built_in.partly.is_empty() {
                        words = words.push(
                            text(format!("不完全相同：{}。", built_in.partly))
                                .size(12)
                                .color(theme.muted),
                        );
                    }
                    if built_in.turn.is_none() || on {
                        let said = if built_in.turn.is_none() {
                            "永遠開啟"
                        } else {
                            "已開啟"
                        };
                        // Lined up with the rows that have a box.
                        return row![
                            Space::new().width(18),
                            words,
                            text(said).size(12).color(theme.muted),
                        ]
                        .spacing(12)
                        .align_y(Alignment::Center)
                        .into();
                    }
                    let key = key_built_in(at);
                    let ticked = state.ticked(&key, starts_ticked(row, layout));
                    tick_row(
                        look,
                        ticked,
                        words.into(),
                        text("開啟它").size(12).color(theme.muted).into(),
                        bring_message(BringEvent::Tick(key)),
                    )
                })
                .collect();
            parts.push(section(
                theme,
                "已內建於 YAPFAST",
                [list_card(theme, rows)],
            ));
        }
        for category in categories(listings) {
            let group: Vec<&&Row<'_>> = ports_on
                .iter()
                .filter(|row| matches!(row.is, Is::Port(listing) if group_name(listing).eq_ignore_ascii_case(category)))
                .collect();
            if group.is_empty() {
                continue;
            }
            let key = format!("category:{category}");
            let open = state.open(&key, true);
            let ticked = group
                .iter()
                .filter(|row| {
                    let Is::Port(listing) = row.is else {
                        return false;
                    };
                    state.ticked(&key_port(&listing.id), starts_ticked(row, layout))
                })
                .count();
            let mut body = vec![fold_head(
                look,
                &category.to_uppercase(),
                format!("{ticked} / {}", group.len()),
                open,
                &key,
            )];
            if open {
                body.push(list_card(
                    theme,
                    group.iter().map(|row| port_row(row)).collect(),
                ));
            }
            parts.push(form::group(body));
        }
        if !ports_off.is_empty() {
            let key = "off";
            let open = state.open(key, false);
            let mut body = vec![fold_head(
                look,
                &format!("在 {} 中關閉", client.client),
                ports_off.len().to_string(),
                open,
                key,
            )];
            if open {
                body.push(list_card(
                    theme,
                    ports_off.iter().map(|row| port_row(row)).collect(),
                ));
            }
            parts.push(form::group(body));
        }
        if !missing_on.is_empty() {
            let key = "missing";
            let open = state.open(key, false);
            let mut body = vec![fold_head(
                look,
                "尚無法使用",
                missing_on.len().to_string(),
                open,
                key,
            )];
            if open {
                let mut rows: Vec<Element<'a, Message>> = missing_on
                    .iter()
                    .map(|row| {
                        let words = column![
                            text(row.their.name.clone()).size(15).color(theme.muted),
                            text("尚無法使用").size(12).color(theme.muted),
                        ]
                        .spacing(2);
                        list_row(
                            words,
                            Some(
                                controls::action(
                                    theme,
                                    "請求支援",
                                    ActionKind::Ghost,
                                    Some(bring_message(BringEvent::Ask(row.their.name.clone()))),
                                )
                                .small()
                                .into(),
                            ),
                        )
                    })
                    .collect();
                if missing_off > 0 {
                    rows.push(form::note(
                        theme,
                        format!("另外還有 {missing_off} 個在 {} 中是關閉的。", client.client),
                    ));
                }
                body.push(list_card(theme, rows));
            }
            parts.push(form::group(body));
        }
        parts.push(form::card(
            theme,
            form::switch(
                "也帶入它們的設定",
                settings_too,
                Some(bring_message(BringEvent::Settings(!settings_too))),
            )
            .description(
                "在 Yapfast 中意思相同的設定會被帶過來。不相同的會在之後列出，\
                 其餘的則維持 Yapfast 的預設值。",
            )
            .view(look),
        ));
        // What will be brought, and whether any of it needs the person's word
        // about powerful permissions.
        let chosen_ports: Vec<&Listing> = rows
            .iter()
            .filter_map(|row| match row.is {
                Is::Port(listing)
                    if state.ticked(&key_port(&listing.id), starts_ticked(row, layout)) =>
                {
                    Some(listing)
                }
                _ => None,
            })
            .collect();
        let chosen_built_ins = rows
            .iter()
            .filter(|row| match row.is {
                Is::BuiltIn(at) => {
                    BUILT_INS[at].turn.is_some()
                        && !(BUILT_INS[at].on)(layout)
                        && state.ticked(&key_built_in(at), starts_ticked(row, layout))
                }
                _ => false,
            })
            .count();
        let powerful: Vec<&str> = chosen_ports
            .iter()
            .filter(|listing| page::has_powerful(&listing.capabilities))
            .map(|listing| listing.name.as_str())
            .collect();
        if !powerful.is_empty() {
            let danger = theme.danger;
            let confirmed = state.powerful;
            let box_body = column![
                text(format!("強力權限：{}", powerful.join("、")))
                    .size(14)
                    .font(BOLD)
                    .color(danger),
                text(
                    "它們能突破其他外掛所在的沙盒。只有在「進階」中開啟強力外掛時\
                     才會運作，而且每個外掛第一次使用時都會再問你一次。\
                     ",
                )
                .size(12)
                .color(theme.secondary),
                row![
                    form::toggle(
                        theme,
                        confirmed,
                        Some(bring_message(BringEvent::Powerful(!confirmed)))
                    ),
                    text("我了解這些外掛將能夠做什麼")
                        .size(13)
                        .color(theme.text),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ]
            .spacing(6);
            parts.push(
                container(box_body)
                    .padding(12)
                    .width(Length::Fill)
                    .style(move |_| {
                        container::Style::default()
                            .background(Color { a: 0.12, ..danger })
                            .border(iced::Border {
                                color: danger,
                                width: 1.0,
                                radius: 8.0.into(),
                            })
                    })
                    .into(),
            );
        }
        let count = chosen_ports.len() + chosen_built_ins;
        let ready = count > 0 && (powerful.is_empty() || state.powerful);
        parts.push(
            row![
                controls::action(
                    theme,
                    match count {
                        0 => "帶過來".to_owned(),
                        1 => "帶入 1 個".to_owned(),
                        n => format!("帶入 {n} 個"),
                    },
                    ActionKind::Primary,
                    ready.then(|| bring_message(BringEvent::Start)),
                ),
                form::note(
                    theme,
                    "每個外掛都會從市集安裝其維護者審查過的版本，並開啟。\
                     ",
                ),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .into(),
        );
        parts
    }

    /// After bringing: what came over, with the settings that did and didn't,
    /// and what didn't come over, with why.
    fn bring_summary(
        self,
        theme: &'a Theme,
        view: &page::View,
        done: &[page::Brought],
    ) -> Vec<Element<'a, Message>> {
        let look = self.cx.look;
        let state = &self.s.plugins.bring;
        let client = view
            .bring
            .found
            .as_deref()
            .zip(state.client)
            .and_then(|(found, index)| found.get(index));
        let name = client.map_or("其他用戶端", |client| client.client.as_str());
        let mut parts: Vec<Element<'a, Message>> = vec![
            text(format!("已從 {name} 帶入"))
                .size(24)
                .font(BOLD)
                .color(theme.text)
                .into(),
        ];
        let came: Vec<&page::Brought> = done
            .iter()
            .filter(|brought| brought.result.is_ok())
            .collect();
        let failed: Vec<&page::Brought> = done
            .iter()
            .filter(|brought| brought.result.is_err())
            .collect();
        let mut rows: Vec<Element<'a, Message>> = came
            .iter()
            .map(|brought| {
                let key = format!("done:{}", brought.id);
                let open = state.open(&key, false);
                let first = if brought.already {
                    "原本已安裝，現在已開啟".to_owned()
                } else {
                    "已安裝並開啟".to_owned()
                };
                let settings = match brought.applied.len() {
                    0 => "其設定為 Yapfast 的預設值".to_owned(),
                    1 => "帶入了 1 項設定".to_owned(),
                    n => format!("帶入了 {n} 項設定"),
                };
                let left = brought.unknown.len() + brought.refused.len();
                let mut words = column![
                    text(brought.name.clone())
                        .size(15)
                        .font(BOLD)
                        .color(theme.text),
                    text(format!("{first}，{settings}"))
                        .size(12)
                        .color(theme.secondary),
                ]
                .spacing(2)
                .width(Length::Fill);
                if left > 0 {
                    words = words.push(fold_head(
                        look,
                        "沒有帶過來的項目",
                        left.to_string(),
                        open,
                        &key,
                    ));
                    if open {
                        if !brought.unknown.is_empty() {
                            words = words.push(
                                text(format!("這裡沒有對應項目：{}", brought.unknown.join("、")))
                                    .size(12)
                                    .color(theme.muted)
                                    .wrapping(text::Wrapping::WordOrGlyph),
                            );
                        }
                        for (key, why) in &brought.refused {
                            words = words.push(
                                text(format!("{key}：{why}"))
                                    .size(12)
                                    .color(theme.muted)
                                    .wrapping(text::Wrapping::WordOrGlyph),
                            );
                        }
                    }
                }
                list_row(
                    words,
                    Some(
                        controls::action(
                            theme,
                            "開啟",
                            ActionKind::Plain,
                            Some(plugin_message(PluginEvent::Open(brought.id.clone()))),
                        )
                        .small()
                        .into(),
                    ),
                )
            })
            .collect();
        rows.extend(state.built_ins_done.iter().map(|what| {
            column![
                text("已內建於 Yapfast")
                    .size(15)
                    .font(BOLD)
                    .color(theme.text),
                text(format!("已開啟：{what}"))
                    .size(12)
                    .color(theme.secondary),
            ]
            .spacing(2)
            .into()
        }));
        if !rows.is_empty() {
            parts.push(section(
                theme,
                "已帶入",
                [
                    form::heading(theme, format!("{} \u{b7} 已開啟", rows.len())),
                    list_card(theme, rows),
                ],
            ));
        }
        let mut missing: Vec<Element<'a, Message>> = failed
            .iter()
            .map(|brought| {
                let why = brought.result.as_ref().err().cloned().unwrap_or_default();
                column![
                    text(brought.name.clone())
                        .size(15)
                        .font(BOLD)
                        .color(theme.text),
                    text(format!("未安裝：{why}"))
                        .size(12)
                        .color(theme.danger)
                        .wrapping(text::Wrapping::WordOrGlyph),
                ]
                .spacing(2)
                .into()
            })
            .collect();
        if let (Some(client), Catalog::Ready(listings)) = (client, &view.catalog) {
            let names: Vec<String> = plan(client, listings)
                .iter()
                .filter(|row| matches!(row.is, Is::Missing) && row.their.enabled)
                .map(|row| row.their.name.clone())
                .collect();
            if !names.is_empty() {
                missing.push(
                    column![
                        text("尚無法使用")
                            .size(15)
                            .font(BOLD)
                            .color(theme.text),
                        text(names.join(", "))
                            .size(12)
                            .color(theme.muted)
                            .wrapping(text::Wrapping::WordOrGlyph),
                    ]
                    .spacing(2)
                    .into(),
                );
            }
        }
        if !missing.is_empty() {
            parts.push(section(
                theme,
                "未帶入",
                [list_card(theme, missing)],
            ));
        }
        parts.push(form::note(
            theme,
            format!("{name} 資料夾中的任何東西都沒有被更改，按下「完成」後，從中讀取的內容也不會被保留。"),
        ));
        parts.push(
            controls::action(
                theme,
                "完成",
                ActionKind::Primary,
                Some(bring_message(BringEvent::Finish)),
            )
            .into(),
        );
        parts
    }
}

/// A row with a checkbox at its start, flipped by a click anywhere on it.
fn tick_row<'a>(
    look: crate::look::Look<'a>,
    ticked: bool,
    words: Element<'a, Message>,
    end: Element<'a, Message>,
    message: Message,
) -> Element<'a, Message> {
    button(
        row![look.checkbox(ticked, false), words, end]
            .spacing(12)
            .align_y(Alignment::Center),
    )
    .padding(0)
    .width(Length::Fill)
    .on_press(message)
    .style(|_, _| button::Style::default())
    .into()
}

/// A group's heading that folds what's under it down in place: its name, a
/// count, and a chevron pointing down while shut and up while open.
fn fold_head<'a>(
    look: crate::look::Look<'a>,
    label: &str,
    count: String,
    open: bool,
    key: &str,
) -> Element<'a, Message> {
    let theme = look.theme;
    button(
        row![
            text(format!("{label} \u{b7} {count}"))
                .size(12)
                .font(BOLD)
                .color(theme.muted),
            look.glyph(
                if open {
                    crate::pictures::Icon::ChevronUp
                } else {
                    crate::pictures::Icon::ChevronDown
                },
                14,
                theme.muted,
            ),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([2, 0])
    .on_press(bring_message(BringEvent::Fold(key.to_owned())))
    .style(|_, _| button::Style::default())
    .into()
}

// Every selected plugin needs a visible row, even without a category.
fn group_name(listing: &Listing) -> &str {
    match listing.category.trim() {
        "" => "其他",
        name => name,
    }
}

/// The groups in the order they first appear in the marketplace.
fn categories(listings: &[Listing]) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();
    for name in listings
        .iter()
        .filter(|listing| listing.kind == page::Kind::Plugin)
        .map(group_name)
    {
        if !names.iter().any(|seen| seen.eq_ignore_ascii_case(name)) {
            names.push(name);
        }
    }
    names
}
