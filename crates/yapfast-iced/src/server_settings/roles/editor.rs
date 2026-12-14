//! One role's editor: its tabs, Display (name, colours, icon) and
//! Permissions.

use crate::widgets::scroll_view;
use iced::{
    Alignment, Color, Element, Length, Padding,
    widget::{Space, button, column, container, row, text, tooltip},
};
use yapfast_core::{
    application::{
        DEFAULT_ROLE_COLOR, PermissionLock, PictureEdit, ROLE_COLORS, ROLE_PERMISSIONS, RoleInput,
        RoleRules, RoleTab, RolesPage, ServerSettings,
    },
    chat::{RoleDetail, RoleManager, ServerPicture},
};

use super::{
    CUSTOM, DEFAULT_SWATCH, EMOJI, Event, HEX, ICON_BOX, ICON_SHOWN, NAME, PERMISSION_SEARCH,
    SMALL_FIELD, SWATCH, SWATCH_GAP, TAB, UNDERLINE, input, local, lock_text, role_colour, search,
};
use crate::server_settings::View;
use crate::server_settings::{Event as SettingsEvent, Screen, message};
use crate::{
    app::Message,
    controls::{self, Kind, action, lights},
    fonts::{BOLD, SEMIBOLD},
    form,
    pictures::Icon,
    style::{hex, rounded, scrollbar},
    widgets::Pic,
};

/// A colour written as hex, "#rrggbb" or without its "#".
pub(super) fn hex_colour(text: &str) -> Option<u32> {
    let hex = text.trim();
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(hex, 16).ok()
}

