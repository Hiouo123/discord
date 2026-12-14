//! What the dialogs a clicked Discord link opens say: a scheduled event's,
//! a gift's and an application's authorization, each from its dialog's
//! state ([`EventDialog`], [`GiftDialog`], [`OAuthDialog`]), in Discord's
//! wording.

use super::{AppState, ROLE_PERMISSIONS};
use crate::{chat::GiftPreview, links};

/// A scheduled event's dialog: when and where it is, what it says, and how
/// changing interest in it goes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventPrompt {
    pub title: &'static str,
    /// The event, once found: its name, when it is, and where.
    pub found: bool,
    pub name: String,
    pub when: String,
    pub detail: String,
    /// What the event says about itself.
    pub description: String,
    /// What the main button does, such as "Interested"; empty for none.
    pub confirm: &'static str,
    pub busy: bool,
    /// How it's going, such as "This event is going on now.".
    pub status: &'static str,
    pub error: String,
}

/// A gift's dialog: what it grants, who sent it, and how redeeming goes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GiftPrompt {
    pub title: &'static str,
    pub found: bool,
    pub name: String,
    pub detail: String,
    /// What the main button does, such as "Redeem Gift"; empty for none.
    pub confirm: &'static str,
    /// The main button opens the gift in the browser, for a gift only
    /// Discord can redeem.
    pub browser: bool,
    pub busy: bool,
    pub status: &'static str,
    pub error: String,
}

/// An application's authorization: what it asks for, in words, the
/// servers it can be added to, and how authorizing goes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OAuthPrompt {
    pub title: String,
    pub found: bool,
    pub name: String,
    pub icon: Option<String>,
    /// What it says about itself, or the bot it adds.
    pub detail: String,
    /// What it asks for, a line each, and what of that can take over the
    /// account or a server, such as Administrator, in red above it.
    pub wants: String,
    pub warning: String,
    /// The servers it can be added to, by id and name, and which is
    /// chosen; offered to choose from when `guild_picker`.
    pub guilds: Vec<(String, String)>,
    pub guild_chosen: usize,
    pub guild_picker: bool,
    /// The one server a link names, which can't be changed.
    pub guild_name: String,
    /// Where Discord sends the person next when Yapfast won't open it,
    /// such as an app's own address, to copy.
    pub address: String,
    /// What the main button does, "Authorize"; empty for none.
    pub confirm: &'static str,
    pub busy: bool,
    pub status: &'static str,
    pub error: String,
}

/// Discord's Administrator permission, which grants every other.
pub const ADMINISTRATOR: u64 = 1 << 3;

impl AppState {
    /// The scheduled event a clicked event link opened, with its times in
    /// the 12-hour clock or not.
    pub fn event_prompt(&self, twelve_hour: bool) -> Option<EventPrompt> {
        let dialog = self.scheduled_event.as_ref()?;
        let preview = dialog.preview.as_ref();
        let when = preview
            .filter(|preview| preview.starts_at > 0)
            .map(|preview| {
                crate::clock::event(
                    preview.starts_at,
                    preview.ends_at,
                    crate::clock::now_ms() / 1000,
                    twelve_hour,
                )
            });
        let detail = preview.map(|preview| {
            let mut parts = Vec::new();
            if let Some(location) = &preview.location {
                parts.push(location.clone());
            } else if let Some(room) = &preview.room
                && let Some(found) = self.rooms.iter().find(|known| &known.id == room)
            {
                parts.push(format!("#{}", found.name));
            }
            if let Some(creator) = &preview.creator {
                parts.push(format!("由 {creator} 建立"));
            }
            if let Some(count) = preview.interested_count {
                parts.push(format!("{count} 人有興趣"));
            }
            parts.join(" · ")
        });
        let confirm = match preview {
            Some(preview) if !preview.over && preview.interested => "移除興趣",
            Some(preview) if !preview.over => "有興趣",
            _ => "",
        };
        let status = if dialog.resolving {
            "正在查詢活動…"
        } else if dialog.marking {
            "儲存中…"
        } else if preview.is_some_and(|preview| preview.over) {
            "此活動已結束。"
        } else if preview.is_some_and(|preview| preview.active) {
            "此活動正在進行中。"
        } else if preview.is_some_and(|preview| preview.interested) {
            "你對此活動有興趣。"
        } else {
            ""
        };
        Some(EventPrompt {
            title: "活動",
            found: preview.is_some(),
            name: preview.map_or_else(String::new, |preview| preview.name.clone()),
            when: when.unwrap_or_default(),
            detail: detail.unwrap_or_default(),
            description: preview
                .and_then(|preview| preview.description.clone())
                .unwrap_or_default(),
            confirm,
            busy: dialog.resolving || dialog.marking,
            status,
            error: dialog.error.clone().unwrap_or_default(),
        })
    }

