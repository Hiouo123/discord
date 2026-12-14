//! Streamer Mode, as Discord's page under App Settings: whether it's on and
//! why, when it comes on by itself, how much it hides (four levels, each
//! previewed on a sample row, which is how one is chosen), what it covers,
//! the peek, the blur's reach and the bars' ink, and what else it does while
//! on (Discord's Disable Sounds and Disable Notifications).
// ytheme-ok-file: spaced as Settings' other pages are; the corners are the
// theme's (`theme.radius`).

use iced::{
    Alignment, Element, Length,
    widget::{button, column, container, row, text},
};

use crate::{
    app::Message,
    controls::{Kind, action, slider},
    fonts::{BOLD, MEDIUM},
    form::{self, switch},
    privacy::{self, Change, Detail, Event, Level, MOST_PX},
    settings::Page,
};
use yapfast_iced_kit::widgets::cover;

fn set(change: Change) -> Message {
    Message::Privacy(Event::Set(change))
}

impl<'a> Page<'a> {
    pub(in crate::settings) fn streamer_page(self) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let prefs = &self.cx.layout.streamer_mode;
        let mut parts = vec![form::title(theme, "實況主模式"), self.status()];

        parts.push(form::group([
            form::heading(theme, "自動開啟"),
            switch(
                "當你分享畫面時",
                prefs.while_sharing,
                Some(set(Change::WhileSharing(!prefs.while_sharing))),
            )
            .description("在任何通話中，從開始直播到結束為止。")
            .view(self.cx.look),
            switch(
                "當擷取程式執行時",
                prefs.while_capturing,
                Some(set(Change::WhileCapturing(!prefs.while_capturing))),
            )
            .description(
                "就像 Discord 偵測 OBS 和 XSplit 一樣：Yapfast 每隔幾秒會依程序名稱尋找下方列出的程式。",
            )
            .view(self.cx.look),
        ]));
        if prefs.while_capturing {
            parts.push(
                form::field(
                    theme,
                    "streamer-capture-apps",
                    "程式名稱，以逗號分隔",
                    &prefs.capture_apps.join(", "),
                )
                .on_input(|typed| set(Change::CaptureApps(typed)))
                .into(),
            );
        }
        parts.push(form::note(
            theme,
            "「切換實況主模式」快速鍵（快速鍵設定）和語音面板上的按鈕可以手動開啟或關閉它。",
        ));

        parts.push(form::rule(theme));
        parts.push(form::group([
            form::heading(theme, "隱藏程度"),
            self.levels(prefs.level()),
            form::note(theme, level_note(prefs.level())),
        ]));
        if crate::renderer::gpu() {
            parts.push(form::note(
                theme,
                "使用 GPU 繪製時，「柔和」和「強烈」會以「隱藏」方式呈現：只有 CPU 轉譯器會模糊。",
            ));
        }

        parts.push(form::rule(theme));
        let mut covers = vec![
            form::heading(theme, "要隱藏什麼"),
            switch(
                "為每一項選擇程度",
                prefs.each,
                Some(set(Change::Each(!prefs.each))),
            )
            .description("下方每一項就能比其他項目隱藏得更多或更少。")
            .view(self.cx.look),
        ];
        for surface in Detail::ALL {
            let on = prefs.covers(surface);
            covers.push(
                switch(surface.label(), on, Some(set(Change::Cover(surface, !on))))
                    .description(surface.description())
                    .view(self.cx.look),
            );
            if on && prefs.each {
                covers.push(self.surface_level(surface, prefs.own_level(surface)));
            }
        }
        parts.push(form::group(covers));