impl<'a> View<'a> {
    /// The editor: Back, its title, why it's locked or what manages it,
    /// the tabs and the open tab.
    pub(super) fn role_editor(
        self,
        core: &'a ServerSettings,
        page: &'a RolesPage,
        role: &'a RoleDetail,
        rules: &RoleRules,
        screen: &'a Screen,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let Some(draft) = &page.open else {
            return Space::new().into();
        };
        let lock = rules.lock(&role.id, role.position);
        let everyone = page.is_everyone(&role.id);
        let ready = !core.saving;
        let editable = ready && lock.is_none();
        let (secondary, ink) = (theme.secondary, theme.text);
        let back = button(
            container(
                row![
                    self.cx.look.glyph(Icon::ChevronLeft, 16, theme.secondary),
                    text("返回").size(14).font(SEMIBOLD)
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .height(Length::Fill)
            .align_y(Alignment::Center),
        )
        .padding(0)
        .height(28)
        .on_press(input(RoleInput::Open(None)))
        .style(controls::ink_style(secondary, ink));
        let title = if everyone {
            "預設權限".to_owned()
        } else {
            format!("編輯身分組 — {}", role.name)
        };
        let notice = match (lock, role.managed) {
            (Some(_), _) => lock_text(lock),
            (None, Some(RoleManager::Booster)) => {
                "此身分組由 Discord 為伺服器加成自動管理，無法手動指派給成員或刪除。"
            }
            (None, Some(_)) => "此身分組由整合自動管理。",
            (None, None) => "",
        };
        let mut parts: Vec<Element<'a, Message>> = vec![back.into(), form::title(theme, title)];
        if !notice.is_empty() {
            let raised = theme.raised;
            parts.push(
                container(text(notice).size(14).color(theme.secondary))
                    .padding([10, 12])
                    .width(Length::Fill)
                    .style(move |_| rounded(raised, 6))
                    .into(),
            );
        }
        let tab = |label: String, which: RoleTab, enabled: bool| {
            self.role_tab(
                label,
                draft.tab == which,
                enabled.then(|| input(RoleInput::Tab(which))),
            )
        };
        parts.push(
            row![
                tab("顯示".into(), RoleTab::Display, !everyone),
                tab("權限".into(), RoleTab::Permissions, true),
                tab(
                    format!("管理成員（{}）", role.members),
                    RoleTab::Members,
                    !everyone
                ),
            ]
            .spacing(24)
            .into(),
        );
        parts.push(form::rule(theme));
        parts.push(match draft.tab {
            RoleTab::Display => self.role_display(core, page, role, rules, editable, screen),
            RoleTab::Permissions => {
                self.role_permissions(page, role, rules, editable, lock.is_some(), notice)
            }
            RoleTab::Members => self.role_members(page, role, lock, everyone, ready),
        });
        column(parts)
            .spacing(form::GAP)
            .width(Length::Fill)
            .height(if draft.tab == RoleTab::Permissions {
                Length::Fill
            } else {
                Length::Shrink
            })
            .into()
    }

    /// A tab of the editor: its name, with the accent's line under it while
    /// it's open; greyed without a message.
    pub(super) fn role_tab(
        self,
        label: String,
        open: bool,
        press: Option<Message>,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let enabled = press.is_some();
        let (faint, ink, rest, accent) = (theme.faint, theme.text, theme.secondary, theme.accent);
        // The line takes the tab's width: a stack is as wide as its first
        // layer, its name.
        button(iced::widget::stack![
            container(text(label).size(15).font(SEMIBOLD))
                .padding(Padding {
                    top: 6.0,
                    left: 4.0,
                    right: 4.0,
                    ..Padding::ZERO
                })
                .height(TAB),
            container(controls::bar(
                if open { accent } else { Color::TRANSPARENT },
                Length::Fill,
                UNDERLINE
            ))
            .height(Length::Fill)
            .align_bottom(Length::Fill),
        ])
        .padding(0)
        .height(TAB)
        .on_press_maybe(press)
        .style(move |_, status| button::Style {
            text_color: if !enabled {
                faint
            } else if open || lights(status) {
                ink
            } else {
                rest
            },
            ..Default::default()
        })
        .into()
    }

    /// Display: the name, the colour, the icon and the two switches.
    pub(super) fn role_display(
        self,
        core: &'a ServerSettings,
        page: &'a RolesPage,
        role: &'a RoleDetail,
        rules: &RoleRules,
        editable: bool,
        screen: &'a Screen,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let Some(draft) = &page.open else {
            return Space::new().into();
        };
        let name = form::entry(theme, NAME, "", &draft.name)
            .on_input_maybe(editable.then_some(|text| input(RoleInput::Name(text))));
        column![
            form::group([form::heading(theme, "身分組名稱"), name.into()]),
            form::group([
                form::heading(theme, "身分組顏色"),
                form::note(
                    theme,
                    "成員會使用身分組清單中其最高身分組的顏色。"
                ),
                self.role_colours(draft.color, &draft.id, editable, screen),
            ]),
            self.role_icon(core, page, role, rules, editable, screen),
            form::switch(
                "將此身分組成員與線上成員分開顯示",
                draft.hoist,
                editable.then(|| input(RoleInput::Hoist)),
            )
            .view(self.cx.look),
            form::switch(
                "允許任何人 @提及此身分組",
                draft.mentionable,
                editable.then(|| input(RoleInput::Mentionable)),
            )
            .description(
                "注意：擁有「提及 @everyone、@here 與所有身分組」權限的成員，隨時都能提及此身分組。",
            )
            .view(self.cx.look),
        ]
        .spacing(20)
        .into()
    }

