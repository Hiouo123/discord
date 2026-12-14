//! Settings' Profiles: the editor of this account's profile as a form, the
//! main profile's or one server's, with the card it makes beside it. The
//! texts and pictures are the card editor's, and so is what saves them
//! (the core's `ProfileEditor`); only where they sit differs, as Discord's
//! own Profiles page has them: each under its heading, a locked one with
//! Nitro's offer, and the card as a preview.

use iced::{
    Alignment, Element, Length,
    widget::{Space, column, container, mouse_area, row, stack},
};
use yapfast_core::{
    application::{BIO_LIMIT, NAME_LIMIT, PRONOUNS_LIMIT, ProfileEditor, ProfileText},
    chat::ProfilePicture,
};

use super::{BIO, Event, NAME, PRONOUNS, Pop, message};
use crate::{
    app::Message,
    controls::{Kind, action},
    form,
    pictures::Icon,
    profile::Mode,
    style::hex,
};

/// What the page needs of its editor: whether anything is being read or
/// saved, which has the buttons wait.
pub(crate) struct ProfilesPage {
    pub ready: bool,
}

/// Whether the core's editor is the page's, with its profile come.
pub(crate) fn open(ctx: crate::ctx::Ctx<'_>) -> Option<ProfilesPage> {
    let core = ctx.state.profile_editor.as_ref().filter(|core| core.page)?;
    ctx.profiles.editor.get().filter(|editor| editor.page)?;
    Some(ProfilesPage {
        ready: !core.loading() && !core.saving,
    })
}

/// A heading over its parts.
fn section<'a>(
    ctx: crate::ctx::Ctx<'a>,
    heading: &str,
    locked: bool,
    parts: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    let theme = ctx.look.theme;
    let mut head = row![form::heading(theme, heading.to_uppercase())]
        .spacing(6)
        .align_y(Alignment::Center);
    if locked {
        head = head.push(ctx.look.glyph(Icon::Lock, 13, theme.muted));
    }
    let mut group = vec![head.into()];
    group.extend(parts);
    form::group(group)
}

/// A picture's buttons: Change, which a locked one makes an offer of
/// Nitro, and Reset where there is one to go back from.
fn picture_buttons<'a>(
    ctx: crate::ctx::Ctx<'a>,
    core: &'a ProfileEditor,
    kind: ProfilePicture,
    ready: bool,
) -> Element<'a, Message> {
    let theme = ctx.look.theme;
    let may = core.may_picture(kind);
    let reading = core.reading.as_ref().is_some_and(|(read, _)| *read == kind);
    let change = match kind {
        ProfilePicture::Avatar => "更換頭像",
        ProfilePicture::Banner => "更換橫幅",
    };
    // A server's goes back to the main profile's, the main one's goes.
    let reset = match (kind, core.main()) {
        (ProfilePicture::Avatar, true) => "移除頭像",
        (ProfilePicture::Banner, true) => "移除橫幅",
        (ProfilePicture::Avatar, false) => "重設頭像",
        (ProfilePicture::Banner, false) => "重設橫幅",
    };
    let press = if may {
        (ready && core.reading.is_none()).then(|| message(Event::Pick(kind)))
    } else {
        Some(message(Event::Nitro))
    };
    let mut change = action(theme, change, Kind::Primary, press);
    if !may {
        change = change.icon(
            ctx.look
                .icon(Icon::Lock, 16, crate::theme::rgb(theme.on_accent)),
        );
    }
    let mut buttons = vec![change.into()];
    if may && core.resettable(kind) {
        buttons.push(
            action(
                theme,
                reset,
                Kind::Ghost,
                ready.then(|| message(Event::Reset(kind))),
            )
            .into(),
        );
    }
    let mut parts = vec![form::buttons(buttons)];
    if reading {
        parts.push(form::note(theme, "正在讀取圖片..."));
    }
    column(parts).spacing(form::TIGHT).into()
}

/// The words that say a text is too long, if it is.
fn too_long(core: &ProfileEditor, field: ProfileText) -> Option<String> {
    (core.too_long() == Some(field)).then(|| match field {
        ProfileText::Name if core.main() => {
            format!("顯示名稱最多 {NAME_LIMIT} 個字元。")
        }
        ProfileText::Name => format!("暱稱最多 {NAME_LIMIT} 個字元。"),
        ProfileText::Pronouns => format!("代名詞最多 {PRONOUNS_LIMIT} 個字元。"),
        _ => format!("簡介最多 {BIO_LIMIT} 個字元。"),
    })
}

