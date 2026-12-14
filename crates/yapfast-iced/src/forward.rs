//! Forwarding a message: choose up to five conversations (a search finds
//! them, those chosen tick), add a message if you like, and send. Escape or
//! a click outside closes it. What it lists, and the forwarding itself, are
//! the core's (`AppState::forward_places`, `Action::Forward`).

use crate::widgets::scroll_view;
use iced::{
    Alignment, Border, Element, Length, Task,
    widget::{Space, button, column, container, row, text},
};
use yapfast_core::{
    application::{Action, AppState, FORWARD_LIMIT},
    chat::ChatRoom,
    network::Network,
};

use crate::{
    app::Message,
    controls::{Kind, action, field},
    ctx::{Ctx, Cx, Focus, Request},
    dialog::dialog,
    fonts::{BOLD, MEDIUM},
    pictures::{Face, GroupIcon, Icon, room_group_icon},
    style::{rounded, scrollbar},
};

/// The dialog's fields, for focus.
pub const SEARCH: &str = "forward-search";
const NOTE: &str = "forward-note";
/// The dialog's width, a row's height and the list's room.
const WIDTH: f32 = 440.0;
const ROW: f32 = 48.0;
const LIST: f32 = 300.0;

#[derive(Clone, Debug)]
pub enum Event {
    Search(String),
    Choose(String),
    Note(String),
    Send,
    Close,
}

/// The message added to what's forwarded, as it's typed.
#[derive(Default)]
pub struct Forward {
    note: String,
}

/// Forward shows on messages that can be forwarded: Matrix forwards only
/// from a verified device.
pub fn allowed(state: &AppState) -> bool {
    state.preview
        || state.trusted
        || state
            .selected
            .as_deref()
            .is_some_and(|room| Network::of(room) == Network::Discord)
}

impl Forward {
    /// The dialog opens: its note starts as the core's, and its search
    /// takes the keys.
    pub fn open(&mut self, state: &AppState) -> Task<Message> {
        self.note = state
            .forwarding
            .as_ref()
            .map(|forwarding| forwarding.note.clone())
            .unwrap_or_default();
        iced::widget::operation::focus(SEARCH)
    }

    pub fn update(&mut self, event: Event, cx: &mut Cx<'_>) -> Task<Message> {
        match event {
            Event::Search(query) => cx.dispatch(Action::SearchForward(query)),
            Event::Choose(id) => cx.dispatch(Action::ChooseForward(id)),
            Event::Note(note) => self.note = note,
            Event::Send => {
                let chosen = cx
                    .state()
                    .forwarding
                    .as_ref()
                    .is_some_and(|forwarding| !forwarding.chosen.is_empty());
                if chosen {
                    let note = std::mem::take(&mut self.note);
                    cx.dispatch(Action::Forward(note));
                }
            }
            Event::Close => {
                cx.dispatch(Action::CloseForward);
                cx.request(Request::Focus(Focus::Default));
            }
        }
        Task::none()
    }
}

/// The dialog over the dimmed window, while the core is forwarding.
pub fn view<'a>(forward: &'a Forward, cx: Ctx<'a>) -> Option<Element<'a, Message>> {
    View {
        s: &forward.note,
        cx,
    }
    .view()
}

/// The note typed and what the dialog reads, as its parts draw them.
#[derive(Clone, Copy)]
struct View<'a> {
    s: &'a String,
    cx: Ctx<'a>,
}

