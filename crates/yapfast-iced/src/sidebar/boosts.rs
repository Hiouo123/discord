//! What a server's Server Boosts row (or Server Boost, first in its
//! header's dropdown) opens: the server's boost level, its boosts on the
//! way to the next level, and each level's perks, as Discord's Server Boost
//! page shows them. Boosting itself is for Discord's own client, which
//! sells it, so the dialog offers no button for it.

use iced::{
    Alignment, Background, Color, Element, Length, Padding,
    widget::{Space, column, container, responsive, row, stack, text},
};

use crate::{
    app::Message,
    controls::placed,
    fonts::{BOLD, SEMIBOLD},
    pictures::Icon,
    style::rounded,
};

use super::{BOOST_PINK, Event, Sidebar};

/// The dialog's width.
const WIDTH: f32 = 480.0;
/// Discord's boost purple, where the bar's fill ends.
const BOOST_PURPLE: Color = Color {
    r: 0xb4 as f32 / 255.0,
    g: 0x73 as f32 / 255.0,
    b: 0xf5 as f32 / 255.0,
    a: 1.0,
};
/// The bar's track and its marks.
const TRACK: f32 = 26.0;
const BAR: f32 = 8.0;
const MARK: f32 = 16.0;

/// A level of Discord's server boosting: the boosts it takes and what it
/// gives, as Discord's Server Boost page lists them.
struct Level {
    name: &'static str,
    needs: u32,
    perks: &'static [&'static str],
}

const LEVELS: [Level; 3] = [
    Level {
        name: "等級 1",
        needs: 2,
        perks: &[
            "+50 個表情符號欄位（共 100 個）",
            "+10 個貼圖欄位（共 15 個）",
            "128 Kbps 音訊品質",
            "動態伺服器圖示",
            "自訂伺服器邀請背景",
            "720p 60 fps 串流",
        ],
    },
    Level {
        name: "等級 2",
        needs: 7,
        perks: &[
            "+50 個表情符號欄位（共 150 個）",
            "+15 個貼圖欄位（共 30 個）",
            "256 Kbps 音訊品質",
            "伺服器橫幅",
            "所有成員的上傳上限 50 MB",
            "1080p 60 fps 串流",
            "自訂身分組圖示",
        ],
    },
    Level {
        name: "等級 3",
        needs: 14,
        perks: &[
            "+100 個表情符號欄位（共 250 個）",
            "+30 個貼圖欄位（共 60 個）",
            "384 Kbps 音訊品質",
            "動態伺服器橫幅",
            "所有成員的上傳上限 100 MB",
            "自訂邀請連結",
        ],
    },
];

/// The boosts Level 3 takes, where the bar ends.
const TOP: u32 = 14;

/// The level `boosts` reach, 0 to 3.
fn reached(boosts: u32) -> u8 {
    LEVELS.iter().filter(|level| boosts >= level.needs).count() as u8
}

/// What the dialog says the next level takes, from the boosts: none past
/// Level 3.
fn still_needed(boosts: u32) -> String {
    let Some(next) = LEVELS.iter().find(|level| level.needs > boosts) else {
        return "此伺服器已解鎖所有加成特權。".to_owned();
    };
    match next.needs - boosts {
        1 => format!("再 1 次加成即可達到{}。", next.name),
        more => format!("再 {more} 次加成即可達到{}。", next.name),
    }
}

/// The header's server's boosts dialog, while it's open.
pub fn view<'a>(sidebar: &'a Sidebar, cx: crate::ctx::Ctx<'a>) -> Option<Element<'a, Message>> {
    if !sidebar.boosts_open {
        return None;
    }
    let head = &sidebar.header;
    head.server.as_ref()?;
    let theme = cx.look.theme;
    // Discord's level, or the one its boosts reach where it lags behind
    // them (the preview sets only the boosts).
    let boosts = head.boost_count;
    let level = head.boost_level.min(3).max(reached(boosts));
    let close = Message::Side(Event::Boosts(false));
    let title = row![
        cx.look.glyph(Icon::Gem, 22, BOOST_PINK),
        text("伺服器加成")
            .size(theme.title_size(18.0))
            .font(theme.font("headings", BOLD))
            .color(theme.text)
            .wrapping(text::Wrapping::None)
            .width(Length::Fill),
        cx.look.icon_button(Icon::X, "關閉", close.clone()).below(),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let standing = row![
        text(if level == 0 {
            "無等級".to_owned()
        } else {
            format!("等級 {level}")
        })
        .size(16)
        .font(BOLD)
        .color(theme.text)
        .width(Length::Fill),
        text(if boosts == 1 {
            "1 次加成".to_owned()
        } else {
            format!("{boosts} 次加成")
        })
        .size(14)
        .font(SEMIBOLD)
        .color(theme.secondary),
    ]
    .align_y(Alignment::Center);
    let mut body: Vec<Element<'a, Message>> = vec![
        title.into(),
        crate::elide::elide(head.name.as_str())
            .size(14)
            .color(theme.secondary)
            .into(),
        standing.into(),
        track(cx, boosts),
        text(still_needed(boosts))
            .size(14)
            .color(theme.secondary)
            .into(),
    ];
    for (index, tier) in LEVELS.iter().enumerate() {
        body.push(level_card(cx, tier, usize::from(level) > index));
    }
    Some(crate::theme_art::framed_dialog(cx, body, WIDTH, close))
}

