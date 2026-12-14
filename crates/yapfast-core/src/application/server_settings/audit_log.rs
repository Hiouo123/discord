//! Audit Log, as Discord's server settings show it: who did what, newest
//! first, with the lines each row's arrow opens. Each page Discord sends is
//! put into Discord's sentences once, as it arrives, and only those are
//! kept. The templates are Discord's own, from its web client; see "Audit
//! Log" in docs/discord/server-settings.md.

use std::collections::HashMap;

use serde_json::Value;

use super::*;
use crate::chat::{AuditChange, AuditEntry, AuditLog, AuditQuery, AuditUser};

/// How many entries Discord sends at a time; a page this long may have
/// older ones.
pub const AUDIT_PAGE: usize = 50;

/// Entries within this many seconds of the first, by the same moderator to
/// the same thing, show as one row, as in Discord's client.
const GROUP_SECONDS: u64 = 30 * 60;

/// The most entries a row takes in.
const GROUP_MOST: usize = 50;

/// Discord's epoch, in Unix milliseconds, from which snowflakes count.
const DISCORD_EPOCH: u64 = 1_420_070_400_000;

/// Discord's "Filter by Action", in its order: each action's number and
/// name.
pub const AUDIT_ACTIONS: [(u16, &str); 68] = [
    (1, "更新伺服器"),
    (10, "建立頻道"),
    (11, "更新頻道"),
    (12, "刪除頻道"),
    (13, "建立頻道權限"),
    (14, "更新頻道權限"),
    (15, "刪除頻道權限"),
    (16, "移動頻道"),
    (20, "踢出成員"),
    (21, "清除成員"),
    (22, "停權成員"),
    (23, "解除停權成員"),
    (24, "更新成員"),
    (25, "更新成員身分組"),
    (26, "移動成員"),
    (27, "中斷成員連線"),
    (28, "新增機器人"),
    (110, "建立討論串"),
    (111, "更新討論串"),
    (112, "刪除討論串"),
    (30, "建立身分組"),
    (31, "更新身分組"),
    (32, "刪除身分組"),
    (33, "移動身分組"),
    (163, "建立自訂問題"),
    (164, "更新自訂問題"),
    (165, "刪除自訂問題"),
    (166, "建立新手引導"),
    (167, "更新新手引導"),
    (190, "建立伺服器指南"),
    (191, "更新伺服器指南"),
    (40, "建立邀請"),
    (41, "更新邀請"),
    (42, "刪除邀請"),
    (50, "建立 Webhook"),
    (51, "更新 Webhook"),
    (52, "刪除 Webhook"),
    (60, "建立表情符號"),
    (61, "更新表情符號"),
    (62, "刪除表情符號"),
    (72, "刪除訊息"),
    (73, "大量刪除訊息"),
    (74, "釘選訊息"),
    (75, "取消釘選訊息"),
    (80, "建立整合"),
    (81, "更新整合"),
    (82, "刪除整合"),
    (90, "建立貼圖"),
    (91, "更新貼圖"),
    (92, "刪除貼圖"),
    (83, "開始舞台"),
    (84, "更新舞台"),
    (85, "結束舞台"),
    (100, "建立活動"),
    (101, "更新活動"),
    (102, "取消活動"),
    (121, "更新指令權限"),
    (143, "AutoMod 封鎖訊息"),
    (140, "建立 AutoMod 規則"),
    (141, "更新 AutoMod 規則"),
    (142, "取消 AutoMod 規則"),
    (171, "在首頁精選項目"),
    (172, "從首頁移除項目"),
    (130, "建立音效板音效"),
    (131, "更新音效板音效"),
    (132, "刪除音效板音效"),
    (192, "建立語音頻道狀態"),
    (193, "刪除語音頻道狀態"),
];

/// The permissions a change grants or denies, by bit, in the order and
/// with the names Discord's log lists them.
const PERMISSION_NAMES: [(u8, &str); 52] = [
    (0, "建立邀請"),
    (1, "踢出成員"),
    (2, "停權成員"),
    (3, "管理員"),
    (4, "管理頻道"),
    (5, "管理伺服器"),
    (19, "檢視伺服器洞察"),
    (41, "檢視伺服器訂閱洞察"),
    (26, "變更暱稱"),
    (27, "管理暱稱"),
    (28, "管理身分組"),
    (29, "管理 Webhook"),
    (43, "建立表情"),
    (30, "管理表情"),
    (7, "檢視稽核紀錄"),
    (10, "檢視頻道"),
    (11, "傳送訊息"),
    (12, "傳送 TTS 訊息"),
    (31, "使用應用程式指令"),
    (13, "管理訊息"),
    (14, "嵌入連結"),
    (15, "附加檔案"),
    (16, "閱讀訊息紀錄"),
    (17, "提及 @everyone、@here 與所有身分組"),
    (18, "使用外部表情符號"),
    (37, "使用外部貼圖"),
    (6, "新增反應"),
    (20, "連線"),
    (21, "說話"),
    (22, "靜音成員"),
    (23, "拒聽成員"),
    (24, "移動成員"),
    (25, "使用語音活動"),
    (8, "優先發言者"),
    (9, "影片"),
    (42, "使用音效板"),
    (45, "使用外部音效"),
    (32, "申請發言"),
    (39, "使用活動"),
    (44, "建立活動"),
    (33, "管理活動"),
    (35, "建立公開討論串"),
    (36, "建立私人討論串"),
    (38, "在討論串中傳送訊息"),
    (34, "管理討論串"),
    (40, "將成員逾時"),
    (48, "設定語音頻道狀態"),
    (49, "建立投票"),
    (46, "傳送語音訊息"),
    (50, "使用外部應用程式"),
    (51, "釘選訊息"),
    (52, "略過慢速模式"),
];

/// A piece of a sentence: plain, in bold, or a time in bold, which the
/// screen words as "Today at 16:20".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span<'a> {
    Text(&'a str),
    Bold(&'a str),
    /// Unix seconds.
    Time(u64),
}

/// Marks bold in [`Words`], and a time's start and end.
const BOLD: char = '\u{1}';
const TIME: char = '\u{2}';

/// A sentence of Audit Log's, held as one string: a row holds only this,
/// not a string for each of its pieces.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Words(String);

impl Words {
    fn new(pieces: Vec<Piece>) -> Self {
        let mut words = String::new();
        // The marks can't come from Discord's names.
        let push = |words: &mut String, text: &str| {
            words.extend(text.chars().filter(|c| *c != BOLD && *c != TIME));
        };
        for piece in pieces {
            match piece {
                Piece::Text(text) => push(&mut words, &text),
                Piece::Bold(text) => {
                    words.push(BOLD);
                    push(&mut words, &text);
                    words.push(BOLD);
                }
                Piece::Time(seconds) => {
                    words.push(TIME);
                    words.push_str(&seconds.to_string());
                    words.push(TIME);
                }
            }
        }
        words.shrink_to_fit();
        Self(words)
    }

    /// The sentence's pieces, in order.
    pub fn spans(&self) -> impl Iterator<Item = Span<'_>> {
        let mut rest = self.0.as_str();
        std::iter::from_fn(move || {
            let mut chars = rest.chars();
            let mark = chars.next()?;
            let (inside, after) = if mark == BOLD || mark == TIME {
                let inside = chars.as_str();
                let end = inside.find(mark).unwrap_or(inside.len());
                (&inside[..end], inside.get(end + 1..).unwrap_or_default())
            } else {
                let end = rest.find([BOLD, TIME]).unwrap_or(rest.len());
                (&rest[..end], &rest[end..])
            };
            rest = after;
            Some(match mark {
                BOLD => Span::Bold(inside),
                TIME => Span::Time(inside.parse().unwrap_or_default()),
                _ => Span::Text(inside),
            })
        })
    }
}

/// A piece of a sentence as it's made.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Piece {
    Text(String),
    Bold(String),
    Time(u64),
}

/// Whether an action made, changed or removed something, which colours
/// its lines' numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuditKind {
    Create,
    Update,
    Delete,
}

/// A line a row's arrow opens, and the items under it, such as the
/// permissions a role was granted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditLine {
    pub words: Words,
    pub items: Vec<String>,
}

