//! The Installed tab's safe-mode row: "Turn all plugins off", and once it was
//! pressed, "Turn them back on" with the set it remembered
//! (`yapfast_core::plugins::safe_mode`).

use iced::{
    Alignment, Element, Length,
    widget::{column, container, row, text},
};
use yapfast_core::plugins::page;

use super::{PluginEvent, list_card, plugin_message};
use crate::{
    app::Message,
    controls::{self, Kind as ActionKind},
    form,
    theme::Theme,
};

/// The plugins "Turn them back on" would turn on: remembered, still
/// installed, and off now. Empty when there is nothing to restore.
pub(super) fn restorable(view: &page::View) -> Vec<&page::Installed> {
    view.installed
        .iter()
        .filter(|plugin| !plugin.enabled && view.all_off.contains(&plugin.id))
        .collect()
}

/// The row over the installed list: the way back while a remembered set
/// waits, else the way to turn every plugin off while any is on.
pub(super) fn all_off_row<'a>(theme: &Theme, view: &page::View) -> Option<Element<'a, Message>> {
    let back = restorable(view);
    let on = view
        .installed
        .iter()
        .filter(|plugin| plugin.enabled)
        .count();
    let (title, note, button) = if !back.is_empty() {
        let names: Vec<&str> = back.iter().map(|plugin| plugin.name.as_str()).collect();
        let note = match names.as_slice() {
            [one] => format!("{one} 原本是開啟的。"),
            [first, second] => format!("{first} 和 {second} 原本是開啟的。"),
            [first, second, rest @ ..] => {
                format!("{first}、{second} 和其他 {} 個原本是開啟的。", rest.len())
            }
            [] => String::new(),
        };
        (
            "所有外掛都已關閉".to_owned(),
            format!("{note} 重新開啟會完全還原那一組。"),
            controls::action(
                theme,
                "重新開啟它們",
                ActionKind::Primary,
                Some(plugin_message(PluginEvent::TurnBackOn)),
            ),
        )
    } else if on > 0 {
        (
            "有東西運作不正常嗎？".to_owned(),
            "把所有外掛都關閉，再逐一重新開啟。Yapfast 會記住\
             原本那一組。"
                .to_owned(),
            controls::action(
                theme,
                "關閉所有外掛",
                ActionKind::Plain,
                Some(plugin_message(PluginEvent::TurnAllOff)),
            ),
        )
    } else {
        return None;
    };
    let words = column![
        text(title)
            .size(theme.type_size("body", 15.0))
            .color(theme.text),
        form::note(theme, note),
    ]
    .spacing(form::TIGHT / 2.0);
    // The button takes the width its words need: a fixed column would cut
    // "Turn all plugins off".
    let line = row![container(words).width(Length::Fill), button.small()]
        .spacing(form::GAP)
        .align_y(Alignment::Center);
    Some(list_card(theme, vec![line.into()]))
}
