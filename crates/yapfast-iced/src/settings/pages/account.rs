//! My Account: this account's card with its profile and status, reconnect
//! and sign out; and what the account's buttons do, the blocked list's
//! Show more among them.

use iced::{
    Alignment, Element, Length,
    widget::{Space, column, row, text},
};
use yapfast_core::{application::Action, chat::RelationshipChange};

use super::{AccountEvent, UsernameDraft, account_message};
use crate::settings::{Event, Page, Settings};
use crate::{
    app::Message,
    controls::{Kind, action, field},
    ctx::{Cx, Request, Screen},
    fonts::BOLD,
    form::{self},
    people::StatusInk,
    pictures::Icon,
};

/// The new username's field in the "Change your username" dialog, which
/// takes the keys as the dialog opens.
pub(in crate::settings) const USERNAME_FIELD: &str = "account-username";

/// The Discord account's blocked list shows five more at a time.
pub(in crate::settings) const BLOCKED_STEP: usize = 5;

/// The multi-open profile this window runs, from `--profile`.
pub(in crate::settings) fn current_profile() -> Option<String> {
    std::env::var("YAPFAST_PROFILE").ok().filter(|name| !name.is_empty())
}

/// Keeps the shared profile registry's display info for this window's
/// profile current (name and avatar only, never a token).
fn remember_profile(cx: &Cx<'_>) {
    let Some(name) = current_profile() else { return };
    let state = cx.state();
    let Some(display) = state.account_name.clone().filter(|name| !name.is_empty()) else {
        return;
    };
    if let Ok(base) = yapfast_core::default_directory() {
        let entry = yapfast_core::profiles::Entry {
            name,
            display,
            username: state.account_username.clone().unwrap_or_default(),
            avatar: state.account_avatar.clone().unwrap_or_default(),
        };
        if !yapfast_core::profiles::list(&base).contains(&entry) {
            yapfast_core::profiles::upsert(&base, entry);
        }
    }
}

impl Settings {
    /// The username dialog closes once Discord took the name it sent.
    pub fn account_sync(&mut self, cx: &mut Cx<'_>) {
        remember_profile(cx);
        if let Some(draft) = &self.username_draft
            && draft.submitted
            && !cx.state().username_saving
            && cx.state().username_error.is_none()
        {
            self.username_draft = None;
            cx.touch();
        }
    }

