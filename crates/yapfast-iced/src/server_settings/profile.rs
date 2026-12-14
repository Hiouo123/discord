//! Server Profile, Engagement and Boost Perks: what the server is called
//! and looks like, where system messages go and which, how members who set
//! nothing are notified, where idle members move, and the pictures and
//! progress bar that boosting unlocks. Each edits the core's draft, which
//! the bar saves.

use iced::{
    Alignment, Element, Length,
    widget::{column, row, text},
};
use yapfast_core::{
    application::{
        AFK_TIMEOUTS, BOOSTED, BoostPage, DESCRIPTION_LIMIT, EngagementPage, ProfilePage,
        SETUP_TIPS, ServerSettings, SettingsChoice, SettingsText, SettingsToggle, WELCOME,
        WELCOME_STICKER,
    },
    chat::ServerPicture,
};

use super::View;
use super::{DESCRIPTION, Drop, Event, Screen, message, picture_box};
use crate::{
    app::Message,
    controls::{Kind, action},
    fonts::{BOLD, SEMIBOLD},
    form,
};

/// The inactive timeouts' names, as [`AFK_TIMEOUTS`] lists them.
const TIMEOUTS: [&str; 5] = [
    "1 分鐘",
    "5 分鐘",
    "15 分鐘",
    "30 分鐘",
    "1 小時",
];

/// Engagement's switches: each system message's bit and words.
const SYSTEM_MESSAGES: [(u64, &str); 4] = [
    (
        WELCOME,
        "有人加入此伺服器時，傳送隨機歡迎訊息。",
    ),
    (
        WELCOME_STICKER,
        "提示成員以貼圖回覆歡迎訊息。",
    ),
    (BOOSTED, "有人加成此伺服器時，傳送一則訊息。"),
    (SETUP_TIPS, "傳送有用的伺服器設定提示。"),
];