/// The form of the profile being edited: its display name or server
/// nickname, pronouns, avatar, banner, theme and About Me.
pub(crate) fn profiles_form<'a>(ctx: crate::ctx::Ctx<'a>) -> Option<Element<'a, Message>> {
    let page = open(ctx)?;
    let editor = ctx.profiles.editor.get()?;
    let core = ctx.state.profile_editor.as_ref()?;
    let theme = ctx.look.theme;
    let main = core.main();
    let ready = page.ready;
    let profile = editor.shown.look.profile();
    let mut parts: Vec<Element<'a, Message>> = Vec::new();
    if core.loading() {
        parts.push(form::note(
            theme,
            if main {
                "正在載入你的個人檔案..."
            } else {
                "正在載入你在這個伺服器的個人檔案..."
            },
        ));
    }
    if !main && !core.nitro() {
        parts.push(super::card::nitro_offer(ctx, core));
    }
    // The main profile's name is a display name, a server's a nickname that
    // goes by the display name while empty.
    let fallback = core.profile.as_ref().map(|own| &own.fallback);
    let (name_head, name_hint) = if main {
        ("顯示名稱", profile.handle.as_str())
    } else {
        (
            "伺服器暱稱",
            fallback.map_or("", |own| own.name.as_str()),
        )
    };
    let may_name = core.may_write(ProfileText::Name);
    let mut name = vec![
        form::entry(theme, NAME, name_hint, &core.name)
            .on_input_maybe(
                (ready && may_name)
                    .then_some(|text| message(Event::Write(ProfileText::Name, text))),
            )
            .into(),
    ];
    if !may_name && !core.loading() {
        name.push(form::note(
            theme,
            "你無法在此伺服器變更暱稱。",
        ));
    }
    name.extend(too_long(core, ProfileText::Name).map(|words| form::error(theme, words).into()));
    parts.push(section(ctx, name_head, false, name));
    let pronoun_hint = fallback
        .map(|own| own.pronouns.as_str())
        .filter(|pronouns| !pronouns.is_empty())
        .unwrap_or("新增你的代名詞");
    let mut pronouns = vec![
        form::entry(theme, PRONOUNS, pronoun_hint, &core.pronouns)
            .on_input_maybe(
                ready.then_some(|text| message(Event::Write(ProfileText::Pronouns, text))),
            )
            .into(),
    ];
    pronouns.extend(
        too_long(core, ProfileText::Pronouns).map(|words| form::error(theme, words).into()),
    );
    parts.push(section(ctx, "代名詞", false, pronouns));
    parts.push(section(
        ctx,
        if main { "頭像" } else { "伺服器頭像" },
        !core.may_picture(ProfilePicture::Avatar) && !core.loading(),
        vec![picture_buttons(ctx, core, ProfilePicture::Avatar, ready)],
    ));
    // Without Nitro the main profile's banner is a colour; the picture is
    // Nitro's, offered below it.
    let mut banner = Vec::new();
    if core.may_write(ProfileText::Colour) {
        banner.push(super::colour::banner_colour(ctx, core));
    }
    banner.push(picture_buttons(ctx, core, ProfilePicture::Banner, ready));
    parts.push(section(
        ctx,
        if main { "橫幅" } else { "伺服器橫幅" },
        !core.may_picture(ProfilePicture::Banner) && !core.loading(),
        banner,
    ));
    if main {
        let colour = |text: &str| super::colour::parse_colour(text).map_or(theme.raised, hex);
        let handles = row![
            column![
                iced::widget::text("主要顏色").size(13).color(theme.muted),
                container(super::colour::theme_handle(
                    ctx,
                    editor,
                    core,
                    Pop::Top,
                    colour(&core.theme_top)
                ))
                .width(24)
            ]
            .spacing(6),
            column![
                iced::widget::text("強調顏色").size(13).color(theme.muted),
                container(super::colour::theme_handle(
                    ctx,
                    editor,
                    core,
                    Pop::Bottom,
                    colour(&core.theme_bottom)
                ))
                .width(24)
            ]
            .spacing(6),
        ]
        .spacing(24);
        let locked = !core.may_write(ProfileText::ThemeTop) && !core.loading();
        let mut theme_parts: Vec<Element<'a, Message>> = Vec::new();
        if locked {
            theme_parts.push(
                action(
                    theme,
                    if core.upgrade() {
                        "升級 Nitro"
                    } else {
                        "使用 Nitro 解鎖"
                    },
                    Kind::Primary,
                    Some(message(Event::Nitro)),
                )
                .icon(
                    ctx.look
                        .icon(Icon::Lock, 16, crate::theme::rgb(theme.on_accent)),
                )
                .into(),
            );
        } else {
            theme_parts.push(handles.into());
        }
        parts.push(section(ctx, "個人檔案主題", locked, theme_parts));
    }
    let may_bio = core.may_write(ProfileText::Bio);
    let left = BIO_LIMIT as i64 - core.bio.chars().count() as i64;
    parts.push(section(
        ctx,
        "關於我",
        !may_bio && !core.loading(),
        vec![
            mouse_area(form::area(
                theme,
                &editor.bio,
                BIO,
                if main {
                    "向大家簡單介紹一下自己"
                } else {
                    "向這個伺服器簡單介紹一下自己"
                },
                left,
                ready && may_bio,
                |event| message(Event::Bio(event)),
            ))
            .on_press(message(Event::FocusBio))
            .into(),
        ],
    ));
    if main {
        parts.push(form::note(
            theme,
            "你的顯示名稱樣式、伺服器標籤、個人檔案特效與頭像裝飾位於個人檔案卡片的「編輯個人檔案」中。",
        ));
    }
    if let Some(error) = &core.error {
        parts.push(form::error(theme, error.as_str()).into());
    }
    Some(column(parts).spacing(form::GAP).width(Length::Fill).into())
}

/// The card the profile would have once saved, as a card beside a message
/// shows it, taking no presses.
pub(crate) fn preview_card<'a>(ctx: crate::ctx::Ctx<'a>) -> Option<Element<'a, Message>> {
    open(ctx)?;
    let editor = ctx.profiles.editor.get()?;
    let shown = &editor.shown;
    let width = crate::profile::WIDTH;
    let body = crate::profile::body::profile_body(ctx, shown, Mode::Card, width, false);
    let card = container(body).width(width);
    let card = crate::profile::cosmetic::dressed(ctx, shown, Mode::Card, width, card.into());
    // The preview is only to look at: a press on it goes nowhere.
    let guard = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
        .on_press(Message::Nothing);
    Some(container(stack![card, guard]).width(width).into())
}