    pub(in crate::settings) fn account_event(&mut self, event: AccountEvent, cx: &mut Cx<'_>) {
        let action = match event {
            AccountEvent::Reconnect => Action::RetrySync,
            AccountEvent::CustomStatus => {
                cx.request(Request::Close(Screen::Settings));
                Action::OpenStatusEditor
            }
            AccountEvent::EditUsername => {
                let current = cx.state().account_username.clone().unwrap_or_default();
                self.username_draft = Some(UsernameDraft {
                    username: current,
                    password: String::new(),
                    submitted: false,
                });
                Action::ClearUsernameError
            }
            // It stays open while Discord answers, as Discord's does.
            AccountEvent::CancelUsername => {
                if cx.state().username_saving {
                    return;
                }
                self.username_draft = None;
                Action::ClearUsernameError
            }
            AccountEvent::UsernameInput(value) => {
                if let Some(draft) = &mut self.username_draft {
                    draft.username = value;
                    draft.submitted = false;
                }
                Action::ClearUsernameError
            }
            AccountEvent::PasswordInput(value) => {
                if let Some(draft) = &mut self.username_draft {
                    draft.password = value;
                    draft.submitted = false;
                }
                Action::ClearUsernameError
            }
            AccountEvent::SaveUsername => {
                let Some(draft) = &mut self.username_draft else {
                    return;
                };
                draft.submitted = true;
                Action::ChangeUsername {
                    username: draft.username.clone(),
                    password: draft.password.clone(),
                }
            }
            AccountEvent::SignOut => {
                cx.request(Request::Close(Screen::Settings));
                Action::Logout
            }
            AccountEvent::Unlink => Action::UnlinkDiscord,
            AccountEvent::Unblock(user) => Action::ChangeRelationship {
                user,
                change: RelationshipChange::Unblock,
                location: "ContextMenu",
            },
            AccountEvent::MoreBlocked => {
                self.blocked_shown += BLOCKED_STEP;
                return;
            }
            AccountEvent::Unignore(user) => Action::ChangeRelationship {
                user,
                change: RelationshipChange::Unignore,
                location: "ContextMenu",
            },
            AccountEvent::MoreIgnored => {
                self.ignored_shown += BLOCKED_STEP;
                return;
            }
            AccountEvent::Open(page) => {
                crate::browser::open(page);
                return;
            }
            AccountEvent::ProfileOpen(name) => {
                if let Err(error) = yapfast_core::profiles::spawn(name.as_deref()) {
                    tracing::warn!(%error, "could not open another window");
                }
                return;
            }
            AccountEvent::ProfileAdd => {
                if let Ok(base) = yapfast_core::default_directory() {
                    let name = yapfast_core::profiles::next_name(&base);
                    yapfast_core::profiles::upsert(
                        &base,
                        yapfast_core::profiles::Entry {
                            name: name.clone(),
                            ..Default::default()
                        },
                    );
                    if let Err(error) = yapfast_core::profiles::spawn(Some(&name)) {
                        tracing::warn!(%error, "could not open another window");
                    }
                }
                cx.touch();
                return;
            }
            AccountEvent::ProfileRemoveAsk(name) => {
                // A profile another window runs can't be removed; say so
                // instead of offering a confirmation that would fail.
                if let Ok(base) = yapfast_core::default_directory()
                    && yapfast_core::profiles::running(&base, &name)
                {
                    self.profile_error =
                        Some("該帳號的視窗還開著，請先關閉該視窗再移除。".to_owned());
                } else {
                    self.profile_error = None;
                    self.profile_removing = Some(name);
                }
                cx.touch();
                return;
            }
            AccountEvent::ProfileRemoveConfirm(name) => {
                self.profile_removing = None;
                if current_profile().as_deref() != Some(name.as_str())
                    && let Ok(base) = yapfast_core::default_directory()
                {
                    match yapfast_core::profiles::remove(&base, &name) {
                        Ok(()) => self.profile_error = None,
                        Err(error) => {
                            tracing::warn!(%error, "could not remove the profile");
                            self.profile_error = Some(error.to_string());
                        }
                    }
                }
                cx.touch();
                return;
            }
            AccountEvent::ProfileRemoveCancel => {
                self.profile_removing = None;
                cx.touch();
                return;
            }
        };
        cx.dispatch(action);
    }
}

impl<'a> Page<'a> {
    /// Discord's "Change your username" dialog over Settings, while its
    /// Edit is open: the new username, the current password, and Done.
    pub(in crate::settings) fn username_dialog(self) -> Option<Element<'a, Message>> {
        let draft = self.s.username_draft.as_ref()?;
        let theme = self.cx.look.theme;
        let state = self.cx.state;
        let saving = state.username_saving;
        let save = (!saving && !draft.username.trim().is_empty() && !draft.password.is_empty())
            .then(|| account_message(AccountEvent::SaveUsername));
        let cancel = account_message(AccountEvent::CancelUsername);
        let mut username = field(theme, USERNAME_FIELD, "", &draft.username, false, !saving);
        let mut password = field(
            theme,
            "account-password",
            "",
            &draft.password,
            true,
            !saving,
        );
        if !saving {
            username = username
                .on_input(|value| account_message(AccountEvent::UsernameInput(value)))
                .on_submit_maybe(save.clone());
            password = password
                .on_input(|value| account_message(AccountEvent::PasswordInput(value)))
                .on_submit_maybe(save.clone());
        }
        let mut body = column![
            self.cx
                .look
                .dialog_head("變更你的使用者名稱", cancel.clone()),
            form::note(theme, "請輸入新的使用者名稱和你現有的密碼。"),
            column![
                form::heading(theme, "使用者名稱"),
                username,
                form::note(
                    theme,
                    "請僅使用數字、字母、底線 _ 或句點。"
                ),
            ]
            .spacing(8),
            column![form::heading(theme, "目前的密碼"), password].spacing(8),
        ]
        .spacing(16)
        .padding(20);
        if let Some(error) = &state.username_error {
            body = body.push(form::error(theme, error.as_str()).width(Length::Fill));
        }
        body = body.push(
            row![
                Space::new().width(Length::Fill),
                action(
                    theme,
                    "取消",
                    Kind::Ghost,
                    (!saving).then(|| cancel.clone())
                ),
                action(
                    theme,
                    if saving { "儲存中..." } else { "完成" },
                    Kind::Primary,
                    save
                ),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        );
        let width = (self.cx.look.window.width - 48.0).min(440.0);
        Some(crate::dialog::dialog(theme, body.into(), width, cancel))
    }