/// The way to Level 3, with a mark where each level starts.
fn track<'a>(cx: crate::ctx::Ctx<'a>, boosts: u32) -> Element<'a, Message> {
    let theme = cx.look.theme;
    let (hover, sunken, raised) = (theme.hover, theme.sunken, theme.raised);
    let share = (boosts as f32 / TOP as f32).min(1.0);
    responsive(move |size| {
        let width = size.width;
        let fill = Background::Gradient(
            iced::gradient::Linear::new(iced::Degrees(90.0))
                .add_stop(0.0, BOOST_PINK)
                .add_stop(1.0, BOOST_PURPLE)
                .into(),
        );
        let mut layers = stack![placed(
            container(
                container(Space::new())
                    .width(width * share)
                    .height(BAR)
                    .style(move |_| container::Style {
                        background: Some(fill),
                        border: crate::style::round(BAR / 2.0),
                        ..Default::default()
                    })
            )
            .width(width)
            .height(BAR)
            .style(move |_| rounded(hover, BAR / 2.0)),
            0.0,
            (TRACK - BAR) / 2.0,
        )];
        for level in &LEVELS {
            // The last mark ends at the bar's end, inside it.
            let centre = width * level.needs as f32 / TOP as f32;
            let x = if level.needs == TOP {
                centre - MARK
            } else {
                centre - MARK / 2.0
            };
            let ground = if boosts >= level.needs {
                BOOST_PINK
            } else {
                sunken
            };
            layers = layers.push(placed(
                container(Space::new())
                    .width(MARK)
                    .height(MARK)
                    .style(move |_| container::Style {
                        background: Some(ground.into()),
                        border: iced::Border {
                            color: raised,
                            width: 2.0,
                            radius: (MARK / 2.0).into(),
                        },
                        ..Default::default()
                    }),
                x.max(0.0),
                (TRACK - MARK) / 2.0,
            ));
        }
        layers.width(width).height(TRACK).into()
    })
    .height(TRACK)
    .into()
}

/// A level's perks on the sunken ground, those reached in pink.
fn level_card<'a>(
    cx: crate::ctx::Ctx<'a>,
    level: &'static Level,
    unlocked: bool,
) -> Element<'a, Message> {
    let theme = cx.look.theme;
    let mut lines = column![
        row![
            text(level.name)
                .size(15)
                .font(BOLD)
                .color(theme.text)
                .width(Length::Fill),
            text(if unlocked {
                "已解鎖".to_owned()
            } else {
                format!("{} 次加成", level.needs)
            })
            .size(13)
            .font(SEMIBOLD)
            .color(if unlocked { BOOST_PINK } else { theme.muted }),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
    ]
    .spacing(4);
    for perk in level.perks {
        lines = lines.push(
            row![
                cx.look.glyph(
                    Icon::Check,
                    14,
                    if unlocked { BOOST_PINK } else { theme.faint }
                ),
                text(*perk)
                    .size(14)
                    .color(if unlocked {
                        theme.text
                    } else {
                        theme.secondary
                    })
                    .width(Length::Fill),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
    }
    let sunken = theme.sunken;
    container(lines)
        .padding(Padding::new(12.0))
        .width(Length::Fill)
        .style(move |_| rounded(sunken, 8))
        .into()
}

#[cfg(test)]
mod tests {
    use super::{reached, still_needed};

    #[test]
    fn the_next_level_is_counted_from_the_boosts() {
        assert_eq!(still_needed(0), "2 more Boosts to reach Level 1.");
        assert_eq!(still_needed(1), "1 more Boost to reach Level 1.");
        assert_eq!(still_needed(3), "4 more Boosts to reach Level 2.");
        assert_eq!(still_needed(13), "1 more Boost to reach Level 3.");
        assert_eq!(still_needed(14), "This server has every boost perk.");
        assert_eq!(
            (reached(0), reached(2), reached(7), reached(20)),
            (0, 1, 2, 3)
        );
    }
}