impl<'a> View<'a> {
    /// Server Profile: the name, the icon with Change and Remove, and the
    /// description with how much of it is left.
    pub(super) fn server_profile_page(
        self,
        core: &'a ServerSettings,
        page: &'a ProfilePage,
        screen: &'a Screen,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let ready = !core.saving;
        let reading = core.reading.is_some();
        let (url, new) = page.icon();
        let icon: Element<'a, Message> = match new {
            Some(picture) => picture_box(
                self.cx,
                None,
                Some(picture),
                80.0,
                80.0,
                40.0,
                column![].into(),
            ),
            None => self.cx.avatar(url, &page.name, 80.0, 40.0, 1.0),
        };
        let mut buttons = vec![
            action(
                theme,
                "變更伺服器圖示",
                Kind::Plain,
                (ready && !reading).then(|| message(Event::Pick(ServerPicture::Icon))),
            )
            .into(),
        ];
        if url.is_some() || new.is_some() {
            buttons.push(
                action(
                    theme,
                    "移除圖示",
                    Kind::Ghost,
                    ready.then(|| message(Event::Remove(ServerPicture::Icon))),
                )
                .into(),
            );
        }
        let left = DESCRIPTION_LIMIT as i64 - page.description.trim().chars().count() as i64;
        form::page([
            form::title(theme, "伺服器個人資料"),
            form::note(
                theme,
                "自訂伺服器在邀請連結中的顯示方式；若已啟用，也會套用於伺服器探索與公告頻道訊息。",
            ),
            form::group([
                form::heading(theme, "名稱"),
                form::entry(theme, "server-name", "", &page.name)
                    .on_input_maybe(
                        ready.then_some(|text| message(Event::Write(SettingsText::Name, text))),
                    )
                    .into(),
            ]),
            form::group([
                form::heading(theme, "圖示"),
                row![
                    icon,
                    column![
                        form::note(
                            theme,
                            if reading {
                                "讀取圖片中…"
                            } else {
                                "建議使用至少 512x512 的圖片。"
                            }
                        ),
                        form::buttons(buttons)
                    ]
                    .spacing(form::TIGHT)
                ]
                .spacing(form::GAP)
                .align_y(Alignment::Center)
                .into(),
            ]),
            form::group([
                form::heading(theme, "說明"),
                form::area(
                    theme,
                    &screen.description,
                    DESCRIPTION,
                    "告訴大家你的伺服器主題是什麼。",
                    left,
                    ready,
                    |event| message(Event::Description(event)),
                ),
            ]),
        ])
    }

    /// Engagement: the system messages' channel and switches (which wait
    /// for a channel), the default notifications, and the inactive channel
    /// with its timeout (which waits for one).
    pub(super) fn engagement_page(
        self,
        core: &'a ServerSettings,
        page: &'a EngagementPage,
        screen: &'a Screen,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let ready = !core.saving;
        let app = &self.cx.app;
        let text_channels = app.settings_channels(&core.server, false);
        let voice_channels = app.settings_channels(&core.server, true);
        let system = channel_list(
            "沒有系統訊息",
            &text_channels,
            page.system_channel.as_deref(),
        );
        let afk = channel_list(
            "沒有閒置頻道",
            &voice_channels,
            page.afk_channel.as_deref(),
        );
        let open = screen.open;
        let system_channels = text_channels;
        let system_drop = form::dropdown(
            system.0,
            Some(system.1),
            open == Some(Drop::SystemChannel),
            message(Event::Drop(Drop::SystemChannel)),
            move |index| {
                let channel = index
                    .checked_sub(1)
                    .and_then(|index| system_channels.get(index))
                    .map(|(id, _)| id.clone());
                message(Event::Choose(SettingsChoice::SystemChannel(channel)))
            },
        )
        .enabled(ready)
        .view(self.cx.look);
        let mut parts = vec![
            form::title(theme, "互動"),
            form::group([
                form::heading(theme, "系統訊息頻道"),
                form::note(
                    theme,
                    "這是我們傳送系統事件訊息的頻道，隨時可以關閉。",
                ),
                system_drop,
            ]),
        ];
        let sends = page.system_channel.is_some();
        for (bit, words) in SYSTEM_MESSAGES {
            parts.push(
                form::switch(
                    words,
                    page.sends(bit),
                    (ready && sends)
                        .then(|| message(Event::Toggle(SettingsToggle::SystemMessage(bit)))),
                )
                .view(self.cx.look),
            );
        }
        let voice = voice_channels;
        let afk_drop = form::dropdown(
            afk.0,
            Some(afk.1),
            open == Some(Drop::AfkChannel),
            message(Event::Drop(Drop::AfkChannel)),
            move |index| {
                let channel = index
                    .checked_sub(1)
                    .and_then(|index| voice.get(index))
                    .map(|(id, _)| id.clone());
                message(Event::Choose(SettingsChoice::AfkChannel(channel)))
            },
        )
        .enabled(ready)
        .view(self.cx.look);
        // Discord's default, five minutes, for a timeout it doesn't offer.
        let timeout = AFK_TIMEOUTS
            .iter()
            .position(|seconds| *seconds == page.afk_timeout)
            .unwrap_or(1);
        let timeout_drop = form::dropdown(
            TIMEOUTS.iter().map(|name| (*name).to_owned()).collect(),
            Some(timeout),
            open == Some(Drop::AfkTimeout),
            message(Event::Drop(Drop::AfkTimeout)),
            |index| {
                message(Event::Choose(SettingsChoice::AfkTimeout(
                    AFK_TIMEOUTS[index],
                )))
            },
        )
        .enabled(ready && page.afk_channel.is_some())
        .view(self.cx.look);
        parts.extend([
            form::group([
                form::heading(theme, "預設通知設定"),
                form::note(
                    theme,
                    "這將決定未明確設定通知設定的成員，是否會收到此伺服器中每則訊息的通知。",
                ),
                crate::controls::choices(
                    theme,
                    &["所有訊息", "僅 @提及"],
                    usize::from(page.default_notifications.min(1)),
                    |index| message(Event::Choose(SettingsChoice::Notifications(index as u8))),
                ),
            ]),
            form::group([
                form::heading(theme, "閒置頻道"),
                form::note(
                    theme,
                    "成員閒置超過閒置逾時時間後，自動將他們移至此頻道並靜音。這不會影響瀏覽器使用者。",
                ),
                row![
                    // The row is shared out 19 to 13.
                    iced::widget::container(afk_drop).width(Length::FillPortion(19)),
                    iced::widget::container(timeout_drop).width(Length::FillPortion(13))
                ]
                .spacing(form::GAP)
                .into(),
            ]),
        ]);
        form::page(parts)
    }

    /// Boost Perks: the level, the progress bar's switch, and the banner
    /// and invite background, each with the level that unlocks it.
    pub(super) fn boost_page(
        self,
        core: &'a ServerSettings,
        page: &'a BoostPage,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let ready = !core.saving && core.reading.is_none();
        let level = match page.original.premium_tier {
            0 => "沒有等級".to_owned(),
            tier => format!("等級 {tier}"),
        };
        form::page([
            row![
                iced::widget::container(form::title(theme, "加成權益")).width(Length::Fill),
                text(level).size(14).font(BOLD).color(theme.muted)
            ]
            .align_y(Alignment::Center)
            .into(),
            form::switch(
                "顯示加成進度條",
                page.progress_bar,
                (!core.saving).then(|| message(Event::Toggle(SettingsToggle::ProgressBar))),
            )
            .description(
                "此進度條會顯示在頻道清單中，附在伺服器名稱旁（若已設定伺服器橫幅，則附在橫幅旁）。",
            )
            .view(self.cx.look),
            self.boost_background(
                page,
                ServerPicture::Banner,
                2,
                "伺服器橫幅背景",
                "建議最小尺寸為 960x540，建議長寬比為 16:9。",
                ready,
            ),
            self.boost_background(
                page,
                ServerPicture::Splash,
                1,
                "伺服器邀請背景",
                "達到加成等級 1 以上的伺服器，可使用自訂伺服器邀請背景，打造獨特的邀請嵌入內容。建議最小尺寸為 1920x1080，建議長寬比為 16:9。",
                ready,
            ),
        ])
    }

    /// A banner or invite background: the picture at 16 by 9 (or the level
    /// that unlocks it), with Upload and Remove.
    fn boost_background(
        self,
        page: &'a BoostPage,
        kind: ServerPicture,
        level: u8,
        heading: &'a str,
        words: &'a str,
        ready: bool,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let (url, new) = page.picture(kind);
        let unlocked = page.unlocked(kind);
        let empty = text(if unlocked {
            "沒有圖片".to_owned()
        } else {
            format!("等級 {level} 解鎖")
        })
        .size(13)
        .font(SEMIBOLD)
        .color(theme.muted);
        let mut buttons = column![action(
            theme,
            "上傳背景",
            Kind::Plain,
            (ready && unlocked).then(|| message(Event::Pick(kind))),
        )]
        .spacing(form::TIGHT);
        if url.is_some() || new.is_some() {
            buttons = buttons.push(action(
                theme,
                "移除背景",
                Kind::Ghost,
                ready.then(|| message(Event::Remove(kind))),
            ));
        }
        form::group([
            form::heading(theme, heading),
            form::note(theme, words),
            row![
                picture_box(self.cx, url, new, 240.0, 135.0, 8.0, empty.into()),
                buttons
            ]
            .spacing(form::GAP)
            .align_y(Alignment::Center)
            .into(),
        ])
    }
}

/// A list of channels as a page's dropdown shows it, `none` first, and the
/// place of `chosen` in it.
fn channel_list(
    none: &str,
    channels: &[(String, String)],
    chosen: Option<&str>,
) -> (Vec<String>, usize) {
    let names = std::iter::once(none.to_owned())
        .chain(channels.iter().map(|(_, name)| name.clone()))
        .collect();
    let index = chosen
        .and_then(|chosen| channels.iter().position(|(id, _)| id == chosen))
        .map_or(0, |index| index + 1);
    (names, index)
}
