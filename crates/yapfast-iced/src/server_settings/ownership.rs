//! Delete Server and Transfer Ownership: Discord's question, the server's
//! name typed without two-factor authentication; who gets the server, the
//! acknowledgement, then the code Discord emailed. What each asks and when
//! it may go is the core's ([`Ownership`]).

use iced::{
    Alignment, Element, Length,
    widget::{button, column, container, rich_text, row, span, text},
};
use yapfast_core::application::{AppState, DeleteAsk, Ownership, OwnershipInput, TransferAsk};

use super::View;
use super::{expressions::answers, message, moderation::face};
use crate::{
    app::Message,
    controls::{Kind, ink_style},
    fonts::BOLD,
    form,
    pictures::Icon,
    style::{faded, rounded},
};

/// The dialogs' width, the two owners' avatars, and the arrow between.
const WIDTH: f32 = 440.0;
const AVATAR: f32 = 80.0;
const ARROW: u32 = 24;
/// The fields that take the keys: the server's name, and the emailed code.
pub(super) const SERVER_NAME: &str = "delete-server-name";
pub(super) const CODE: &str = "transfer-code";

fn answer(input: OwnershipInput) -> Message {
    message(super::Event::Ownership(input))
}

/// Both owners' avatars, while Transfer Ownership shows them.
pub fn pictures(state: &AppState, ownership: &Ownership) -> Vec<String> {
    match ownership {
        Ownership::Transfer(ask) if ask.code.is_none() => state
            .account_avatar
            .iter()
            .chain([&ask.to.avatar])
            .filter(|url| !url.is_empty())
            .cloned()
            .collect(),
        _ => Vec::new(),
    }
}

/// The field that takes the keys while a dialog shows it.
pub(super) fn dialog_field(ownership: &Ownership) -> Option<&'static str> {
    match ownership {
        Ownership::Delete(ask) if ask.by_name => Some(SERVER_NAME),
        Ownership::Transfer(ask) if ask.code.is_some() => Some(CODE),
        _ => None,
    }
}

/// Discord's words with `names` in bold, between `parts`.
fn sentence<'a>(
    parts: [&'a str; 3],
    names: [&'a str; 2],
    size: u32,
    ink: iced::Color,
) -> Element<'a, Message> {
    let [before, between, after] = parts;
    let mut spans: Vec<iced::advanced::text::Span<'a, (), iced::Font>> =
        vec![span(before).color(ink)];
    if !names[0].is_empty() {
        spans.push(span(names[0]).font(BOLD).color(ink));
    }
    spans.push(span(between).color(ink));
    if !names[1].is_empty() {
        spans.push(span(names[1]).font(BOLD).color(ink));
    }
    spans.push(span(after).color(ink));
    rich_text(spans).size(size).into()
}