    /// The colours: Discord's default, its colours in a bright row and a
    /// dark one, and any other as hex, applied on Enter.
    pub(super) fn role_colours(
        self,
        colour: u32,
        role: &str,
        editable: bool,
        screen: &'a Screen,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let is_default = colour == 0 || colour == DEFAULT_ROLE_COLOR;
        let swatch = |ground: Color,
                      (width, height): (f32, f32),
                      chosen: bool,
                      tick: u32,
                      press: Option<Message>|
         -> Element<'a, Message> {
            let face: Element<'a, Message> = if chosen {
                self.cx.look.glyph(Icon::Check, tick, Color::WHITE).into()
            } else {
                Space::new().into()
            };
            button(container(face).center_x(width).center_y(height))
                .padding(0)
                .width(width)
                .height(height)
                .on_press_maybe(press)
                .style(move |_, _| button::Style {
                    background: Some(ground.into()),
                    border: crate::style::round(4),
                    ..Default::default()
                })
                .into()
        };
        let pick = |picked: u32| editable.then(|| input(RoleInput::Color(picked)));
        let swatches = |colours: &[u32]| {
            row(colours.iter().map(|picked| {
                swatch(
                    hex(*picked),
                    (SWATCH, SWATCH),
                    colour == *picked,
                    14,
                    pick(*picked),
                )
            }))
            .spacing(SWATCH_GAP)
        };
        let custom = !is_default && !ROLE_COLORS.contains(&colour);
        let typed = screen
            .roles
            .hex
            .as_ref()
            .filter(|(id, _)| id == role)
            .map(|(_, text)| text.clone());
        let shown = typed.unwrap_or_else(|| {
            format!(
                "#{:06x}",
                if colour == 0 {
                    DEFAULT_ROLE_COLOR
                } else {
                    colour
                }
            )
        });
        let field = controls::field(theme, HEX, "#99aab5", &shown, false, editable)
            .size(14)
            .padding([9.0, 10.0])
            .width(SMALL_FIELD);
        let hex_field: Element<'a, Message> = if editable {
            field
                .on_input(|text| local(Event::Hex(text)))
                .on_submit(local(Event::ApplyHex))
                .into()
        } else {
            field.into()
        };
        row![
            swatch(
                hex(DEFAULT_ROLE_COLOR),
                DEFAULT_SWATCH,
                is_default,
                20,
                pick(DEFAULT_ROLE_COLOR)
            ),
            column![swatches(&ROLE_COLORS[..10]), swatches(&ROLE_COLORS[10..])].spacing(SWATCH_GAP),
            swatch(role_colour(colour), (CUSTOM, CUSTOM), custom, 20, None),
            hex_field,
        ]
        .spacing(SWATCH_GAP)
        .align_y(Alignment::Center)
        .into()
    }

    /// The icon: the picture, the emoji or a placeholder in its box, what
    /// unlocks it, Choose Image and Remove Icon, and an emoji typed in.
    pub(super) fn role_icon(
        self,
        core: &'a ServerSettings,
        page: &'a RolesPage,
        role: &'a RoleDetail,
        rules: &RoleRules,
        editable: bool,
        screen: &'a Screen,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let Some(draft) = &page.open else {
            return Space::new().into();
        };
        let reading = core.reading.is_some();
        let unlocked = page.original.role_icons;
        let usable = editable && page.icon_editable(rules);
        let side_px = ICON_SHOWN as u32;
        let handle = match &draft.icon {
            PictureEdit::Keep => role
                .icon
                .as_deref()
                .and_then(|url| self.cx.picture(url, side_px, side_px, true)),
            PictureEdit::Reset => None,
            PictureEdit::New(picked) => self.cx.fit(&picked.preview, side_px, side_px, true),
        };
        let emoji = draft.emoji.as_deref().or(match draft.icon {
            PictureEdit::Keep => role.unicode_emoji.as_deref(),
            _ => None,
        });
        let has_icon = handle.is_some() || emoji.is_some();
        let shown: Element<'a, Message> = match (handle, emoji) {
            (Some(handle), _) => Pic::square(handle, ICON_SHOWN).into(),
            (None, Some(emoji)) => text(emoji.to_owned()).size(36).into(),
            (None, None) => self.cx.look.glyph(Icon::Image, 24, theme.muted).into(),
        };
        let sunken = theme.sunken;
        let mut side = column![].spacing(form::TIGHT);
        if !unlocked {
            side = side.push(form::note(theme, "等級 2 解鎖"));
        }
        if reading {
            side = side.push(form::note(theme, "讀取圖片中…"));
        }
        let mut buttons = vec![
            action(
                theme,
                "選擇圖片",
                Kind::Plain,
                (usable && !reading).then(|| message(SettingsEvent::Pick(ServerPicture::RoleIcon))),
            )
            .into(),
        ];
        if has_icon {
            buttons.push(
                action(
                    theme,
                    "移除圖示",
                    Kind::Ghost,
                    usable.then(|| message(SettingsEvent::Remove(ServerPicture::RoleIcon))),
                )
                .into(),
            );
        }
        side = side.push(form::buttons(buttons));
        let typed = screen.roles.emoji.as_str();
        let field = controls::field(theme, EMOJI, "表情符號", typed, false, usable)
            .size(14)
            .padding([9.0, 10.0])
            .width(SMALL_FIELD);
        let field: Element<'a, Message> = if usable {
            field
                .on_input(|text| local(Event::Emoji(text)))
                .on_submit(local(Event::UseEmoji))
                .into()
        } else {
            field.into()
        };
        side = side.push(form::buttons([
            field,
            action(
                theme,
                "使用表情符號",
                Kind::Ghost,
                (usable && !typed.is_empty()).then(|| local(Event::UseEmoji)),
            )
            .into(),
        ]));
        form::group([
            form::heading(theme, "身分組圖示"),
            form::note(
                theme,
                "上傳小於 256 KB 的圖片，或使用表情符號。建議至少 64x64 像素。若成員有多個身分組，將顯示其最高身分組的圖示。",
            ),
            row![
                container(shown)
                    .center(ICON_BOX)
                    .style(move |_| rounded(sunken, 8)),
                side
            ]
            .spacing(form::GAP)
            .align_y(Alignment::Center)
            .into(),
        ])
    }

    /// Permissions: the search, Clear permissions, and each group's
    /// switches the search finds, in a list of their own.
    pub(super) fn role_permissions(
        self,
        page: &'a RolesPage,
        role: &'a RoleDetail,
        rules: &RoleRules,
        editable: bool,
        locked: bool,
        notice: &'static str,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let Some(draft) = &page.open else {
            return Space::new().into();
        };
        let clearable = (0..64)
            .map(|bit| 1u64 << bit)
            .filter(|bit| draft.permissions & bit != 0)
            .all(|bit| rules.permission_lock(&role.id, bit, true).is_none());
        let may_clear = draft.permissions != 0 && clearable;
        let clear: Element<'a, Message> = action(
            theme,
            "清除權限",
            Kind::Ghost,
            (editable && may_clear).then(|| input(RoleInput::ClearPermissions)),
        )
        .into();
        let clear = if clearable {
            clear
        } else {
            tooltip(
                clear,
                controls::tip(
                    theme,
                    "你無法清除權限，因為這會移除你的一項或多項權限。",
                ),
                tooltip::Position::Top,
            )
            .into()
        };
        let query = page.permission_search.to_lowercase();
        let mut rows = column![].padding(Padding {
            right: 12.0,
            ..Padding::ZERO
        });
        let mut any = false;
        for group in &ROLE_PERMISSIONS {
            let shown: Vec<_> = group
                .permissions
                .iter()
                .filter(|info| page.original.community || !info.community)
                .filter(|info| {
                    query.is_empty()
                        || info.title.to_lowercase().contains(&query)
                        || info.description.to_lowercase().contains(&query)
                })
                .collect();
            if shown.is_empty() {
                continue;
            }
            any = true;
            rows = rows.push(
                container(form::heading(theme, group.heading.to_uppercase())).padding(Padding {
                    top: 16.0,
                    bottom: 8.0,
                    ..Padding::ZERO
                }),
            );
            for info in shown {
                let bit = 1u64 << info.bit;
                let on = draft.permissions & bit != 0;
                let why = match rules.permission_lock(&role.id, bit, on) {
                    Some(PermissionLock::NotHeld) => {
                        "你無法修改此權限，因為你的身分組都沒有這項權限。"
                    }
                    Some(PermissionLock::WouldLose) => {
                        "你無法修改此權限，因為移除它也會讓你失去這項權限。"
                    }
                    None => "",
                };
                let switch = form::switch(
                    info.title,
                    on,
                    (editable && why.is_empty()).then(|| input(RoleInput::Permission(bit))),
                )
                .description(info.description)
                .locked(if locked { notice } else { why });
                let mut entry = column![switch.view(self.cx.look)].spacing(4);
                if let Some(warning) = info.warning {
                    entry = entry.push(text(warning).size(14).font(BOLD).color(theme.text));
                }
                entry = entry.push(form::rule(theme));
                rows = rows.push(container(entry).padding(Padding {
                    top: 4.0,
                    bottom: 12.0,
                    ..Padding::ZERO
                }));
            }
        }
        let list: Element<'a, Message> = if any {
            scroll_view(rows)
                .style(scrollbar(theme))
                .height(Length::Fill)
                .into()
        } else {
            form::note(theme, "找不到權限")
        };
        column![
            row![
                search(
                    theme,
                    PERMISSION_SEARCH,
                    "搜尋權限",
                    &page.permission_search,
                    RoleInput::PermissionSearch
                ),
                clear
            ]
            .spacing(12)
            .align_y(Alignment::Center),
            list
        ]
        .spacing(form::GAP)
        .height(Length::Fill)
        .into()
    }
}