        parts.push(form::rule(theme));
        parts.push(form::group([
            form::heading(theme, "偷看"),
            switch(
                "顯示指標底下的內容",
                prefs.peek,
                Some(set(Change::Peek(!prefs.peek))),
            )
            .description(
                "把指標停在被遮住的東西上就會顯示它，直到指標移開為止。",
            )
            .view(self.cx.look),
            switch(
                "「塗黑」也可以偷看",
                prefs.peek_redacted,
                prefs
                    .peek
                    .then(|| set(Change::PeekRedacted(!prefs.peek_redacted))),
            )
            .description(
                "關閉時，塗黑的區塊永遠不會顯示黑條底下的內容，不管指標有沒有停在上面。",
            )
            .view(self.cx.look),
        ]));

        parts.push(form::rule(theme));
        let most = MOST_PX as u32;
        let soft = prefs.soft_px.round().clamp(1.0, MOST_PX) as u32;
        let strong = prefs.strong_px.round().clamp(1.0, MOST_PX) as u32;
        let bar = prefs.bar();
        let wrong = yapfast_core::themes::package::parse_colour(&prefs.bar_colour).is_none();
        parts.push(form::group([
            form::heading(theme, "外觀"),
            slider("柔和模糊", soft - 1, most - 1, |value| {
                set(Change::Reach {
                    strong: false,
                    px: value + 1,
                })
            })
            .step(1)
            .shown(format!("{soft} px"))
            .view(theme),
            slider("強烈模糊", strong - 1, most - 1, |value| {
                set(Change::Reach {
                    strong: true,
                    px: value + 1,
                })
            })
            .step(1)
            .shown(format!("{strong} px"))
            .view(theme),
            form::colour_row(
                theme,
                "塗黑條",
                bar,
                &prefs.bar_colour,
                wrong,
                |typed| set(Change::BarColour(typed)),
            )
            .view(),
        ]));

