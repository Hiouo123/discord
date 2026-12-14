//! Notifications: desktop notifications, what they show, and on Windows
//! the taskbar's flash.

use iced::Element;

use super::{Pref, pref};
use crate::settings::{Card, Key, Page};
use crate::{app::Message, form};

impl<'a> Page<'a> {
    pub(in crate::settings) fn notifications_page(self) -> Element<'a, Message> {
        let look = self.cx.look;
        let prefs = &self.cx.layout.prefs;
        let on = prefs.notifications.unwrap_or(true);
        let rules = if cfg!(feature = "matrix") && self.linked() {
            "由每個 Discord 伺服器的通知設定和你的 Matrix 通知規則決定"
        } else if cfg!(feature = "matrix") {
            "由你的 Matrix 通知規則決定"
        } else {
            "由每個 Discord 伺服器的通知設定決定"
        };
        let words = prefs.notification_text.unwrap_or(true);
        let more = crate::app::settings(crate::settings::Event::More(Key::Notifications));
        let mut card = self
            .card(Card::Notifications)
            .push(
                self.row(Key::Notifications)
                    .more(
                        format!("{rules}哪些訊息會通知：通常是私訊和提及。"),
                        self.s.more == Some(Key::Notifications),
                        more,
                    )
                    .switch(look.theme, on, Some(pref(Pref::Notifications(!on))))
                    .view(look),
            )
            .push(
                self.switch(
                    Key::NotificationText,
                    words,
                    on.then(|| pref(Pref::NotificationText(!words))),
                )
                .off((!on).then_some("桌面通知已關閉。"))
                .view(look),
            );
        // Only on Windows, as Discord's client offers it: on Linux an
        // attention request can bring the window forward or switch the
        // desktop to it, which a message mustn't.
        if cfg!(windows) {
            card = card.push(self.flip(
                Key::FlashTaskbar,
                prefs.flash_taskbar.unwrap_or(true),
                Pref::FlashTaskbar,
            ));
        }
        form::sections(card.view(look))
    }
}