impl<'a> View<'a> {
    fn view(self) -> Option<Element<'a, Message>> {
        let state = self.cx.state;
        let forwarding = state.forwarding.as_ref()?;
        let theme = self.cx.look.theme;
        let chosen = forwarding.chosen.len();
        let send = |event| Message::Forward(event);
        let close = button(container(self.cx.look.glyph(Icon::X, 18, theme.secondary)).center(28))
            .padding(0)
            .on_press(send(Event::Close))
            .style(crate::controls::lit_style(None, theme.hover, 6.0));
        let heading = row![
            column![
                text("轉傳至").size(18).font(BOLD).color(theme.text),
                text(if chosen < FORWARD_LIMIT {
                    "選擇要分享這則訊息的地方。".to_owned()
                } else {
                    format!("一次最多 {FORWARD_LIMIT} 個地方。")
                })
                .size(14)
                .color(theme.secondary)
                .wrapping(text::Wrapping::None),
            ]
            .spacing(2)
            .width(Length::Fill),
            close
        ]
        .align_y(Alignment::Center);
        let search = field(theme, SEARCH, "搜尋", &forwarding.query, false, true)
            .on_input(|query| Message::Forward(Event::Search(query)));
        let places = state.forward_places();
        let mut list = column![].spacing(2);
        for room in &places {
            list = list.push(self.forward_row(room, forwarding.chosen.contains(&room.id), chosen));
        }
        if places.is_empty() {
            let discord = Network::of(&forwarding.room) == Network::Discord;
            let empty = if discord {
                "我們到處都找過了，很可惜，找不到任何結果。"
            } else if !forwarding.query.is_empty() {
                "沒有符合的對話。"
            } else {
                "目前還沒有可以轉傳的地方。Yapfast 只會將 Matrix 訊息轉傳到\
                 已加密的對話。"
            };
            list = list.push(container(text(empty).size(14).color(theme.secondary)).padding(8));
        }
        let list = scroll_view(list).height(LIST).style(scrollbar(theme));
        let line = theme.line;
        let quote = row![
            container(Space::new())
                .width(3)
                .height(20)
                .style(move |_| rounded(line, 1.5)),
            text(forwarding.quote.clone())
                .size(15)
                .color(theme.secondary)
                .wrapping(text::Wrapping::None),
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        let note = field(
            theme,
            NOTE,
            "新增訊息（選填）...",
            self.s,
            false,
            true,
        )
        .on_input(|note| Message::Forward(Event::Note(note)))
        .on_submit(send(Event::Send));
        let mut body = column![heading, search, list, container(quote).clip(true), note]
            .spacing(12)
            .padding(20);
        // As Discord's client warns, the message added doesn't go where
        // slowmode would hold it.
        let slowed: Vec<String> = forwarding
            .chosen
            .iter()
            .filter_map(|id| state.rooms.iter().find(|room| room.id == *id))
            .filter(|room| room.slowed)
            .map(|room| state.destination(room))
            .collect();
        if !self.s.is_empty() && !slowed.is_empty() {
            let words = match slowed.as_slice() {
                [one] => {
                    format!("你新增的訊息不會傳送到慢速模式頻道：{one}。")
                }
                many => format!(
                    "你新增的訊息不會傳送到慢速模式頻道：{}。",
                    many.join("、")
                ),
            };
            body = body.push(text(words).size(14).color(theme.secondary));
        }
        if let Some(error) = &forwarding.error {
            body = body.push(crate::form::error(theme, error.clone()));
        }
        // Up to FORWARD_LIMIT, as Discord's button counts them.
        let label = match chosen {
            0 | 1 => "傳送",
            2 => "傳送 (2)",
            3 => "傳送 (3)",
            4 => "傳送 (4)",
            _ => "傳送 (5)",
        };
        body = body.push(
            row![
                Space::new().width(Length::Fill),
                action(
                    theme,
                    label,
                    Kind::Primary,
                    (chosen > 0).then_some(send(Event::Send))
                )
            ]
            .width(Length::Fill),
        );
        Some(dialog(theme, body.into(), WIDTH, send(Event::Close)))
    }

    /// A conversation to forward to: its avatar, or its server's icon, or
    /// its channel's icon; its name and where it is; the tick.
    fn forward_row(self, room: &'a ChatRoom, ticked: bool, chosen: usize) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let state = self.cx.state;
        let server = state
            .servers
            .iter()
            .find(|server| !room.direct && server.channels.contains(&room.id));
        let face: Element<'a, Message> = match server {
            Some(server) => self
                .cx
                .avatar(server.icon.as_deref(), &server.name, 32.0, 10.0, 1.0),
            None if room.direct => self.cx.face(
                Face::new(room.avatar.as_deref(), &room.name, 32.0)
                    .group(room_group_icon(room).as_ref().map(GroupIcon::as_face)),
            ),
            None => {
                let ground = theme.field;
                container(
                    self.cx
                        .look
                        .glyph(crate::sidebar::room_icon(room), 18, theme.secondary),
                )
                .center(32)
                .style(move |_| rounded(ground, 16))
                .into()
            }
        };
        let place = match server {
            _ if room.direct => "私訊".to_owned(),
            Some(server) => server.name.clone(),
            None => "頻道".to_owned(),
        };
        let (accent, faint) = (theme.accent, theme.faint);
        let tick = container(if ticked {
            Element::from(self.cx.look.glyph(Icon::Check, 16, theme.on_accent))
        } else {
            Space::new().into()
        })
        .center(22)
        .style(move |_| container::Style {
            background: ticked.then(|| accent.into()),
            border: Border {
                color: faint,
                width: if ticked { 0.0 } else { 2.0 },
                radius: 6.0.into(),
            },
            ..Default::default()
        });
        let line = row![
            face,
            column![
                text(room.name.clone())
                    .size(16)
                    .font(MEDIUM)
                    .color(theme.text)
                    .wrapping(text::Wrapping::None),
                text(place)
                    .size(13)
                    .color(theme.muted)
                    .wrapping(text::Wrapping::None),
            ]
            .width(Length::Fill)
            .clip(true),
            tick
        ]
        .spacing(12)
        .align_y(Alignment::Center);
        let can = ticked || chosen < FORWARD_LIMIT;
        let hover = theme.hover;
        button(
            container(line)
                .height(Length::Fill)
                .align_y(Alignment::Center),
        )
        .padding([0, 8])
        .height(ROW)
        .width(Length::Fill)
        .on_press_maybe(can.then(|| Message::Forward(Event::Choose(room.id.clone()))))
        .style(move |_, status| button::Style {
            background: (can && crate::controls::lights(status)).then(|| hover.into()),
            border: crate::style::round(6),
            ..Default::default()
        })
        .into()
    }
}