        parts.push(form::rule(theme));
        parts.push(form::group([
            form::heading(theme, "開啟期間"),
            switch(
                "靜音所有音效",
                prefs.silence_sounds,
                Some(set(Change::SilenceSounds(!prefs.silence_sounds))),
            )
            .description(
                "Yapfast 不會發出訊息、通話或其他音效，就像 Discord 的「停用音效」一樣。",
            )
            .view(self.cx.look),
            switch(
                "暫緩通知",
                prefs.silence_notifications,
                Some(set(Change::SilenceNotifications(
                    !prefs.silence_notifications,
                ))),
            )
            .description("完全不顯示桌面通知，就像 Discord 的「停用通知」一樣。")
            .view(self.cx.look),
        ]));
        form::page(parts)
    }

    /// Whether it's on, why, and the button that turns it on or off.
    fn status(self) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let shown = self.cx.privacy;
        let reasons = shown.reasons;
        let mut why: Vec<String> = Vec::new();
        if reasons.hand {
            why.push("你開啟了它".to_owned());
        }
        if reasons.sharing {
            why.push("你正在分享畫面".to_owned());
        }
        if reasons.capturing {
            why.push("有擷取程式正在執行".to_owned());
        }
        #[cfg(feature = "plugins")]
        {
            let asks = self.cx.app.plugin_privacy();
            for (name, reason) in &asks.on {
                why.push(match reason {
                    Some(reason) => format!("{name} 要求開啟：{reason}"),
                    None => format!("{name} 要求開啟"),
                });
            }
            for (name, reason) in &asks.off {
                why.push(match reason {
                    Some(reason) => format!("{name} 要求保持關閉：{reason}"),
                    None => format!("{name} 要求保持關閉"),
                });
            }
        }
        let said = if shown.on {
            format!("已開啟：{}。", why.join("、"))
        } else if reasons.suppressed {
            "已關閉：你關閉了它，直到原本開啟它的原因消失為止。".to_owned()
        } else if reasons.plugins_off > 0 {
            format!("已關閉：{}。", why.join("、"))
        } else {
            "已關閉。".to_owned()
        };
        let label = if shown.on { "關閉" } else { "開啟" };
        let toggle = action(
            theme,
            label,
            if shown.on { Kind::Plain } else { Kind::Primary },
            Some(Message::Privacy(Event::Toggle)),
        );
        form::card(
            theme,
            row![
                self.cx.look.glyph(
                    crate::pictures::Icon::EyeOff,
                    24,
                    if shown.on { theme.accent } else { theme.muted }
                ),
                column![
                    text(if shown.on {
                        "實況主模式已開啟"
                    } else {
                        "實況主模式已關閉"
                    })
                    .size(16)
                    .font(BOLD)
                    .color(theme.text),
                    text(said).size(14).color(theme.muted),
                ]
                .spacing(2)
                .width(Length::Fill),
                toggle
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
    }

    /// The four levels, each a sample row under its cover: choosing one
    /// is a click on it.
    fn levels(self, chosen: Level) -> Element<'a, Message> {
        let mut levels = row![].spacing(8);
        for level in Level::ALL {
            levels =
                levels.push(self.level_card(level, level == chosen, set(Change::Level(level))));
        }
        levels.into()
    }

    fn level_card(self, level: Level, chosen: bool, choose: Message) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let prefs = &self.cx.layout.streamer_mode;
        let mut look = privacy::look(prefs, level, theme, self.cx.scale);
        // A preview shows the cover as it stays, pointer or not.
        look.peek = false;
        // The blur fades into the card's ground round it (its bleed), as
        // it does into a row's padding in the lists.
        let sample = cover::cover(self.sample_row(), look);
        let (ring, width) = if chosen {
            (theme.accent, 2.0)
        } else {
            (theme.line, 1.0)
        };
        let radius = theme.radius(8.0);
        let ground = theme.wash(0.04);
        let face = container(
            column![
                text(format!("{} {}", level.number(), level.label()))
                    .size(13)
                    .font(MEDIUM)
                    .color(if chosen { theme.text } else { theme.muted }),
                sample,
            ]
            // Past the blur's bleed, so the label and the ring stay sharp.
            .spacing(12),
        )
        .padding(12)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(ground.into()),
            border: iced::Border {
                color: ring,
                width,
                radius: radius.into(),
            },
            ..Default::default()
        });
        button(face)
            .padding(0)
            .width(Length::FillPortion(1))
            .on_press(choose)
            .style(|_, _| button::Style::default())
            .into()
    }

    /// A DM row as the sample every level covers: a face, a name, a line.
    fn sample_row(self) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        row![
            cover::mark(
                self.cx.avatar(None, "Sam", 28.0, 14.0, 1.0),
                cover::Mark::Shape(14.0)
            ),
            column![
                text("Sam Rivers").size(14).font(MEDIUM).color(theme.text),
                text("8 點見").size(12).color(theme.muted),
            ]
            .spacing(1),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    }

    /// A surface's own level: the shared one, or one of the four.
    fn surface_level(self, surface: Detail, own: Option<Level>) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let current = own.map_or(0, |level| usize::from(level.number()));
        let options = ["與上方相同", "柔和", "強烈", "隱藏", "塗黑"];
        container(crate::controls::choices_within(
            theme,
            &options,
            current,
            560.0,
            move |index| {
                set(Change::SurfaceLevel(
                    surface,
                    u8::try_from(index).ok().and_then(Level::from_number),
                ))
            },
        ))
        .padding(iced::Padding {
            left: 16.0,
            ..iced::Padding::ZERO
        })
        .into()
    }
}

/// What a level does, under the chooser.
fn level_note(level: Level) -> &'static str {
    match level {
        Level::Soft => "輕微模糊：文字和臉孔的輪廓還看得出來，但文字本身看不清。",
        Level::Strong => "強烈模糊：什麼都看不清，只剩顏色和線條。",
        Level::Hidden => {
            "完全不繪製文字，連模糊的也沒有：每個字和每張臉都只剩柔和的形狀。"
        }
        Level::Redacted => {
            "完全不繪製文字：每一行都蓋上實心黑條，每張臉都蓋上實心方形或圓形，就像塗黑的文件一樣。"
        }
    }
}