    /// Multi-open: every remembered profile, each opening its own window
    /// with its own account; adding one signs in on a fresh profile.
    pub(in crate::settings) fn profiles_card(self) -> form::Section<'a, Message> {
        let look = self.cx.look;
        let theme = look.theme;
        let current = current_profile();
        let mut card = form::section("多開與帳號");
        let row_for = |name: Option<String>,
                       title: String,
                       hint: String,
                       avatar: Option<String>,
                       removing: bool| {
            let here = current == name;
            let mut end = row![].spacing(8).align_y(Alignment::Center);
            if here {
                end = end.push(text("目前視窗").size(13).color(theme.muted));
            } else {
                end = end.push(
                    action(
                        theme,
                        "開新視窗",
                        Kind::Plain,
                        Some(account_message(AccountEvent::ProfileOpen(name.clone()))),
                    )
                    .small(),
                );
            }
            if let Some(name) = &name
                && !here
            {
                if removing {
                    end = end
                        .push(
                            action(
                                theme,
                                "確定移除",
                                Kind::Danger,
                                Some(account_message(AccountEvent::ProfileRemoveConfirm(
                                    name.clone(),
                                ))),
                            )
                            .small(),
                        )
                        .push(
                            action(
                                theme,
                                "取消",
                                Kind::Ghost,
                                Some(account_message(AccountEvent::ProfileRemoveCancel)),
                            )
                            .small(),
                        );
                } else {
                    end = end.push(
                        action(
                            theme,
                            "移除",
                            Kind::Ghost,
                            Some(account_message(AccountEvent::ProfileRemoveAsk(
                                name.clone(),
                            ))),
                        )
                        .small(),
                    );
                }
            }
            let face = self.cx.face(crate::pictures::Face::new(
                avatar.as_deref().filter(|avatar| !avatar.is_empty()),
                &title,
                32.0,
            ));
            form::setting(title)
                .hint(hint)
                .end(row![face, end].spacing(12).align_y(Alignment::Center))
                .view(look)
        };
        card = card.push(row_for(
            None,
            "主要帳號".to_owned(),
            "預設設定檔".to_owned(),
            None,
            false,
        ));
        if let Ok(base) = yapfast_core::default_directory() {
            for entry in yapfast_core::profiles::list(&base) {
                let title = if entry.display.is_empty() {
                    entry.name.clone()
                } else {
                    entry.display.clone()
                };
                let hint = if entry.username.is_empty() {
                    entry.name.clone()
                } else {
                    format!("@{} · {}", entry.username, entry.name)
                };
                let removing = self.s.profile_removing.as_deref() == Some(entry.name.as_str());
                card = card.push(row_for(
                    Some(entry.name),
                    title,
                    hint,
                    Some(entry.avatar),
                    removing,
                ));
            }
        }
        if let Some(error) = &self.s.profile_error {
            card = card.push(
                form::setting("無法移除帳號")
                    .hint(error.clone())
                    .view(look),
            );
        }
        card.push(
            form::setting("新增帳號")
                .hint("開一個新視窗，用另一個帳號登入；每個視窗的登入與設定互不干擾。")
                .end(
                    action(
                        theme,
                        "新增",
                        Kind::Primary,
                        Some(account_message(AccountEvent::ProfileAdd)),
                    )
                    .small(),
                )
                .view(look),
        )
    }

    /// Two cards. Account: who's signed in, with Edit profile, the Discord
    /// username and the custom status. This device: where the login is
    /// kept, Reconnect while offline, and signing out.
    pub(in crate::settings) fn account_page(self) -> Element<'a, Message> {
        let look = self.cx.look;
        let theme = look.theme;
        let state = self.cx.state;
        let account = self.cx.account;
        let linked = self.linked();
        let ink = crate::theme::rgb(theme.text);
        let avatar = self.cx.face(
            crate::pictures::Face::new(account.avatar.as_deref(), &account.name, 64.0)
                .decoration(state.account_decoration.as_deref(), false),
        );
        let identity = row![
            account.viewable_avatar(avatar),
            column![
                text(account.name.as_str())
                    .size(20)
                    .font(BOLD)
                    .color(theme.text)
                    .wrapping(text::Wrapping::None),
                self.cx
                    .status_line(&account.status, StatusInk::under_name(theme, 1.0))
            ]
            .spacing(2)
            .width(Length::Fill)
        ]
        .push(linked.then(|| {
            action(
                theme,
                "編輯個人檔案",
                Kind::Plain,
                Some(crate::app::settings(Event::EditProfile)),
            )
            .small()
            .icon(look.icon(Icon::UserPen, 16, ink))
        }))
        .spacing(16)
        .align_y(Alignment::Center);
        let mut card = form::section("帳號").push(form::padded(
            self.cx.cover(crate::privacy::Detail::Account, identity),
        ));
        if linked && !state.preview {
            card = card.push(
                form::setting("使用者名稱")
                    .hint(state.account_username.as_deref().unwrap_or("尚未設定"))
                    .end(
                        action(
                            theme,
                            "編輯",
                            Kind::Plain,
                            Some(account_message(AccountEvent::EditUsername)),
                        )
                        .small(),
                    )
                    .view(look),
            );
        }
        if linked {
            card = card.push(
                form::setting("自訂狀態")
                    .hint("你名字下方的文字與表情符號。")
                    .end(
                        action(
                            theme,
                            if state.custom_status.is_some() {
                                "變更自訂狀態"
                            } else {
                                "設定自訂狀態"
                            },
                            Kind::Plain,
                            Some(account_message(AccountEvent::CustomStatus)),
                        )
                        .small()
                        .icon(look.icon(Icon::SmilePlus, 16, ink)),
                    )
                    .view(look),
            );
        }
        let mut device = form::section("此裝置");
        if let Some(storage) = state.storage {
            device = device.push(
                form::setting("登入資訊的儲存位置")
                    .hint(storage)
                    .view(look),
            );
        }
        if !state.preview && !state.online {
            device = device.push(
                form::setting("幸運術 目前離線")
                    .hint("重新連線會要求 Discord 立即再試一次。")
                    .end(
                        action(
                            theme,
                            "重新連線",
                            Kind::Plain,
                            (!state.busy).then_some(account_message(AccountEvent::Reconnect)),
                        )
                        .small()
                        .icon(look.icon(Icon::Refresh, 16, ink)),
                    )
                    .view(look),
            );
        }
        let leave = if state.preview {
            form::setting("你正在預覽模式中").end(
                action(
                    theme,
                    "返回登入",
                    Kind::Plain,
                    Some(account_message(AccountEvent::SignOut)),
                )
                .small()
                .icon(look.icon(Icon::LogOut, 16, ink)),
            )
        } else {
            form::setting("登出 幸運術")
                .hint("在此裝置上登出這個帳號。")
                .end(
                    action(
                        theme,
                        "登出",
                        Kind::Danger,
                        (!state.busy && state.sending.is_none())
                            .then_some(account_message(AccountEvent::SignOut)),
                    )
                    .small()
                    .icon(look.icon(
                        Icon::LogOut,
                        16,
                        crate::theme::rgb(theme.on_danger),
                    )),
                )
        };
        device = device.push(leave.view(look));
        let profiles = self.profiles_card();
        form::sections(
            card.view(look)
                .into_iter()
                .chain(device.view(look))
                .chain(profiles.view(look)),
        )
    }
}