/// A row of Audit Log: an entry, or several close together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditRow {
    /// Its oldest entry's id, from which an older page starts.
    pub id: u64,
    /// Who did it, in [`AuditLogPage::actors`]; none for AutoMod, or
    /// someone Discord didn't name.
    pub actor: Option<u32>,
    pub title: Words,
    /// When its first and last entries were, in Unix seconds.
    pub start: u64,
    pub end: u64,
    pub kind: AuditKind,
    pub lines: Vec<AuditLine>,
}

/// Something done on Audit Log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuditInput {
    /// Shows only what a user did, by id, or everyone's.
    User(Option<String>),
    /// Shows only an action, by its number, or all.
    Action(Option<u16>),
    /// Fetches older entries.
    More,
    /// Opens a row's lines, by its place in the list, or closes them.
    Toggle(usize),
}

/// Audit Log, as fetched so far.
#[derive(Clone, Debug, Default)]
pub struct AuditLogPage {
    pub rows: Vec<AuditRow>,
    /// Discord may have older entries.
    pub older: bool,
    /// What Discord is asked for.
    pub asking: Option<AuditQuery>,
    pub user: Option<String>,
    pub action: Option<u16>,
    /// Who the fetched entries name as having done something, for the
    /// user filter, by id.
    pub actors: Vec<(String, AuditUser)>,
    /// The row whose lines show, by its place in the list.
    pub open: Option<usize>,
    /// Discord didn't send the newest entries.
    pub failed: bool,
    /// The names of things the fetched entries deleted, by id.
    deleted: HashMap<String, String>,
}

impl AuditLogPage {
    /// Waiting for Discord.
    pub fn fetching(&self) -> bool {
        self.asking.is_some()
    }

    /// Discord sent `log`, for `query`: the first page, or older entries.
    pub(super) fn take(&mut self, query: &AuditQuery, log: AuditLog, known: &Known<'_>) {
        self.asking = None;
        self.failed = false;
        self.older = log.entries.len() >= AUDIT_PAGE;
        if query.before.is_none() {
            self.rows.clear();
            self.open = None;
        }
        let AuditLog {
            entries,
            users,
            names,
        } = log;
        for id in entries.iter().filter_map(|entry| entry.user.as_ref()) {
            if let Some(user) = users.get(id)
                && !self.actors.iter().any(|(known, _)| known == id)
            {
                self.actors.push((id.clone(), user.clone()));
            }
        }
        for entry in &entries {
            if let (AuditKind::Delete, Some(target)) = (kind(entry.action), &entry.target)
                && let Some(name) = deleted_name(entry)
            {
                self.deleted.insert(target.clone(), name);
            }
        }
        let render = Render {
            users: &users,
            actors: &self.actors,
            names: &names,
            deleted: &self.deleted,
            known,
        };
        let rows: Vec<AuditRow> = group(entries)
            .iter()
            .rev()
            .filter_map(|group| render.row(group))
            .collect();
        self.rows.extend(rows);
    }

    /// What to ask Discord for to show `user`'s and `action`'s entries
    /// from the newest, or `None` while it's busy, as Discord's client
    /// ignores a filter then.
    pub(super) fn filter(
        &mut self,
        user: Option<String>,
        action: Option<u16>,
    ) -> Option<AuditQuery> {
        if self.fetching() || (user == self.user && action == self.action) {
            return None;
        }
        self.user = user;
        self.action = action;
        self.rows.clear();
        self.open = None;
        self.older = false;
        self.ask(None)
    }

    /// What to ask Discord for to show older entries.
    pub(super) fn more(&mut self) -> Option<AuditQuery> {
        if self.fetching() || !self.older {
            return None;
        }
        let before = self.rows.last()?.id.to_string();
        self.ask(Some(before))
    }

    fn ask(&mut self, before: Option<String>) -> Option<AuditQuery> {
        let query = AuditQuery {
            before,
            user: self.user.clone(),
            action: self.action,
        };
        self.asking = Some(query.clone());
        Some(query)
    }

    /// Opens a row's lines, or closes them if they're open; one row's
    /// show at a time.
    pub(super) fn toggle(&mut self, row: usize) {
        if self.open == Some(row) {
            self.open = None;
        } else if self.rows.get(row).is_some_and(|row| !row.lines.is_empty()) {
            self.open = Some(row);
        }
    }

    /// Discord didn't send what was asked.
    pub(super) fn refused(&mut self) {
        let Some(query) = self.asking.take() else {
            return;
        };
        // Older entries that fail only stop loading, as in Discord's
        // client.
        if query.before.is_none() {
            self.failed = true;
            self.rows.clear();
        }
    }
}

/// What the open server knows, for naming the channels, roles and emoji
/// entries refer to.
pub(super) struct Known<'a> {
    pub app: &'a Application,
    pub server: &'a str,
}

impl Known<'_> {
    fn guild(&self) -> String {
        self.app
            .state
            .servers
            .iter()
            .find(|known| known.id == self.server)
            .map(|known| known.name.clone())
            .unwrap_or_default()
    }

    /// A channel as Discord's log names it: `#name` for one that holds
    /// messages, `name` for a voice channel, category or thread.
    fn channel(&self, id: &str) -> Option<String> {
        #[cfg(feature = "discord")]
        if let Some((server, _, _)) = self.app.discord_place(self.server) {
            if let Some(channel) = server.text_channels.iter().find(|channel| channel.id == id) {
                return Some(format!("#{}", channel.name));
            }
            return server
                .voice_channels
                .iter()
                .chain(&server.threads)
                .find(|channel| channel.id == id)
                .map(|channel| channel.name.clone())
                .or_else(|| {
                    server
                        .categories
                        .get(id)
                        .map(|category| category.name.clone())
                });
        }
        let _ = id;
        None
    }

    fn role(&self, id: &str) -> Option<String> {
        #[cfg(feature = "discord")]
        if let Some((server, _, _)) = self.app.discord_place(self.server) {
            return server.role_names.get(id).cloned();
        }
        let _ = id;
        None
    }

    fn emoji(&self, id: &str) -> Option<String> {
        #[cfg(feature = "discord")]
        if let Some((server, _, _)) = self.app.discord_place(self.server) {
            return server
                .emojis
                .iter()
                .find(|emoji| emoji.id == id)
                .map(|emoji| emoji.name.clone());
        }
        let _ = id;
        None
    }

    /// The server's id, as Discord has it.
    fn guild_id(&self) -> &str {
        discord::parse_server(self.server).unwrap_or_default()
    }
}

/// Entries shown as one row: the oldest, when the newest was, and all
/// their changes, oldest first, each entry's reason before its changes.
struct Group {
    entry: AuditEntry,
    end: u64,
    merged: usize,
    changes: Vec<AuditChange>,
}

/// When a snowflake was made, in Unix seconds.
fn seconds(id: &str) -> u64 {
    id.parse::<u64>()
        .map_or(0, |id| ((id >> 22) + DISCORD_EPOCH) / 1000)
}

/// Puts a page's entries, newest first, into rows, oldest first, as
/// Discord's client groups them.
fn group(entries: Vec<AuditEntry>) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    for mut entry in entries.into_iter().rev() {
        let mut changes = Vec::with_capacity(entry.changes.len() + 1);
        if let Some(reason) = entry.reason.take() {
            changes.push(change("reason", Value::String(reason)));
        }
        changes.append(&mut entry.changes);
        let option = |key: &str| entry.options[key].clone();
        match entry.action {
            21 => {
                let days = match option("delete_member_days") {
                    Value::Null => Value::from(1),
                    days => days,
                };
                changes.push(change("prune_delete_days", days));
            }
            143 => changes.push(change(
                "triggered_rule_name",
                option("auto_moderation_rule_name"),
            )),
            192 => changes.push(change("status", option("status"))),
            _ => {}
        }
        let time = seconds(&entry.id);
        if let Some(last) = groups.last_mut()
            && groupable(entry.action)
            && last.entry.action == entry.action
            && last.entry.target == entry.target
            && last.entry.user == entry.user
            && last.entry.options == entry.options
            && time.saturating_sub(seconds(&last.entry.id)) < GROUP_SECONDS
            && last.merged < GROUP_MOST
        {
            last.end = time;
            last.merged += 1;
            last.changes.append(&mut changes);
            continue;
        }
        groups.push(Group {
            entry,
            end: time,
            merged: 0,
            changes,
        });
    }
    groups
}

fn change(key: &str, new: Value) -> AuditChange {
    AuditChange {
        key: key.to_owned(),
        old: Value::Null,
        new,
    }
}