    /// The gift a clicked gift link opened.
    pub fn gift_prompt(&self) -> Option<GiftPrompt> {
        let gift = self.gift.as_ref()?;
        let preview = gift.preview.as_ref();
        let detail = preview.map(|preview| {
            let mut parts = Vec::new();
            if let Some(plan) = &preview.plan {
                parts.push(plan.clone());
            }
            if let Some(gifter) = &preview.gifter {
                parts.push(format!("來自 {gifter}"));
            }
            parts.join(" · ")
        });
        let redeeming = self.redeeming_gifts.contains(&gift.code);
        let redeemable = !gift.redeemed && preview.is_some_and(GiftPreview::redeemable);
        let in_discord = !gift.redeemed && preview.is_some_and(|preview| preview.in_discord);
        let status = if gift.redeemed {
            "已兌換。好好享用！"
        } else if redeeming {
            "兌換中…"
        } else if gift.resolving {
            "正在查詢禮物…"
        } else if preview.is_some_and(|preview| preview.redeemed) {
            "你已經兌換過此禮物。"
        } else if preview.is_some_and(|preview| preview.spent) {
            "此禮物已被兌換。"
        } else if in_discord {
            "此禮物只能在 Discord 中兌換。請在瀏覽器中開啟它並在那裡兌換。"
        } else {
            ""
        };
        Some(GiftPrompt {
            title: "有人送你一份禮物",
            found: preview.is_some(),
            name: preview.map_or_else(String::new, |preview| preview.name.clone()),
            detail: detail.unwrap_or_default(),
            confirm: if redeemable {
                "兌換禮物"
            } else if in_discord {
                "在瀏覽器中開啟"
            } else {
                ""
            },
            browser: in_discord,
            busy: gift.resolving || redeeming,
            status,
            error: gift.error.clone().unwrap_or_default(),
        })
    }