impl<'a> View<'a> {
    /// Delete Server's or Transfer Ownership's dialog, over the settings.
    pub(super) fn ownership_dialog(
        self,
        server: &'a str,
        ownership: &'a Ownership,
    ) -> Element<'a, Message> {
        let (title, mut body, sending) = match ownership {
            Ownership::Delete(ask) => (
                text(format!("刪除「{}」", ask.name)),
                self.delete_body(ask),
                ask.sending,
            ),
            Ownership::Transfer(ask) => (
                text("轉移所有權"),
                self.transfer_body(server, ask),
                ask.sending,
            ),
        };
        let theme = self.cx.look.theme;
        body.insert(0, title.size(20).font(BOLD).color(theme.text).into());
        let outside = if sending {
            Message::Nothing
        } else {
            answer(OwnershipInput::Cancel)
        };
        crate::theme_art::panel_dialog(
            self.cx,
            column(body).spacing(14).padding(16),
            WIDTH,
            None,
            outside,
        )
    }

    /// Delete Server: Discord's question, the server's name to type
    /// without two-factor authentication, and Delete Server.
    fn delete_body(self, ask: &'a DeleteAsk) -> Vec<Element<'a, Message>> {
        let theme = self.cx.look.theme;
        let mut body = vec![sentence(
            [
                "確定要刪除「",
                "",
                "」嗎？此操作無法復原。",
            ],
            [&ask.name, ""],
            15,
            theme.secondary,
        )];
        if ask.by_name {
            let mut field = form::entry(theme, SERVER_NAME, "", &ask.typed);
            if !ask.sending {
                field = field
                    .on_input(|typed| answer(OwnershipInput::Type(typed)))
                    .on_submit(answer(OwnershipInput::Confirm));
            }
            let mut name = column![form::heading(theme, "輸入伺服器名稱"), field].spacing(6);
            if ask.wrong {
                name = name.push(
                    text("你輸入的伺服器名稱不正確")
                        .size(12)
                        .color(theme.danger),
                );
            }
            body.push(name.into());
        }
        if let Some(error) = &ask.error {
            body.push(form::error(theme, error.as_str()).into());
        }
        body.push(answers(
            theme,
            (!ask.sending).then(|| answer(OwnershipInput::Cancel)),
            if ask.sending {
                "刪除中…"
            } else {
                "刪除伺服器"
            },
            Kind::Danger,
            (!ask.sending).then(|| answer(OwnershipInput::Confirm)),
        ));
        body
    }

    /// Transfer Ownership: who gets the server, from whom, the warning a
    /// Verified or Partnered server gets, and the acknowledgement; or, once
    /// Discord emailed it, the code.
    fn transfer_body(self, server: &str, ask: &'a TransferAsk) -> Vec<Element<'a, Message>> {
        let theme = self.cx.look.theme;
        let state = self.cx.state;
        // Discord's tag: the username.
        let tag = ask.to.username.as_deref().unwrap_or(&ask.to.name);
        let mut body = Vec::new();
        if let Some(code) = &ask.code {
            body.push(
                text("請查看你的電子郵件：我們已寄送驗證碼給你。請在此輸入，以確認是你本人。")
                    .size(15)
                    .color(theme.secondary)
                    .into(),
            );
            let mut field = form::entry(theme, CODE, "", code);
            if !ask.sending {
                field = field
                    .on_input(|typed| answer(OwnershipInput::Type(typed)))
                    .on_submit(answer(OwnershipInput::Confirm));
            }
            let mut part = column![form::heading(theme, "驗證碼"), field].spacing(6);
            if let Some(error) = &ask.error {
                part = part.push(text(error.as_str()).size(12).color(theme.danger));
            }
            let resend: Element<'a, Message> = if ask.resent {
                text("驗證碼已寄送。")
                    .size(13)
                    .color(theme.live)
                    .into()
            } else {
                button(text("沒收到驗證碼，或驗證碼已過期？重新寄送。").size(13))
                    .padding(0)
                    .on_press_maybe(
                        (!ask.sending && !ask.resending).then(|| answer(OwnershipInput::Resend)),
                    )
                    .style(ink_style(theme.link, theme.accent_hover))
                    .into()
            };
            body.push(part.push(resend).into());
        } else {
            let name = state
                .servers
                .iter()
                .find(|known| known.id == server)
                .map(|known| known.name.as_str())
                .unwrap_or_default();
            body.push(sentence(
                [
                    "這會將「",
                    "」的所有權轉移給 ",
                    "。此操作無法復原！",
                ],
                [name, tag],
                15,
                theme.secondary,
            ));
            let me = state.account_name.as_deref().unwrap_or_default();
            let mine = state.account_avatar.as_deref().unwrap_or_default();
            body.push(
                container(
                    row![
                        face(self.cx, mine, me, AVATAR),
                        self.cx.look.glyph(Icon::ChevronRight, ARROW, theme.muted),
                        face(self.cx, &ask.to.avatar, &ask.to.name, AVATAR),
                    ]
                    .spacing(24)
                    .align_y(Alignment::Center),
                )
                .center_x(Length::Fill)
                .into(),
            );
            if ask.verified {
                let ground = faded(theme.danger, 0.12);
                body.push(
                    container(
                        text("合作夥伴或已驗證伺服器必須聯絡社群團隊，才能提出所有權轉移申請。不過，我們的合作夥伴與已驗證伺服器計畫目前已暫停，無法處理任何申請。")
                            .size(13)
                            .color(theme.text),
                    )
                    .padding(10)
                    .width(Length::Fill)
                    .style(move |_| rounded(ground, 6))
                    .into(),
                );
            }
            // A Verified server's acknowledgement shows at half strength,
            // and takes no click.
            let ink = if ask.verified {
                faded(theme.secondary, 0.5)
            } else {
                theme.secondary
            };
            let acknowledgement = row![
                container(self.cx.look.checkbox(ask.agreed, false)).padding(iced::Padding {
                    top: 2.0,
                    ..iced::Padding::ZERO
                }),
                container(sentence(
                    [
                        "我了解將此伺服器的所有權轉移給 ",
                        "",
                        " 後，伺服器將正式屬於對方。",
                    ],
                    [tag, ""],
                    14,
                    ink,
                ))
                .width(Length::Fill),
            ]
            .spacing(10);
            body.push(
                button(acknowledgement)
                    .padding(0)
                    .on_press_maybe(
                        (!ask.verified && !ask.sending).then(|| answer(OwnershipInput::Agree)),
                    )
                    .style(|_, _| button::Style::default())
                    .into(),
            );
            if let Some(error) = &ask.error {
                body.push(form::error(theme, error.as_str()).into());
            }
        }
        body.push(answers(
            theme,
            (!ask.sending).then(|| answer(OwnershipInput::Cancel)),
            if ask.sending {
                "轉移中…"
            } else {
                "轉移所有權"
            },
            Kind::Danger,
            ask.ready().then(|| answer(OwnershipInput::Confirm)),
        ));
        body
    }
}