/// Whether entries of an action may share a row.
fn groupable(action: u16) -> bool {
    !matches!(
        action,
        40..=42 | 72..=75 | 26 | 27 | 16 | 33 | 28 | 121 | 21
    )
}

/// What an action did, as Discord's client colours it.
fn kind(action: u16) -> AuditKind {
    match action {
        10 | 13 | 23 | 28 | 30 | 40 | 50 | 60 | 74 | 80 | 83 | 90 | 100 | 110 | 130 | 140 | 163
        | 166 | 171 | 190 | 192 | 200 => AuditKind::Create,
        12 | 15 | 20 | 21 | 22 | 27 | 32 | 42 | 52 | 62 | 72 | 73 | 75 | 82 | 85 | 92 | 102
        | 112 | 132 | 142 | 143 | 165 | 172 | 193 | 202 => AuditKind::Delete,
        _ => AuditKind::Update,
    }
}

/// What kind of thing an action is done to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Guild,
    Channel,
    Overwrite,
    User,
    Role,
    Invite,
    Webhook,
    Emoji,
    Sticker,
    Integration,
    Stage,
    Event,
    EventException,
    Thread,
    Command,
    Soundboard,
    AutoMod,
    Prompt,
    Onboarding,
    Home,
    HomeSettings,
    VoiceStatus,
    Verification,
    Profile,
}

fn target(action: u16) -> Target {
    match action {
        10..=12 | 16 | 73 => Target::Channel,
        13..=15 => Target::Overwrite,
        20..=28 | 72 | 74 | 75 | 143..=146 => Target::User,
        30..=33 => Target::Role,
        40..=42 => Target::Invite,
        50..=52 => Target::Webhook,
        60..=62 => Target::Emoji,
        80..=82 => Target::Integration,
        83..=85 => Target::Stage,
        90..=92 => Target::Sticker,
        100..=102 => Target::Event,
        110..=112 => Target::Thread,
        121 => Target::Command,
        130..=132 => Target::Soundboard,
        140..=142 => Target::AutoMod,
        163..=165 => Target::Prompt,
        166 | 167 => Target::Onboarding,
        171 | 172 => Target::Home,
        190 | 191 => Target::HomeSettings,
        192 | 193 => Target::VoiceStatus,
        200..=202 => Target::EventException,
        210 => Target::Verification,
        211 => Target::Profile,
        _ => Target::Guild,
    }
}

/// The name a deleting entry gives what it deleted, `#name` for a
/// channel that held messages.
fn deleted_name(entry: &AuditEntry) -> Option<String> {
    let old = |key: &str| {
        entry
            .changes
            .iter()
            .find(|change| change.key == key)
            .map(|change| &change.old)
    };
    let name = old("name").or_else(|| old("title"))?.as_str()?;
    let texty = old("type")
        .and_then(Value::as_u64)
        .is_some_and(|kind| matches!(kind, 0 | 5 | 15 | 16));
    Some(if target(entry.action) == Target::Channel && texty {
        format!("#{name}")
    } else {
        name.to_owned()
    })
}

/// A value as a template shows it.
fn shown(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(text) => Some(text.clone()),
        other => Some(other.to_string()),
    }
}

fn number(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}

fn truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(on) => *on,
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::String(text) => !text.is_empty(),
        _ => true,
    }
}

/// An ISO time as Unix seconds.
fn iso_seconds(value: &Value) -> Option<u64> {
    let time = chrono::DateTime::parse_from_rfc3339(value.as_str()?).ok()?;
    u64::try_from(time.timestamp()).ok()
}

fn t(text: impl Into<String>) -> Piece {
    Piece::Text(text.into())
}

fn b(text: impl Into<String>) -> Piece {
    Piece::Bold(text.into())
}

/// `one` for one, else `other`, with `#` for the number, as Discord's
/// plurals.
fn plural(count: u64, one: &str, other: &str) -> String {
    if count == 1 { one } else { other }.replace('#', &count.to_string())
}

/// The names of the permissions in `bits`, in Discord's order: a channel's
/// say "Manage Channel" and "View Channel".
fn permission_names(bits: u64, channel: bool) -> Vec<String> {
    PERMISSION_NAMES
        .iter()
        .filter(|(bit, _)| bits & (1 << bit) != 0)
        .map(|&(bit, name)| match (bit, channel) {
            (4, true) => "管理頻道".to_owned(),
            (10, true) => "檢視頻道".to_owned(),
            _ => name.to_owned(),
        })
        .collect()
}

/// A line without items.
fn line(pieces: Vec<Piece>) -> AuditLine {
    AuditLine {
        words: Words::new(pieces),
        items: vec![],
    }
}

/// Words a page's rows.
struct Render<'a> {
    users: &'a HashMap<String, AuditUser>,
    actors: &'a [(String, AuditUser)],
    names: &'a HashMap<String, String>,
    deleted: &'a HashMap<String, String>,
    known: &'a Known<'a>,
}