    /// The application a clicked authorization link opened.
    pub fn oauth_prompt(&self) -> Option<OAuthPrompt> {
        let dialog = self.oauth.as_ref()?;
        let preview = dialog.preview.as_ref();
        let addable: Vec<(String, String)> = preview
            .map(|preview| {
                preview
                    .guilds
                    .iter()
                    .filter(|guild| guild.can_add)
                    .map(|guild| (guild.id.clone(), guild.name.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let guild_chosen = addable
            .iter()
            .position(|(id, _)| Some(id) == dialog.guild.as_ref())
            .unwrap_or_default();
        let detail = preview.and_then(|preview| {
            preview
                .about
                .clone()
                .filter(|about| !about.is_empty())
                .or_else(|| preview.bot.clone())
        });
        let wants = preview.map(|preview| {
            let mut lines: Vec<String> = preview
                .wants
                .iter()
                .map(|wants| format!("- {wants}"))
                .collect();
            if let Some(bits) = preview.permissions.filter(|bits| *bits != 0) {
                lines.push(format!("- 機器人權限：{}", permission_names(bits)));
            }
            match preview.redirect.as_deref() {
                Some(url) if links::openable(url) => {
                    let host = url
                        .split_once("://")
                        .map(|(_, rest)| rest)
                        .and_then(|rest| rest.split(['/', '?', '#']).next())
                        .unwrap_or_default();
                    lines.push(format!("之後 Discord 會將你送往 {host}。"));
                }
                Some(url) => lines.push(format!(
                    "之後 Discord 會把回應交給 {url}，Yapfast 不會開啟它。"
                )),
                None => {}
            }
            lines.join("\n")
        });
        let mut warnings = Vec::new();
        if preview.is_some_and(|preview| preview.controls_client) {
            warnings.push(
                "它要求控制你的 Discord 用戶端，幾乎能做你帳號能做的任何事。僅在你信任它能使用你的帳號時才授權。",
            );
        }
        if preview
            .and_then(|preview| preview.permissions)
            .is_some_and(|bits| bits & ADMINISTRATOR != 0)
        {
            warnings.push(
                "它的機器人要求管理員權限：伺服器中的每項權限、在每個頻道中，無論其身分組允許什麼。",
            );
        }
        let locked = preview.is_some_and(|preview| preview.guild_install && preview.guild_locked);
        let guild_picker =
            preview.is_some_and(|preview| preview.guild_install && !locked && !addable.is_empty());
        // A link that names its one server shows it, as it can't be changed.
        let locked_to = preview
            .filter(|_| locked)
            .zip(dialog.guild.as_ref())
            .and_then(|(preview, chosen)| preview.guilds.iter().find(|guild| &guild.id == chosen))
            .map(|guild| guild.name.clone());
        let blocked =
            preview.is_some_and(|preview| preview.guild_install && dialog.guild.is_none());
        let status = if dialog.resolving {
            "正在查詢應用程式…"
        } else if dialog.authorizing {
            "授權中…"
        } else if dialog.done && dialog.next.is_some() {
            "已授權。Discord 會將你送往這個地址，它不是網頁，因此 Yapfast 不會開啟它。若應用程式要求，請複製它。"
        } else if dialog.done {
            "已授權。"
        } else if !locked
            && preview.is_some_and(|preview| preview.guild_install && addable.is_empty())
        {
            "你沒有管理任何可加入它的伺服器。"
        } else if preview.is_some_and(|preview| preview.authorized) {
            "你之前已授權過。再次授權也沒問題。"
        } else {
            ""
        };
        Some(OAuthPrompt {
            title: match preview {
                Some(preview) => format!("授權 {}", preview.name),
                None => "授權".to_owned(),
            },
            found: preview.is_some(),
            name: preview.map_or_else(String::new, |preview| preview.name.clone()),
            icon: preview.and_then(|preview| preview.icon.clone()),
            detail: detail.unwrap_or_default(),
            wants: wants.unwrap_or_default(),
            warning: warnings.join("\n"),
            guilds: addable,
            guild_chosen,
            guild_picker,
            guild_name: locked_to.unwrap_or_default(),
            address: dialog.next.clone().unwrap_or_default(),
            confirm: if preview.is_some() && !dialog.done && !blocked {
                "授權"
            } else {
                ""
            },
            busy: dialog.resolving || dialog.authorizing,
            status,
            error: dialog.error.clone().unwrap_or_default(),
        })
    }
}

/// A bot's asked-for permissions, by the titles of a role's switches,
/// and how many more it asks for that no switch shows.
pub fn permission_names(bits: u64) -> String {
    let mut named = 0u64;
    let mut names: Vec<&str> = Vec::new();
    for permission in ROLE_PERMISSIONS
        .iter()
        .flat_map(|group| group.permissions.iter())
    {
        let bit = 1u64 << permission.bit;
        if bits & bit != 0 && named & bit == 0 {
            named |= bit;
            names.push(permission.title);
        }
    }
    let more = (bits & !named).count_ones();
    let more = match (more, names.is_empty()) {
        (0, _) => None,
        (1, true) => Some("有 1 項 Yapfast 無法命名的權限".to_owned()),
        (count, true) => Some(format!("有 {count} 項 Yapfast 無法命名的權限")),
        (1, false) => Some("還有 1 項權限".to_owned()),
        (count, false) => Some(format!("還有 {count} 項權限")),
    };
    match (names.pop(), more) {
        (Some(last), Some(more)) => {
            names.push(last);
            format!("{} 和 {more}", names.join(", "))
        }
        (Some(last), None) if names.is_empty() => last.to_owned(),
        (Some(last), None) => format!("{} 和 {last}", names.join(", ")),
        (None, more) => more.unwrap_or_default(),
    }
}
