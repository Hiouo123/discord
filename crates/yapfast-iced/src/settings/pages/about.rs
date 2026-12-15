//! About: the build, its updates and Yapfast's links.

use iced::{
    Element,
    widget::{column, row, text},
};

use super::{AccountEvent, Pref, account_message, pref};
use crate::settings::{Card, Event, Key, Page, build_tint};
use crate::{
    app::Message,
    controls::{Kind, action},
    fonts::BOLD,
    form,
    pictures::Icon,
};

/// About's links.
pub(super) const WEBSITE: &str = "https://yapfast.com";

pub(super) const GITHUB: &str = "https://github.com/yapfast/yapfast";

pub(super) const DISCORD: &str = "https://yapfast.com/discord-invite";

impl<'a> Page<'a> {
    pub(in crate::settings) fn about_page(self) -> Element<'a, Message> {
        let settings = self.s;
        let theme = self.cx.look.theme;
        let build = self.cx.build;
        let prefs = &self.cx.layout.prefs;
        let mut channel = row![
            text(build.channel.as_str())
                .size(13)
                .font(BOLD)
                .color(build_tint(theme, build.tone))
        ];
        if !build.details.is_empty() {
            channel = channel.push(
                text(format!(" · {}", build.details))
                    .size(13)
                    .color(theme.muted)
                    .wrapping(text::Wrapping::None),
            );
        }
        let card = form::card(
            theme,
            form::beside(
                column![
                    text(build.headline.as_str())
                        .size(20)
                        .font(BOLD)
                        .color(theme.text)
                        .wrapping(text::Wrapping::None),
                    channel
                ]
                .spacing(4),
                action(
                    theme,
                    if settings.copied {
                        "已複製"
                    } else {
                        "複製 build"
                    },
                    Kind::Plain,
                    Some(crate::app::settings(Event::CopyVersion)),
                ),
            ),
        );
        let look = self.cx.look;
        let updates = self
            .card(Card::Updates)
            .push(form::padded(
                column(self.updates_part()).spacing(form::TIGHT),
            ))
            .push(
                self.switch(
                    Key::CheckUpdates,
                    prefs.check_updates(),
                    Some(pref(Pref::CheckUpdates(!prefs.check_updates()))),
                )
                .view(look),
            )
            .push(
                self.switch(
                    Key::AutoInstall,
                    prefs.auto_install_updates,
                    prefs
                        .check_updates()
                        .then(|| pref(Pref::AutoInstall(!prefs.auto_install_updates))),
                )
                .off((!prefs.check_updates()).then_some("更新檢查已關閉。"))
                .view(look),
            );
        form::sections(std::iter::once(card).chain(updates.view(look)))
    }
}