impl Render<'_> {
    fn row(&self, group: &Group) -> Option<AuditRow> {
        let entry = &group.entry;
        let kept = matches!(entry.action, 16 | 21 | 26 | 27 | 33 | 150 | 151);
        let target = self.target(entry, &group.changes);
        if target.is_none() && !kept {
            return None;
        }
        let actor = entry.user.as_ref().and_then(|id| self.users.get(id));
        let actor_name = match (actor, entry.options["integration_type"].as_str()) {
            (Some(user), _) => user.name.clone(),
            (None, Some("twitch")) => "Twitch".to_owned(),
            (None, Some("youtube")) => "YouTube".to_owned(),
            (None, Some(_)) => "未知整合".to_owned(),
            (None, None) => "未知使用者".to_owned(),
        };
        // AutoMod's rows show its avatar in Discord's client, not the
        // user's; Yapfast has none to show.
        let automod = matches!(entry.action, 143..=146);
        Some(AuditRow {
            id: entry.id.parse().unwrap_or_default(),
            actor: entry
                .user
                .as_ref()
                .filter(|_| !automod)
                .and_then(|id| self.actors.iter().position(|(known, _)| known == id))
                .and_then(|index| u32::try_from(index).ok()),
            title: Words::new(self.title(
                entry,
                actor_name,
                target.unwrap_or_default(),
                &group.changes,
            )),
            start: seconds(&entry.id),
            end: group.end,
            kind: kind(entry.action),
            lines: self.lines(entry, &group.changes),
        })
    }

    /// What an entry was done to, as Discord's client names it.
    fn target(&self, entry: &AuditEntry, changes: &[AuditChange]) -> Option<String> {
        let id = entry.target.as_deref();
        let changed = |key: &str| {
            changes
                .iter()
                .filter(|change| change.key == key)
                .find_map(|change| shown(&change.new).or_else(|| shown(&change.old)))
                .filter(|text| !text.is_empty())
        };
        let named = |key: &str| {
            let id = id?;
            self.deleted
                .get(id)
                .cloned()
                .or_else(|| changed(key))
                .or_else(|| Some(id.to_owned()))
        };
        let listed = |key: &str| {
            id.and_then(|id| self.names.get(id).cloned())
                .or_else(|| named(key))
        };
        match target(entry.action) {
            Target::Guild
            | Target::Onboarding
            | Target::Home
            | Target::Verification
            | Target::Profile => Some(self.known.guild()),
            Target::HomeSettings => Some("伺服器指南".to_owned()),
            Target::Channel | Target::Overwrite => id
                .and_then(|id| self.known.channel(id))
                .or_else(|| named("name")),
            Target::VoiceStatus => id
                .and_then(|id| self.known.channel(id))
                .or_else(|| named("status")),
            Target::User => id
                .and_then(|id| self.users.get(id))
                .map(|user| user.name.clone())
                .or_else(|| named("nick")),
            Target::Role => id
                .and_then(|id| self.known.role(id))
                .or_else(|| named("name")),
            Target::Emoji => id
                .and_then(|id| self.known.emoji(id))
                .or_else(|| named("name")),
            Target::Invite => changed("code").or_else(|| id.map(str::to_owned)),
            Target::Integration => listed("type"),
            Target::Webhook
            | Target::Thread
            | Target::Event
            | Target::EventException
            | Target::AutoMod
            | Target::Command => listed("name"),
            Target::Sticker | Target::Soundboard => named("name"),
            Target::Stage => named("topic"),
            Target::Prompt => changed("title").or_else(|| id.map(|_| "[空白]".to_owned())),
        }
    }

    /// A channel an entry's options name.
    fn channel(&self, entry: &AuditEntry) -> String {
        let id = entry.options["channel_id"].as_str().unwrap_or_default();
        self.known
            .channel(id)
            .or_else(|| self.deleted.get(id).cloned())
            .unwrap_or_else(|| id.to_owned())
    }

    fn user(&self, id: &str) -> Option<String> {
        self.users.get(id).map(|user| user.name.clone())
    }

    /// Discord's sentence for an entry.
    fn title(
        &self,
        entry: &AuditEntry,
        actor: String,
        target: String,
        changes: &[AuditChange],
    ) -> Vec<Piece> {
        let options = &entry.options;
        let count = number(&options["count"]).unwrap_or_default();
        let did = |verb: &str| vec![b(actor.clone()), t(format!(" {verb} ")), b(target.clone())];
        let only = |what: &str| vec![b(actor.clone()), t(format!(" {what}"))];
        let new_type = || {
            changes
                .iter()
                .find(|change| change.key == "type")
                .and_then(|change| change.new.as_u64())
        };
        let in_channel = |mut spans: Vec<Piece>| {
            spans.extend([t(" 於 "), b(self.channel(entry))]);
            spans
        };
        match entry.action {
            1 | 11 => did("變更了"),
            10 => did(match new_type() {
                Some(13) => "建立了舞台頻道",
                Some(2) => "建立了語音頻道",
                Some(4) => "建立了類別",
                Some(15) => "建立了論壇頻道",
                Some(16) => "建立了媒體頻道",
                Some(5) => "建立了公告頻道",
                _ => "建立了文字頻道",
            }),
            12 => did("移除了"),
            13 => did("為以下對象建立了頻道覆寫："),
            14 => did("更新了以下對象的頻道覆寫："),
            15 => did("移除了以下對象的頻道覆寫："),
            16 => vec![
                b(actor),
                t(" 移動了 "),
                b(plural(count, "一個頻道", "# 個頻道")),
            ],
            20 => did("踢出了"),
            21 => {
                let removed = number(&options["members_removed"])
                    .filter(|removed| *removed != 0)
                    .unwrap_or(count);
                vec![
                    b(actor),
                    t(" 清除了 "),
                    b(plural(removed, "一位成員", "# 位成員")),
                ]
            }
            22 => did("停權了"),
            23 => did("移除了以下使用者的停權："),
            24 => did("更新了"),
            25 => did("更新了以下使用者的身分組："),
            26 | 27 => self.moved(entry, actor, count),
            28 => {
                let mut spans = did("新增了");
                spans.push(t(" 至伺服器"));
                spans
            }
            30 => did("建立了身分組"),
            31 => did("更新了身分組"),
            32 => did("刪除了身分組"),
            33 => vec![
                b(actor),
                t(" 移動了 "),
                b(plural(count, "一個身分組", "# 個身分組")),
            ],
            40 => did("建立了邀請"),
            41 => did("更新了邀請"),
            42 => did("刪除了邀請"),
            50 => did("建立了 Webhook"),
            51 => did("更新了 Webhook"),
            52 => did("刪除了 Webhook"),
            60 => did("建立了表情符號"),
            61 => did("更新了表情符號"),
            62 => did("刪除了表情符號"),
            72 => in_channel(vec![
                b(actor),
                t(" 刪除了 "),
                b(plural(count, "一則訊息", "# 則訊息")),
                t(" 由 "),
                b(target),
            ]),
            73 => vec![
                b(actor),
                t(" 刪除了 "),
                b(plural(count, "一則訊息", "# 則訊息")),
                t(" 於 "),
                b(target),
            ],
            74 => in_channel(did("釘選了以下使用者的訊息：")),
            75 => in_channel(did("取消釘選了以下使用者的訊息：")),
            80 => did("為以下項目新增了整合："),
            81 => did("更新了以下項目的整合："),
            82 => did("刪除了以下項目的整合："),
            83 => vec![
                b(actor),
                t(" 開始了舞台活動："),
                b(self.channel(entry)),
            ],
            84 => vec![
                b(actor),
                t(" 更新了舞台活動："),
                b(self.channel(entry)),
            ],
            85 if entry.user.is_none() => vec![
                t("Discord 結束了舞台活動："),
                b(self.channel(entry)),
                t("，因閒置。"),
            ],
            85 => vec![b(actor), t(" 結束了舞台活動："), b(self.channel(entry))],
            90 => did("建立了貼圖"),
            91 => did("更新了貼圖"),
            92 => did("刪除了貼圖"),
            100 => did("排程了活動"),
            101 => did("更新了排程活動"),
            102 => did("取消了排程活動"),
            110 => did(match new_type() {
                Some(12) => "建立了私人討論串",
                Some(10) => "建立了公告討論串",
                _ => "建立了討論串",
            }),
            111 => did("變更了討論串"),
            112 => did("刪除了討論串"),
            121 => did("更新了以下對象的權限："),
            130 => only("上傳了音效板音效"),
            131 => only("更新了音效板音效"),
            132 => only("刪除了音效板音效"),
            140 => did("建立了 AutoMod 規則"),
            141 => did("更新了 AutoMod 規則"),
            142 => did("刪除了 AutoMod 規則"),
            143 => in_channel(vec![t("AutoMod 封鎖了以下使用者傳送的訊息："), b(target)]),
            144 if options["auto_moderation_rule_trigger_type"].as_str() == Some("6") => vec![
                t("AutoMod 標記了 "),
                b(actor),
                t("，因其使用者個人檔案內容違規"),
            ],
            144 => in_channel(vec![t("AutoMod 標記了以下使用者傳送的訊息："), b(target)]),
            145 => vec![
                t("AutoMod 將以下使用者逾時："),
                b(target),
                t("，針對發布於以下頻道的訊息："),
                b(self.channel(entry)),
            ],
            146 => vec![
                t("AutoMod 隔離了 "),
                b(actor),
                t("，因其使用者個人檔案內容違規"),
            ],
            150 => only("申請了營利"),
            151 => only("接受了營利條款"),
            163 => only("建立了新的自訂問題"),
            164 => did("更新了自訂問題"),
            165 => did("刪除了自訂問題"),
            166 => only("為此伺服器開始了新手引導"),
            167 => only("更新了此伺服器的新手引導"),
            171 => only(
                match changes
                    .iter()
                    .find(|change| change.key == "entity_type")
                    .and_then(|change| change.new.as_str())
                {
                    Some("message") => "在首頁精選了訊息",
                    Some("forum_post") => "在首頁精選了論壇貼文",
                    _ => "在首頁精選了某項目",
                },
            ),
            172 => only("從首頁移除了項目"),
            // Discord's client has no sentence for a blocked harmful link.
            180 => vec![],
            190 => only("為此伺服器建立了伺服器指南"),
            191 => only("更新了此伺服器的伺服器指南"),
            192 => vec![
                b(actor),
                t(" 設定了語音頻道狀態，位於 "),
                b(self.channel(entry)),
            ],
            193 => vec![
                b(actor),
                t(" 移除了語音頻道狀態，位於 "),
                b(self.channel(entry)),
            ],
            200..=202 => {
                let verb = if entry.action == 202 {
                    "重設了以下活動的重複設定："
                } else {
                    "更新了以下活動的重複設定："
                };
                let day = options["event_exception_id"]
                    .as_str()
                    .map(|id| crate::clock::day(seconds(id)))
                    .unwrap_or_default();
                let mut spans = did(verb);
                spans.extend([t(" 於 "), b(day)]);
                spans
            }
            210 => only("更新了成員申請設定"),
            211 => only("已更新伺服器個人檔案設定"),
            212 => only("更新了釘選訊息權限"),
            213 => only("更新了略過慢速模式權限"),
            _ => only("做了變更"),
        }
    }

    /// Discord's sentence for moving or disconnecting members from voice.
    fn moved(&self, entry: &AuditEntry, actor: String, count: u64) -> Vec<Piece> {
        let options = &entry.options;
        let moving = entry.action == 26;
        let unique = number(&options["unique_count"]).filter(|unique| *unique >= 1);
        let member = options["member_id"].as_str().and_then(|id| self.user(id));
        let who = match (unique, options["unique_overflow"].as_str()) {
            (None, _) => None,
            (Some(unique), Some("1")) => Some(format!("{unique}+ 位使用者")),
            (Some(1), _) if member.is_some() => member,
            (Some(unique), _) => Some(plural(unique, "# 位使用者", "# 位使用者")),
        };
        let mut spans = vec![
            b(actor),
            t(if moving { " 移動了 " } else { " 中斷了 " }),
            b(who
                .clone()
                .unwrap_or_else(|| plural(count, "一位使用者", "# 位使用者"))),
        ];
        if moving {
            spans.extend([t(" 至 "), b(self.channel(entry))]);
        } else {
            spans.push(t("（語音）"));
        }
        if who.is_some() {
            spans.extend([t(" ("), b(plural(count, "# 個動作", "# 個動作")), t(")")]);
        }
        spans
    }

    /// The lines an entry's arrow opens, numbered as they show.
    fn lines(&self, entry: &AuditEntry, changes: &[AuditChange]) -> Vec<AuditLine> {
        let target = target(entry.action);
        // A deletion shows only its reason, but for a kick, prune or ban.
        let reason_only =
            kind(entry.action) == AuditKind::Delete && !matches!(entry.action, 20..=22);
        let mut lines = vec![];
        for change in changes {
            let key = change.key.as_str();
            if (reason_only && key != "reason") || hidden(target, key) {
                continue;
            }
            if key == "reason" && target != Target::Profile {
                if let Some(reason) = shown(&change.new) {
                    lines.push(line(vec![t("原因："), b(reason)]));
                }
                continue;
            }
            self.change(entry, target, change, &mut lines);
        }
        lines
    }

    /// A value as Discord's log shows it for its key.
    fn value(&self, key: &str, value: &Value) -> Option<String> {
        let channel = |id: &str| self.known.channel(id).unwrap_or_else(|| id.to_owned());
        Some(match key {
            "channel_id"
            | "afk_channel_id"
            | "system_channel_id"
            | "rules_channel_id"
            | "public_updates_channel_id" => channel(value.as_str()?),
            "owner_id" => {
                let id = value.as_str()?;
                self.user(id).unwrap_or_else(|| id.to_owned())
            }
            "afk_timeout" => (number(value)? / 60).to_string(),
            "bitrate" => (number(value)? / 1000).to_string(),
            "color" => format!("#{:06X}", number(value)?),
            "max_age" => match number(value)? {
                1800 => "30 分鐘".to_owned(),
                3600 => "1 小時".to_owned(),
                21600 => "6 小時".to_owned(),
                43200 => "12 小時".to_owned(),
                86400 => "1 天".to_owned(),
                604_800 => "7 天".to_owned(),
                1_209_600 => "14 天".to_owned(),
                2_592_000 => "30 天".to_owned(),
                5_184_000 => "60 天".to_owned(),
                0 => "永不".to_owned(),
                other => other.to_string(),
            },
            "video_quality_mode" => match number(value)? {
                2 => "720p".to_owned(),
                _ => "自動".to_owned(),
            },
            "type" => match number(value)? {
                0 => "文字頻道".to_owned(),
                2 => "語音頻道".to_owned(),
                4 => "類別".to_owned(),
                5 => "公告頻道".to_owned(),
                13 => "舞台頻道".to_owned(),
                15 => "論壇頻道".to_owned(),
                16 => "媒體頻道".to_owned(),
                other => other.to_string(),
            },
            _ => shown(value)?,
        })
    }

    /// The lines one change gives, in Discord's words for its target.
    fn change(
        &self,
        entry: &AuditEntry,
        target: Target,
        change: &AuditChange,
        lines: &mut Vec<AuditLine>,
    ) {
        let key = change.key.as_str();
        let (old, new) = (&change.old, &change.new);
        // Splits first: a change of bits gives a line for each way.
        match (target, key) {
            (Target::Role, "permissions") => {
                let (was, now) = (number(old).unwrap_or(0), number(new).unwrap_or(0));
                for (bits, what) in [(now & !was, "已授予"), (was & !now, "已拒絕")] {
                    if bits == 0 {
                        continue;
                    }
                    let items = permission_names(bits, false);
                    lines.push(AuditLine {
                        words: Words::new(vec![
                            b(what),
                            t(format!(
                                " {}",
                                plural(items.len() as u64, "權限", "權限")
                            )),
                        ]),
                        items,
                    });
                }
                return;
            }
            (Target::Channel | Target::Overwrite, "allow" | "deny") => {
                let subtarget = self.subtarget(entry);
                let (was, now) = (number(old).unwrap_or(0), number(new).unwrap_or(0));
                let set = if key == "allow" { "已授予" } else { "已拒絕" };
                for (bits, what) in [(now & !was, set), (was & !now, "已重設")] {
                    if bits == 0 {
                        continue;
                    }
                    let items = permission_names(bits, true);
                    lines.push(AuditLine {
                        words: Words::new(vec![
                            b(what),
                            t(format!(
                                " {}，適用於 ",
                                plural(items.len() as u64, "一項權限", "權限")
                            )),
                            b(subtarget.clone()),
                        ]),
                        items,
                    });
                }
                return;
            }
            (Target::Guild, "system_channel_flags") => {
                let (was, now) = (number(old).unwrap_or(0), number(new).unwrap_or(0));
                for (bit, what) in [
                    (1, "歡迎訊息"),
                    (2, "加成通知"),
                    (4, "伺服器設定提示"),
                    (8, "歡迎貼圖"),
                ] {
                    if (was ^ now) & bit != 0 {
                        lines.push(line(vec![
                            t(format!("已將系統頻道{what}設定為 ")),
                            b(if now & bit == 0 { "開啟" } else { "關閉" }),
                        ]));
                    }
                }
                return;
            }
            (Target::Channel | Target::Thread, "flags") => {
                let (was, now) = (number(old).unwrap_or(0), number(new).unwrap_or(0));
                let flags = [
                    (1, "已從首頁移除頻道", "已將頻道加回首頁"),
                    (2, "已釘選", "已取消釘選"),
                    (
                        4,
                        "已從「目前活動中」移除頻道",
                        "已將頻道加回「目前活動中」",
                    ),
                ];
                let removed = flags
                    .iter()
                    .filter(|(bit, _, _)| was & !now & bit != 0)
                    .map(|(_, _, removed)| removed.to_string());
                let added = flags
                    .iter()
                    .filter(|(bit, _, _)| now & !was & bit != 0)
                    .map(|(_, added, _)| added.to_string());
                let items: Vec<String> = removed.chain(added).collect();
                if !items.is_empty() {
                    lines.push(AuditLine {
                        words: Words::new(vec![t(if target == Target::Thread {
                            "已更新討論串屬性"
                        } else {
                            "已變更頻道設定"
                        })]),
                        items,
                    });
                }
                return;
            }
            (Target::User, "$add" | "$remove") => {
                let items: Vec<String> = new
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|role| role["name"].as_str().map(str::to_owned))
                    .collect();
                let what = if key == "$add" { "已新增" } else { "已移除" };
                lines.push(AuditLine {
                    words: Words::new(vec![
                        b(what),
                        t(format!(
                            " {}",
                            plural(items.len() as u64, "一個身分組", "一些身分組")
                        )),
                    ]),
                    items,
                });
                return;
            }
            (Target::Invite, "role_ids") => {
                let items: Vec<String> = new
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|id| self.known.role(id.as_str()?))
                    .collect();
                lines.push(AuditLine {
                    words: Words::new(vec![
                        t("附帶 "),
                        b(plural(items.len() as u64, "一個身分組", "一些身分組")),
                    ]),
                    items,
                });
                return;
            }
            (Target::Channel, "available_tags") => {
                if let Some(spans) = tag_change(old, new) {
                    lines.push(line(spans));
                }
                return;
            }
            (Target::Command, _) => {
                if let Some(spans) = self.command_permission(change) {
                    lines.push(line(spans));
                }
                return;
            }
            _ => {}
        }
        let old_text = self.value(key, old);
        let new_text = self.value(key, new);
        if let Some(spans) = self.template(target, key, change, old_text, new_text) {
            lines.push(line(spans));
        }
    }

    /// Who a channel's permission override is for: a member's name, or a
    /// role's.
    fn subtarget(&self, entry: &AuditEntry) -> String {
        let options = &entry.options;
        let id = options["id"].as_str().unwrap_or_default();
        match options["type"].as_str() {
            Some("1") => self.user(id).unwrap_or_else(|| id.to_owned()),
            _ => options["role_name"]
                .as_str()
                .map(str::to_owned)
                .or_else(|| self.known.role(id))
                .unwrap_or_else(|| id.to_owned()),
        }
    }

    /// An app command's permission for a role, member or channel.
    fn command_permission(&self, change: &AuditChange) -> Option<Vec<Piece>> {
        let subject = if change.new.is_null() {
            &change.old
        } else {
            &change.new
        };
        let id = subject["id"].as_str()?;
        let name = match subject["type"].as_u64()? {
            1 => self.known.role(id),
            2 => self.user(id),
            _ => {
                let all = self
                    .known
                    .guild_id()
                    .parse::<u64>()
                    .ok()
                    .map(|guild| (guild - 1).to_string());
                if all.as_deref() == Some(id) {
                    Some("所有頻道".to_owned())
                } else {
                    self.known.channel(id)
                }
            }
        }
        .unwrap_or_else(|| id.to_owned());
        Some(match change.new["permission"].as_bool() {
            Some(true) => vec![b("已授予"), t(" 權限，適用於 "), b(name)],
            Some(false) => vec![b("已拒絕"), t(" 權限，適用於 "), b(name)],
            None => vec![b("已移除覆寫"), t(" 給 "), b(name)],
        })
    }

    /// The line for a change, as Discord's templates for its target word
    /// it; none for a change they don't show.
    fn template(
        &self,
        target: Target,
        key: &str,
        change: &AuditChange,
        old: Option<String>,
        new: Option<String>,
    ) -> Option<Vec<Piece>> {
        let (old_value, new_value) = (&change.old, &change.new);
        let on = truthy(new_value);
        let level = number(new_value);
        let new_text = || new.clone().unwrap_or_default();
        // "Set the name to X".
        let set = |text: &str| Some(vec![t(format!("{text} ")), b(new_text())]);
        // "Changed the name from A to B".
        let from_to = |text: &str| {
            Some(vec![
                t(format!("{text}，來自 ")),
                b(old.clone().unwrap_or_default()),
                t(" 至 "),
                b(new_text()),
            ])
        };
        // The first when there was no old value, else the second.
        let made = |first: &str, then: &str| {
            if old_value.is_null() {
                set(first)
            } else {
                from_to(then)
            }
        };
        let either = |yes: &str, no: &str| Some(vec![t(if on { yes } else { no })]);
        let bold_first = |word: &str, rest: &str| Some(vec![b(word), t(rest)]);
        let seconds_plural = |zero: &str, one_other: &str| {
            let count = level.unwrap_or(0);
            if count == 0 {
                Some(vec![t(zero)])
            } else {
                Some(vec![
                    t(format!("{one_other} ")),
                    b(plural(count, "# 秒", "# 秒")),
                ])
            }
        };
        let minutes_plural = |zero: &str, one_other: &str| {
            let count = level.unwrap_or(0);
            if count == 0 {
                Some(vec![t(zero)])
            } else {
                Some(vec![
                    t(format!("{one_other} ")),
                    b(plural(count, "# 分鐘", "# 分鐘")),
                ])
            }
        };
        let both = !old_value.is_null() && !new_value.is_null();
        let time = |text: &str| {
            let seconds = iso_seconds(new_value)?;
            Some(vec![t(format!("{text} ")), Piece::Time(seconds)])
        };
        let names = |list: &Value, role: bool| -> String {
            let names: Vec<String> = list
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|id| {
                    let id = id.as_str()?;
                    Some(
                        if role {
                            self.known.role(id)
                        } else {
                            self.known.channel(id)
                        }
                        .unwrap_or_else(|| id.to_owned()),
                    )
                })
                .collect();
            if names.is_empty() {
                "無".to_owned()
            } else {
                names.join(", ")
            }
        };
        let quoted = |list: &Value| -> String {
            list.as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(|word| format!("'{word}'"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        match (target, key) {
            (Target::Guild, _) => match key {
                "name" => set("已將伺服器名稱設定為"),
                "description" if new.is_none() => bold_first("已清除", " 伺服器簡介"),
                "description" => set("已將伺服器簡介設定為"),
                "icon_hash" => Some(vec![t("已設定伺服器圖示")]),
                "splash_hash" => Some(vec![t("已設定伺服器邀請背景")]),
                "discovery_splash_hash" => Some(vec![t("已設定伺服器探索背景")]),
                "banner_hash" if new.is_none() => Some(vec![t("已移除伺服器橫幅")]),
                "banner_hash" => Some(vec![t("已設定伺服器橫幅")]),
                "owner_id" => set("已將擁有權轉交給"),
                "region" => set("已將語音地區設定為"),
                "preferred_locale" => set("已將偏好地區設定設為"),
                "afk_channel_id" if new.is_none() => bold_first("已清除", " 閒置頻道"),
                "afk_channel_id" => set("已將閒置頻道設定為"),
                "afk_timeout" => Some(vec![
                    t("已將閒置逾時設定為 "),
                    b(new_text()),
                    t(" 分鐘"),
                ]),
                "system_channel_id" if new.is_none() => {
                    bold_first("已停用", " 歡迎通知訊息")
                }
                "system_channel_id" => set("已將歡迎通知頻道設定為"),
                "rules_channel_id" if new.is_none() => bold_first("已清除", " 規則頻道"),
                "rules_channel_id" => set("已將規則頻道設定為"),
                "public_updates_channel_id" if new.is_none() => {
                    bold_first("已清除", " 社群伺服器更新頻道")
                }
                "public_updates_channel_id" => set("已將社群伺服器更新頻道設定為"),
                "mfa_level" => match level? {
                    0 => bold_first("已停用", " 雙重驗證要求"),
                    1 => bold_first("已啟用", " 雙重驗證要求"),
                    _ => None,
                },
                "widget_enabled" if on => bold_first("已啟用", " 小工具"),
                "widget_enabled" => bold_first("已停用", " 小工具"),
                "widget_channel_id" if new.is_none() => {
                    bold_first("已移除", " 小工具頻道")
                }
                "widget_channel_id" => set("已將小工具頻道設定為"),
                "verification_level" => Some(vec![
                    t("已將伺服器驗證等級設定為 "),
                    b(*["無", "低", "中", "高", "非常高"]
                        .get(usize::try_from(level?).ok()?)?),
                ]),
                "default_message_notifications" => Some(vec![
                    t("已將預設訊息通知設定設為 "),
                    b(*["所有訊息", "僅提及"].get(usize::try_from(level?).ok()?)?),
                ]),
                "vanity_url_code" if new.is_none() => {
                    bold_first("已移除", " 自訂邀請連結")
                }
                "vanity_url_code" => set("已將自訂邀請連結設定為"),
                "explicit_content_filter" => match level? {
                    0 => bold_first("已停用", " 明確內容篩選器"),
                    1 => Some(vec![
                        t("已將明確內容篩選器設定為掃描以下來源的訊息："),
                        b("沒有身分組的成員"),
                    ]),
                    2 => Some(vec![
                        t("已將明確內容篩選器設定為掃描以下來源的訊息："),
                        b("所有成員"),
                    ]),
                    _ => None,
                },
                "premium_progress_bar_enabled" => Some(vec![
                    t("已將"),
                    b(if on { "開啟" } else { "關閉" }),
                    t(" 加成進度條"),
                ]),
                "triggered_rule_name" => set("由規則偵測"),
                _ => None,
            },
            (Target::Channel | Target::Overwrite, _) => match key {
                "name" => made("已將名稱設定為", "已變更名稱"),
                "position" => made("位於位置", "已移動"),
                "topic" if both => set("已將主題變更為"),
                "topic" if new.is_some() => set("已將主題設定為"),
                "topic" if old.is_some() => bold_first("已清除", " 主題"),
                "bitrate" if old_value.is_null() => set("已將位元率設定為"),
                "bitrate" => set("已將位元率變更為"),
                "rtc_region" if both => from_to("已變更地區覆寫"),
                "rtc_region" if new.is_some() => set("已將地區覆寫設定為"),
                "rtc_region" if old.is_some() => Some(vec![t("已移除地區覆寫")]),
                "user_limit" if old_value.is_null() => set("已將使用者上限設定為"),
                "user_limit" => set("已將使用者上限變更為"),
                "rate_limit_per_user" if old_value.is_null() => {
                    seconds_plural("已停用慢速模式", "已將慢速模式設定為")
                }
                "rate_limit_per_user" => seconds_plural("已停用慢速模式", "已將慢速模式設定為"),
                "nsfw" => either(
                    "已將頻道標記為年齡限制",
                    "已取消頻道的年齡限制標記",
                ),
                "type" => made("已將類型設定為", "已變更類型"),
                "video_quality_mode" => set("已將影片品質模式設定為"),
                "default_auto_archive_duration" if old_value.is_null() => minutes_plural(
                    "已移除預設隱藏時間",
                    "已將預設隱藏時間設定為",
                ),
                "default_auto_archive_duration" => minutes_plural(
                    "已移除預設隱藏時間",
                    "已將預設隱藏時間變更為",
                ),
                "default_thread_rate_limit_per_user" if both => Some(vec![
                    t("已將討論串預設慢速模式變更為 "),
                    b(plural(level?, "# 秒", "# 秒")),
                ]),
                "default_thread_rate_limit_per_user" if new.is_some() => Some(vec![
                    t("已將討論串預設慢速模式設定為 "),
                    b(plural(level?, "# 秒", "# 秒")),
                ]),
                "default_thread_rate_limit_per_user" if old.is_some() => {
                    Some(vec![t("已停用討論串預設慢速模式")])
                }
                _ => None,
            },
            (Target::User, _) => match key {
                "nick" if both => from_to("已變更其暱稱"),
                "nick" if new.is_some() => set("已將其暱稱設定為"),
                "nick" if old.is_some() => Some(vec![
                    b("已移除"),
                    t(" 其暱稱："),
                    b(old.clone()?),
                ]),
                "deaf" => Some(vec![
                    b(if on { "已拒聽" } else { "已解除拒聽" }),
                    t("他們"),
                ]),
                "mute" => Some(vec![b(if on { "已靜音" } else { "已解除靜音" }), t("他們")]),
                "prune_delete_days" => Some(vec![
                    t("持續 "),
                    b(plural(level?, "一天", "# 天")),
                    t(" 閒置"),
                ]),
                "communication_disabled_until" if new.is_some() => {
                    time("已將使用者逾時設定至")
                }
                "communication_disabled_until" if old.is_some() => Some(vec![t("已移除逾時")]),
                "bypasses_verification" => either(
                    "手動驗證了他們",
                    "移除了其手動驗證",
                ),
                "triggered_rule_name" => set("由規則偵測"),
                _ => None,
            },
            (Target::Role, _) => match key {
                "name" => made("名稱為", "已變更名稱"),
                "description" => made("附帶簡介", "已變更簡介"),
                "color" if new.as_deref() == Some("#000000") => Some(vec![t("沒有顏色")]),
                "color" => set("已將顏色設定為"),
                "colors" => {
                    let hex = |key: &str| number(&new_value[key]).map(|rgb| format!("#{rgb:06X}"));
                    if new_value["secondary_color"].is_null() {
                        Some(vec![t("沒有漸層")])
                    } else {
                        let colors: Vec<String> =
                            ["primary_color", "secondary_color", "tertiary_color"]
                                .iter()
                                .filter_map(|key| hex(key))
                                .collect();
                        Some(vec![t(format!(
                            "已將漸層設定為 [{}]",
                            colors.join(", ")
                        ))])
                    }
                }
                "hoist" => either("已分開顯示", "未分開顯示"),
                "mentionable" => either("可提及", "不可提及"),
                "icon_hash" => Some(vec![t("已設定圖示")]),
                "unicode_emoji" => Some(vec![t("已設定 Unicode 表情符號")]),
                _ => None,
            },
            (Target::Invite, _) => match key {
                "code" => set("代碼為"),
                "channel_id" => set("頻道"),
                "max_uses" if level == Some(0) => {
                    Some(vec![t("其有 "), b("無限制"), t(" 次使用")])
                }
                "max_uses" => Some(vec![t("其在以下時間後到期："), b(new_text()), t(" 次使用")]),
                "max_age" if level == Some(0) => Some(vec![t("其"), b("永不"), t(" 到期")]),
                "max_age" => set("其到期時間為"),
                "temporary" => Some(vec![t("臨時邀請："), b(if on { "開啟" } else { "關閉" })]),
                "flags" if level == Some(1) => {
                    Some(vec![t("其為"), b("訪客"), t(" 邀請")])
                }
                _ => None,
            },
            (Target::Webhook, _) => match key {
                "channel_id" if old_value.is_null() => set("頻道為"),
                "channel_id" => set("已將頻道變更為"),
                "name" => made("名稱為", "已變更名稱"),
                "avatar_hash" => Some(vec![t("已變更頭像")]),
                _ => None,
            },
            (Target::Emoji, "name") => made("名稱為", "已變更名稱"),
            (Target::Sticker, _) => match key {
                "name" => made("名稱為", "已變更名稱"),
                "tags" => made("附帶標籤", "已變更標籤"),
                "description" => made("附帶簡介", "已變更簡介"),
                _ => None,
            },
            (Target::Integration, _) => match key {
                "enable_emoticons" => either("已啟用表情", "已停用自訂表情"),
                "expire_behavior" => Some(vec![
                    t("已將到期訂閱行為設定為 "),
                    b(*["移除身分組", "踢出"].get(usize::try_from(level?).ok()?)?),
                ]),
                "expire_grace_period" => Some(vec![
                    t("已將到期寬限期設定為 "),
                    b(plural(level?, "一天", "# 天")),
                ]),
                _ => None,
            },
            (Target::Stage, _) => match key {
                "topic" if old_value.is_null() => set("已將主題設定為"),
                "topic" => set("已將主題變更為"),
                "privacy_level" => privacy(level?),
                _ => None,
            },
            (Target::Event, _) => match key {
                "name" => set("名稱為"),
                "description" => set("已將簡介設定為"),
                "privacy_level" => privacy(level?),
                "status" => Some(vec![
                    t("已將狀態設定為 "),
                    b(*["", "已排程", "啟用中", "已完成", "已取消"]
                        .get(usize::try_from(level?).ok()?)
                        .filter(|status| !status.is_empty())?),
                ]),
                "entity_type" => match level? {
                    0 => Some(vec![t("已連結至 "), b("無")]),
                    1 => Some(vec![t("已連結，類型為 "), b("舞台")]),
                    2 => Some(vec![t("已連結，類型為 "), b("語音頻道")]),
                    3 => Some(vec![t("已連結 "), b("外部")]),
                    _ => None,
                },
                "channel_id" if new.is_none() => Some(vec![t("已移除頻道")]),
                "channel_id" => set("已將頻道設定為"),
                "location" if new.is_none() => Some(vec![t("已移除地點")]),
                "location" => set("已將地點設定為"),
                "image_hash" if new.is_none() => Some(vec![t("已移除封面圖片")]),
                "image_hash" => Some(vec![t("已設定封面圖片")]),
                _ => None,
            },
            (Target::EventException, _) => match key {
                "scheduled_start_time" if new.is_none() => Some(vec![t("已重設開始時間")]),
                // Discord's client says "start" for the end, too.
                "scheduled_start_time" | "scheduled_end_time" if new.is_some() => {
                    time("已將開始時間設定為")
                }
                "scheduled_end_time" => Some(vec![t("已重設結束時間")]),
                "is_canceled"
                    if on && (!old_value.is_null() || new_value == &Value::Bool(true)) =>
                {
                    Some(vec![t("已取消此活動")])
                }
                "is_canceled" if truthy(old_value) && !on => Some(vec![t("已還原此活動")]),
                _ => None,
            },
            (Target::Thread, _) => match key {
                "name" => made("已將名稱設定為", "已變更名稱"),
                "archived" => either("已關閉討論串", "已重新開啟討論串"),
                "locked" => either(
                    "已鎖定討論串，限制僅管理員可開啟",
                    "已解除討論串鎖定，允許非管理員開啟",
                ),
                "invitable" => either(
                    "允許非管理員將成員加入討論串",
                    "禁止非管理員將成員加入討論串",
                ),
                "auto_archive_duration" if old_value.is_null() => {
                    minutes_plural("已移除自動隱藏時間", "已將自動隱藏時間設定為")
                }
                "auto_archive_duration" => minutes_plural(
                    "已移除自動隱藏時間",
                    "已將自動隱藏時間變更為",
                ),
                "rate_limit_per_user" if old_value.is_null() => {
                    seconds_plural("已停用慢速模式", "已將慢速模式設定為")
                }
                "rate_limit_per_user" => seconds_plural("已停用慢速模式", "已將慢速模式設定為"),
                _ => None,
            },
            (Target::AutoMod, _) => match key {
                "name" => set("已將名稱設定為"),
                "trigger_type" => set("已將觸發類型設定為"),
                "event_type" => set("已將活動類型設定為"),
                "enabled" => {
                    let enabled = if new_value.is_null() {
                        old_value
                    } else {
                        new_value
                    };
                    Some(vec![t(if enabled == &Value::Bool(true) {
                        "已啟用規則"
                    } else {
                        "已停用規則"
                    })])
                }
                "exempt_roles" => Some(vec![t("已將豁免身分組設定為 "), b(names(new_value, true))]),
                "exempt_channels" => Some(vec![
                    t("已將豁免頻道設定為 "),
                    b(names(new_value, false)),
                ]),
                "trigger_metadata" => match new_value["keyword_filter"].as_array() {
                    Some(_) => Some(vec![
                        t("已設定觸發中繼資料 "),
                        b(format!(
                            "關鍵字至 {}",
                            quoted(&new_value["keyword_filter"])
                        )),
                    ]),
                    None => Some(vec![t("已設定觸發中繼資料 "), b(new_value.to_string())]),
                },
                "$add_keyword_filter" => Some(vec![t("新增了關鍵字 "), b(quoted(new_value))]),
                "$remove_keyword_filter" => {
                    Some(vec![t("移除了關鍵字 "), b(quoted(new_value))])
                }
                "$add_regex_patterns" => {
                    Some(vec![t("新增了正規表示式模式 "), b(quoted(new_value))])
                }
                "$remove_regex_patterns" => {
                    Some(vec![t("移除了正規表示式模式 "), b(quoted(new_value))])
                }
                "$add_allow_list" => {
                    Some(vec![t("新增了允許清單關鍵字 "), b(quoted(new_value))])
                }
                "$remove_allow_list" => Some(vec![
                    t("移除了允許清單關鍵字 "),
                    b(quoted(new_value)),
                ]),
                _ => None,
            },
            (Target::Soundboard, _) => match key {
                "name" => made("名稱為", "已變更名稱"),
                "volume" => made("音量設定為", "已變更音量"),
                "emoji_name" if both => from_to("已變更表情符號"),
                "emoji_name" if new.is_some() => set("附帶表情符號"),
                "emoji_name" if old.is_some() => {
                    Some(vec![t("已移除表情符號 "), b(old.clone()?)])
                }
                _ => None,
            },
            (Target::VoiceStatus, "status") => set("設定為"),
            (Target::Prompt, _) => match key {
                "title" if old_value.is_null() => Some(vec![t("已將標題設定為空白")]),
                "title" => from_to("已變更標題"),
                "description" => made("已將簡介設定為", "已變更簡介"),
                "options" => Some(vec![t("已變更自訂問題的答案")]),
                "single_select" => either(
                    "已將自訂問題設定為單選",
                    "已將自訂問題設定為多選",
                ),
                "required" => either(
                    "已將自訂問題設定為必填",
                    "已將自訂問題設定為選填",
                ),
                _ => None,
            },
            (Target::Onboarding, _) => match key {
                "default_channel_ids" => {
                    let count = new_value.as_array().map_or(0, Vec::len) as u64;
                    Some(vec![t(format!(
                        "已設定 {}",
                        plural(count, "# 個預設頻道", "# 個預設頻道")
                    ))])
                }
                "enable_default_channels" => either(
                    "已將預設頻道設定為啟用",
                    "已將預設頻道設定為停用",
                ),
                "enable_onboarding_prompts" => either(
                    "已將自訂問題設定為啟用",
                    "已將自訂問題設定為停用",
                ),
                "enabled" => either("已啟用新手引導", "已停用新手引導"),
                "mode" => match level? {
                    1 => Some(vec![t("已將新手引導設定為進階模式")]),
                    0 => Some(vec![t("已將新手引導設定為一般模式")]),
                    _ => None,
                },
                _ => None,
            },
            (Target::HomeSettings, _) => match key {
                "welcome_message" => Some(vec![t("已變更歡迎訊息")]),
                "new_member_actions" => Some(vec![t("已變更新成員待辦事項")]),
                "resource_channels" => Some(vec![t("已變更資源頻道")]),
                _ => None,
            },
            (Target::Verification, _) => match key {
                "verification_enabled" => Some(vec![t(if new_value == &Value::Bool(true) {
                    "已啟用加入設定"
                } else {
                    "已停用加入設定"
                })]),
                "manual_approval_enabled" => Some(vec![t(if new_value == &Value::Bool(true) {
                    "已啟用手動驗證"
                } else {
                    "已停用手動驗證"
                })]),
                _ => None,
            },
            (Target::Profile, _) => match key {
                "description" => Some(vec![t("已更新伺服器簡介")]),
                "brand_color_primary" => Some(vec![t("已更新個人檔案橫幅顏色")]),
                "custom_banner_hash" => Some(vec![t("已更新個人檔案橫幅")]),
                "traits" => Some(vec![t("已更新個人檔案特徵")]),
                "game_application_ids" => Some(vec![t("已更新個人檔案遊玩的遊戲")]),
                "visibility" => Some(vec![t("已更新個人檔案可見性")]),
                "server_tag" if new.is_none() => bold_first("已停用", " 伺服器標籤"),
                "server_tag" => set("已將伺服器標籤更新為"),
                _ => None,
            },
            _ => None,
        }
    }
}

/// A stage's or event's privacy, as Discord words it.
fn privacy(level: u64) -> Option<Vec<Piece>> {
    let name = match level {
        2 => "已關閉",
        1 => "公開",
        _ => return None,
    };
    Some(vec![t("已將隱私等級設定為 "), b(name)])
}

/// A forum's change of tags, as Discord's log words the first: one added,
/// else one removed, else one renamed.
fn tag_change(old: &Value, new: &Value) -> Option<Vec<Piece>> {
    let tags = |list: &Value| -> Vec<(String, String)> {
        list.as_array()
            .into_iter()
            .flatten()
            .filter_map(|tag| {
                Some((
                    shown(&tag["id"])?,
                    tag["name"].as_str().unwrap_or_default().to_owned(),
                ))
            })
            .collect()
    };
    let (was, now) = (tags(old), tags(new));
    let missing = |from: &[(String, String)], to: &[(String, String)]| {
        from.iter()
            .find(|(id, _)| !to.iter().any(|(other, _)| other == id))
            .map(|(_, name)| name.clone())
    };
    if let Some(name) = missing(&now, &was) {
        return Some(vec![t("已新增標籤 "), b(name)]);
    }
    if let Some(name) = missing(&was, &now) {
        return Some(vec![t("已刪除標籤 "), b(name)]);
    }
    now.iter().find_map(|(id, name)| {
        let (_, before) = was.iter().find(|(other, _)| other == id)?;
        (before != name).then(|| {
            vec![
                t("已將標籤從以下項目更新："),
                b(before.clone()),
                t(" 至 "),
                b(name.clone()),
            ]
        })
    })
}

/// Keys a target's lines leave out, as Discord's client does.
fn hidden(target: Target, key: &str) -> bool {
    match target {
        Target::Channel => matches!(key, "id" | "permission_overwrites"),
        Target::Overwrite => matches!(key, "type" | "id" | "permission_overwrites"),
        Target::Invite => matches!(key, "inviter_id" | "uses"),
        Target::Webhook => matches!(key, "type" | "application_id"),
        Target::Integration => matches!(key, "type" | "name"),
        Target::Thread => matches!(key, "id" | "type"),
        Target::Sticker => matches!(
            key,
            "id" | "type" | "asset" | "format_type" | "available" | "guild_id"
        ),
        Target::Home => key == "entity_type",
        Target::Onboarding => key == "prompts",
        Target::Soundboard => matches!(key, "id" | "sound_id"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_keep_their_pieces_in_one_string() {
        let words = Words::new(vec![
            b("alice"),
            t(" set it until "),
            Piece::Time(1_792_599_600),
            b(""),
            // A mark in a name doesn't break the sentence.
            t(" for \u{1}bob"),
        ]);
        let spans: Vec<Span<'_>> = words.spans().collect();
        assert_eq!(
            spans,
            [
                Span::Bold("alice"),
                Span::Text(" set it until "),
                Span::Time(1_792_599_600),
                Span::Bold(""),
                Span::Text(" for bob"),
            ]
        );
        assert_eq!(Words::default().spans().count(), 0);
    }
}
