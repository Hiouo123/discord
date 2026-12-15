//! Messages: how messages show, what sending one tells others, and the
//! shortcuts around them.

use iced::{Element, widget::text};

use super::{Pref, message_size};
use crate::settings::{Card, Key, Page};
use crate::{app::Message, form};

impl<'a> Page<'a> {
    pub(in crate::settings) fn messages_page(self) -> Element<'a, Message> {
        let look = self.cx.look;
        let theme = look.theme;
        let layout = self.cx.layout;
        let prefs = &layout.prefs;
        let preview = self.sample(vec![
            text("九點後想打合作模式，有人想一起嗎？")
                .size(message_size(prefs))
                .color(theme.text)
                .into(),
        ]);
        let networks = if cfg!(feature = "matrix") && self.linked() {
            "Discord 和 Matrix 會顯示"
        } else if cfg!(feature = "matrix") {
            "Matrix 會顯示"
        } else {
            "Discord 會顯示"
        };
        let typing = self
            .row(Key::ShareTyping)
            .hint(format!(
                "{networks}你輸入時顯示「正在輸入⋯⋯」。其他人輸入時，你這邊還是看得到。"
            ))
            .switch(
                theme,
                prefs.share_typing.unwrap_or(true),
                Some(super::pref(Pref::ShareTyping(
                    !prefs.share_typing.unwrap_or(true),
                ))),
            )
            .view(look);
        // Discord's Show user avatars: Compact's alone, so in Default it
        // shows on and can't change, and says where Compact is.
        let compact = prefs.message_display_compact;
        let avatars = self
            .row(Key::CompactAvatars)
            .off((!compact).then_some(
                "若要隱藏頭像，請到「協助工具」，在「聊天訊息顯示方式」下選擇「精簡」。",
            ))
            .switch(
                theme,
                !compact || prefs.display_compact_avatars,
                compact.then(|| super::pref(Pref::CompactAvatars(!prefs.display_compact_avatars))),
            )
            .view(look);
        let display = self
            .card(Card::MessageDisplay)
            .push(self.flip(
                Key::LinkPreviews,
                prefs.link_previews.unwrap_or(true),
                Pref::LinkPreviews,
            ))
            .push(avatars)
            .push(self.flip(Key::CollapseLong, layout.collapse_long, Pref::CollapseLong))
            .push(self.flip(
                Key::BoostGems,
                prefs.boost_gems.unwrap_or(true),
                Pref::BoostGems,
            ));
        let sending = self
            .card(Card::MessageSending)
            .push(typing)
            .push(self.flip(
                Key::ReplyPing,
                prefs.reply_ping.unwrap_or(true),
                Pref::ReplyPing,
            ))
            .push(self.flip(
                Key::StripTracking,
                prefs.strip_tracking.unwrap_or(true),
                Pref::StripTracking,
            ));
        let shortcuts = self
            .card(Card::MessageShortcuts)
            .push(self.flip(Key::PeekChannels, layout.peek_channels, Pref::PeekChannels))
            .push(self.flip(
                Key::ReactionDigits,
                layout.reaction_digits,
                Pref::ReactionDigits,
            ))
            .push(self.flip(
                Key::DmSearchSwitcher,
                layout.dm_search_switcher,
                Pref::DmSearchSwitcher,
            ));
        let nitro = self
            .card(Card::NitroSim)
            .push(self.flip(
                Key::FakeNitro,
                prefs.fake_nitro.unwrap_or(false),
                Pref::FakeNitro,
            ))
            .push(self.flip(
                Key::FakeNitroEmoji,
                prefs.fake_nitro_emoji.unwrap_or(true),
                Pref::FakeNitroEmoji,
            ))
            .push(self.flip(
                Key::FakeNitroStickers,
                prefs.fake_nitro_stickers.unwrap_or(true),
                Pref::FakeNitroStickers,
            ));
        form::sections(
            std::iter::once(preview)
                .chain(display.view(look))
                .chain(sending.view(look))
                .chain(nitro.view(look))
                .chain(shortcuts.view(look)),
        )
    }
}
