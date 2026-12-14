//! Integrations (webhooks, bots and apps) and Server Template in a Discord
//! server's settings, with the questions Discord's client asks before
//! deleting a webhook or the template.

use iced::{
    Alignment, Element, Length,
    widget::{Space, column, container, row, text},
};
use yapfast_core::application::{IntegrationsPage, ServerExtraInput, ServerSettings, TemplatePage};

use super::{Drop, Event, Screen, View, message};
use crate::{
    app::Message,
    controls::{Kind, action},
    fonts::{BOLD, MEDIUM},
    form,
    style::rounded,
};

const CONFIRM_DIALOG: f32 = 440.0;

fn extra(input: ServerExtraInput) -> Message {
    message(Event::Extra(input))
}

fn webhook_kind_label(kind: u8) -> &'static str {
    match kind {
        1 => "傳入",
        2 => "頻道追蹤者",
        3 => "應用程式",
        _ => "Webhook",
    }
}

impl<'a> View<'a> {
    /// Server Settings > Integrations: the webhooks with Manage Webhooks,
    /// the bots and apps with Manage Server.
    pub(super) fn integrations_page(
        self,
        core: &'a ServerSettings,
        page: &'a IntegrationsPage,
        screen: &'a Screen,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let mut parts = vec![
            form::title(theme, "整合"),
            form::note(
                theme,
                "管理傳入 Webhook，並查看已連接到此伺服器的機器人或應用程式。",
            ),
        ];
        if let Some(webhooks) = &page.webhooks {
            parts.push(self.webhooks_group(core, page, webhooks, screen));
        }
        if let Some(integrations) = &page.integrations {
            let mut rows = column![].spacing(8).width(Length::Fill);
            if integrations.is_empty() {
                rows = rows.push(form::note(theme, "尚未連接任何應用程式或機器人。"));
            }
            for item in integrations {
                let surface = theme.raised;
                let mut detail = item.kind.clone();
                if let Some(account) = &item.account_name {
                    detail.push_str(" · ");
                    detail.push_str(account);
                }
                if !item.enabled {
                    detail.push_str(" · 已停用");
                }
                rows = rows.push(
                    container(
                        column![
                            text(&item.name).size(14).font(BOLD).color(theme.text),
                            text(detail).size(12).color(theme.muted),
                        ]
                        .spacing(2),
                    )
                    .padding([10, 12])
                    .width(Length::Fill)
                    .style(move |_| rounded(surface, 8)),
                );
            }
            parts.push(form::group([
                form::heading(theme, "機器人與應用程式"),
                rows.into(),
            ]));
        }
        form::page(parts)
    }

    fn webhooks_group(
        self,
        core: &'a ServerSettings,
        page: &'a IntegrationsPage,
        webhooks: &'a [yapfast_core::chat::ServerWebhook],
        screen: &'a Screen,
    ) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let ready = !page.busy;
        let channels = self.cx.app.settings_channels(&core.server, false);
        let channel_name = |id: Option<&str>| -> String {
            id.and_then(|id| {
                channels
                    .iter()
                    .find(|(cid, _)| cid == id)
                    .map(|(_, name)| format!("#{name}"))
            })
            .unwrap_or_else(|| "未知頻道".to_owned())
        };
        let selected_idx = page
            .new_channel
            .as_deref()
            .and_then(|id| channels.iter().position(|(cid, _)| cid == id))
            .or((!channels.is_empty()).then_some(0));
        let channel_labels: Vec<String> = channels.iter().map(|(_, n)| format!("#{n}")).collect();
        let channel_ids: Vec<String> = channels.iter().map(|(id, _)| id.clone()).collect();
        let channel_drop = form::dropdown(
            channel_labels,
            selected_idx,
            screen.open == Some(Drop::WebhookChannel),
            message(Event::Drop(Drop::WebhookChannel)),
            move |index| {
                if let Some(id) = channel_ids.get(index) {
                    extra(ServerExtraInput::WebhookChannel(id.clone()))
                } else {
                    Message::Nothing
                }
            },
        )
        .enabled(ready && !channels.is_empty())
        .view(self.cx.look);

        let create_row = row![
            form::entry(theme, "webhook-name", "Webhook 名稱", &page.new_name)
                .on_input_maybe(ready.then_some(|t| extra(ServerExtraInput::WebhookName(t))))
                .width(Length::FillPortion(2)),
            container(channel_drop).width(Length::FillPortion(2)),
            action(
                theme,
                "新增 Webhook",
                Kind::Primary,
                (ready && !channels.is_empty()).then(|| extra(ServerExtraInput::CreateWebhook)),
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let mut rows = column![].spacing(8).width(Length::Fill);
        if webhooks.is_empty() {
            rows = rows.push(form::note(theme, "此伺服器尚無 Webhook。"));
        }
        for hook in webhooks {
            let surface = theme.raised;
            let mut buttons: Vec<Element<'a, Message>> = Vec::new();
            if let Some(token) = hook.token.as_deref().filter(|token| !token.is_empty()) {
                let url = format!("https://discord.com/api/webhooks/{}/{token}", hook.id);
                buttons.push(
                    action(
                        theme,
                        "複製 Webhook URL",
                        Kind::Plain,
                        Some(message(Event::Copy(url))),
                    )
                    .into(),
                );
            }
            buttons.push(
                action(
                    theme,
                    "刪除 Webhook",
                    Kind::Danger,
                    ready.then(|| extra(ServerExtraInput::DeleteWebhook(hook.id.clone()))),
                )
                .into(),
            );
            let subtitle = format!(
                "{} · {}",
                webhook_kind_label(hook.kind),
                channel_name(hook.channel_id.as_deref())
            );
            rows = rows.push(
                container(
                    row![
                        column![
                            text(&hook.name).size(14).font(BOLD).color(theme.text),
                            text(subtitle).size(12).color(theme.muted),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        form::buttons(buttons),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                )
                .padding([10, 12])
                .width(Length::Fill)
                .style(move |_| rounded(surface, 8)),
            );
        }
        form::group([
            form::heading(theme, "WEBHOOK"),
            create_row.into(),
            rows.into(),
        ])
    }

    /// Server Settings > Server Template.
    pub(super) fn template_page(self, page: &'a TemplatePage) -> Element<'a, Message> {
        let theme = self.cx.look.theme;
        let ready = !page.busy;

        if let Some(template) = &page.template {
            let link = format!("https://discord.new/{}", template.code);
            let surface = theme.raised;
            let mut meta = format!("已使用 {} 次", template.usage_count);
            if !template.creator_name.is_empty() {
                meta.push_str(" · 建立者：");
                meta.push_str(&template.creator_name);
            }
            let mut buttons: Vec<Element<'a, Message>> = vec![
                action(
                    theme,
                    "複製連結",
                    Kind::Primary,
                    Some(message(Event::Copy(link.clone()))),
                )
                .into(),
            ];
            // Discord's client offers Sync only while the template is
            // behind the server.
            if template.is_dirty {
                buttons.push(
                    action(
                        theme,
                        "同步範本",
                        Kind::Plain,
                        ready.then(|| extra(ServerExtraInput::SyncTemplate)),
                    )
                    .into(),
                );
            }
            buttons.push(
                action(
                    theme,
                    "刪除範本",
                    Kind::Danger,
                    ready.then(|| extra(ServerExtraInput::DeleteTemplate)),
                )
                .into(),
            );
            let card = container(
                column![
                    text(&template.name).size(16).font(BOLD).color(theme.text),
                    if template.description.is_empty() {
                        Element::from(Space::new().height(0))
                    } else {
                        text(&template.description)
                            .size(13)
                            .color(theme.secondary)
                            .into()
                    },
                    text(meta).size(12).color(theme.muted),
                    text(link).size(13).font(MEDIUM).color(theme.accent),
                    if template.is_dirty {
                        Element::from(
                            text(
                                "* 你有尚未同步的變更。請同步範本，以更新其中的頻道、身分組與權限。",
                            )
                            .size(12)
                            .color(theme.secondary),
                        )
                    } else {
                        Element::from(Space::new().height(0))
                    },
                    form::buttons(buttons),
                ]
                .spacing(8),
            )
            .padding(14)
            .width(Length::Fill)
            .style(move |_| rounded(surface, 8));

            return form::page([
                form::title(theme, "伺服器範本"),
                form::note(
                    theme,
                    "分享可重複使用的藍圖，包含你伺服器的頻道、身分組與權限。",
                ),
                form::group([form::heading(theme, "範本連結"), card.into()]),
            ]);
        }

        form::page([
            form::title(theme, "伺服器範本"),
            form::note(
                theme,
                "產生範本連結，讓其他人能用你的頻道、身分組與設定建立新伺服器。",
            ),
            form::group([
                form::heading(theme, "範本標題"),
                form::entry(
                    theme,
                    "template-name",
                    "這個伺服器是為誰而設？例如：學校社團、藝術家社群",
                    &page.new_name,
                )
                .on_input_maybe(ready.then_some(|t| extra(ServerExtraInput::TemplateName(t))))
                .into(),
            ]),
            form::group([
                form::heading(theme, "範本說明"),
                form::entry(
                    theme,
                    "template-desc",
                    "大家可以在這個伺服器做什麼？",
                    &page.new_description,
                )
                .on_input_maybe(
                    ready.then_some(|t| extra(ServerExtraInput::TemplateDescription(t))),
                )
                .into(),
            ]),
            action(
                theme,
                "產生範本",
                Kind::Primary,
                page.ready()
                    .then(|| extra(ServerExtraInput::CreateTemplate)),
            )
            .into(),
        ])
    }

    /// The question Discord's client asks before deleting a webhook or the
    /// template.
    pub(super) fn extras_dialog(self, core: &'a ServerSettings) -> Option<Element<'a, Message>> {
        let (title, body, confirm) = match core.page.as_ref()? {
            yapfast_core::application::SettingsPage::Integrations(page) => {
                let name = &page.webhook(page.confirm.as_deref()?)?.name;
                (
                    format!("刪除 {name}"),
                    format!(
                        "確定要刪除 {name} Webhook 嗎？此操作無法復原。"
                    ),
                    "刪除",
                )
            }
            yapfast_core::application::SettingsPage::Template(page) if page.confirm => (
                "刪除範本".to_owned(),
                "確定要刪除你的範本嗎？這將使任何持有連結的人都無法再使用它。"
                    .to_owned(),
                "刪除範本",
            ),
            _ => return None,
        };
        let theme = self.cx.look.theme;
        let body = column![
            text(title).size(20).font(BOLD).color(theme.text),
            text(body).size(15).color(theme.secondary),
            row![
                Space::new().width(Length::Fill),
                action(
                    theme,
                    "取消",
                    Kind::Ghost,
                    Some(extra(ServerExtraInput::Cancel)),
                ),
                action(
                    theme,
                    confirm,
                    Kind::Danger,
                    Some(extra(ServerExtraInput::ConfirmDelete)),
                ),
            ]
            .spacing(8),
        ]
        .spacing(12)
        .padding(16);
        Some(crate::theme_art::panel_dialog(
            self.cx,
            body,
            CONFIRM_DIALOG,
            None,
            extra(ServerExtraInput::Cancel),
        ))
    }
}
