//! Discord's permissions as a channel's or category's Permissions page
//! lists them (`generateChannelPermissionSpec`): its groups for each kind
//! of channel, in its order, with Discord's titles and descriptions for a
//! channel, which differ from a role's. Those only behind Discord's
//! experiments aren't listed.

use crate::chat::ChannelKind;

const GENERAL: &[u32] = &[10, 4, 28, 29];
const MEMBERSHIP: &[u32] = &[0];
const TEXT: &[u32] = &[
    11, 38, 35, 36, 14, 15, 6, 18, 37, 17, 13, 51, 52, 34, 16, 12, 46, 49,
];
const VOICE: &[u32] = &[20, 21, 9, 42, 45, 25, 8, 22, 23, 24, 48];
const VOICE_CHAT: &[u32] = &[11, 14, 15, 6, 18, 37, 17, 13, 52, 16, 12, 46, 49];
const EVENTS: &[u32] = &[44, 33];
const APPS: &[u32] = &[31, 39, 50];

/// The groups of permissions a channel of `kind` shows, as headings with
/// their permissions' bit numbers.
pub fn channel_groups(kind: ChannelKind) -> &'static [(&'static str, &'static [u32])] {
    match kind {
        ChannelKind::Text => &[
            ("一般頻道權限", GENERAL),
            ("成員資格權限", MEMBERSHIP),
            ("文字頻道權限", TEXT),
            ("應用程式權限", APPS),
        ],
        ChannelKind::Voice => &[
            ("一般頻道權限", GENERAL),
            ("成員資格權限", MEMBERSHIP),
            ("語音頻道權限", VOICE),
            ("語音頻道聊天權限", VOICE_CHAT),
            ("活動權限", EVENTS),
            ("應用程式權限", APPS),
        ],
        ChannelKind::Category => &[
            ("一般類別權限", GENERAL),
            ("成員資格權限", MEMBERSHIP),
            ("文字頻道權限", TEXT),
            ("語音頻道權限", VOICE),
            ("應用程式權限", APPS),
            ("活動權限", EVENTS),
        ],
    }
}

/// A permission's title and description in a channel of `kind`, as
/// Discord words them there; `everyone` when it's @everyone's overwrite.
pub fn channel_permission(
    bit: u32,
    kind: ChannelKind,
    everyone: bool,
) -> (&'static str, &'static str) {
    use ChannelKind::{Category, Voice};
    let category = kind == Category;
    // Most read "these channels" for a category, "this channel" otherwise.
    let these = |one: &'static str, many: &'static str| if category { many } else { one };
    match bit {
        10 => (
            these("檢視頻道", "檢視頻道"),
            match (everyone, kind) {
                (true, Category) => {
                    "允許成員預設檢視這些頻道。對 @everyone 停用此權限會使文字頻道成為私人頻道。對 @everyone 停用此權限與「連線」權限會使語音頻道成為私人頻道。"
                }
                (true, Voice) => {
                    "允許成員預設檢視此頻道。對 @everyone 停用此權限與「連線」權限會使此頻道成為私人頻道。"
                }
                (true, _) => {
                    "允許成員預設檢視此頻道。對 @everyone 停用此權限會使此頻道成為私人頻道。"
                }
                (false, _) => these(
                    "允許成員預設檢視此頻道。",
                    "允許成員預設檢視這些頻道。",
                ),
            },
        ),
        4 => (
            these("管理頻道", "管理頻道"),
            match kind {
                Category => {
                    "允許成員變更這些頻道的名稱、簡介與文字／語音設定。他們也可以刪除這些頻道。"
                }
                Voice => {
                    "允許成員變更此頻道的名稱、簡介與語音設定。他們也可以刪除此頻道。"
                }
                _ => {
                    "允許成員變更此頻道的名稱、簡介與文字設定。他們也可以刪除此頻道。"
                }
            },
        ),
        28 => (
            "管理權限",
            these(
                "允許成員變更此頻道的權限。",
                "允許成員變更這些頻道的權限。",
            ),
        ),
        29 => (
            "管理 Webhook",
            these(
                "允許成員在此頻道中建立、編輯或刪除 Webhook，Webhook 可發布來自其他應用程式或網站的訊息。",
                "允許成員在這些頻道中建立、編輯或刪除 Webhook，Webhook 可發布來自其他應用程式或網站的訊息。",
            ),
        ),
        0 => (
            "建立邀請",
            match kind {
                Category => {
                    "允許成員透過指向這些頻道的直接邀請連結，邀請新人加入此伺服器。"
                }
                Voice => {
                    "允許成員透過指向此頻道的直接邀請連結，邀請新人加入此伺服器。若受邀者有連線權限，會自動加入語音頻道。"
                }
                _ => {
                    "允許成員透過指向此頻道的直接邀請連結，邀請新人加入此伺服器。"
                }
            },
        ),
        11 => (
            these("傳送訊息", "傳送訊息與建立貼文"),
            these(
                "允許成員在此頻道中傳送訊息。",
                "允許成員在這些頻道中傳送訊息並建立貼文。",
            ),
        ),
        14 => (
            "嵌入連結",
            these(
                "允許成員分享的連結在此頻道中顯示嵌入內容。",
                "允許成員分享的連結在這些頻道中顯示嵌入內容。",
            ),
        ),
        15 => (
            "附加檔案",
            these(
                "允許成員在此頻道中上傳檔案或媒體。",
                "允許成員在這些頻道中上傳檔案或媒體。",
            ),
        ),
        6 => (
            "新增反應",
            match kind {
                Category => {
                    "允許成員在這些頻道中為訊息新增新的表情符號反應。停用此權限時，成員仍可使用訊息上已有的反應。"
                }
                Voice => {
                    "允許成員在此頻道中為訊息新增新的表情符號反應，並在語音頻道中傳送反應。停用此權限時，成員仍可使用訊息上已有的反應。"
                }
                _ => {
                    "允許成員在此頻道中為訊息新增新的表情符號反應。停用此權限時，成員仍可使用訊息上已有的反應。"
                }
            },
        ),
        18 => (
            "使用外部表情符號",
            these(
                "若成員為 Discord Nitro 會員，允許其在此頻道中使用其他伺服器的表情符號。",
                "若成員為 Discord Nitro 會員，允許其在這些頻道中使用其他伺服器的表情符號。",
            ),
        ),
        37 => (
            "使用外部貼圖",
            these(
                "若成員為 Discord Nitro 會員，允許其在此頻道中使用其他伺服器的貼圖。",
                "若成員為 Discord Nitro 會員，允許其在這些頻道中使用其他伺服器的貼圖。",
            ),
        ),
        17 => (
            "提及 @everyone、@here 與所有身分組",
            these(
                "允許成員在此頻道中使用 @everyone 或 @here（僅上線成員）。他們也可以在此頻道中提及所有身分組，即使該身分組的「允許任何人提及此身分組」權限已停用。",
                "允許成員在這些頻道中使用 @everyone 或 @here（僅上線成員）。他們也可以在這些頻道中提及所有身分組，即使該身分組的「允許任何人提及此身分組」權限已停用。",
            ),
        ),
        13 => (
            "管理訊息",
            these(
                "允許成員刪除此頻道中其他成員訊息的嵌入內容，或將其移除。",
                "允許成員刪除這些頻道中其他成員訊息的嵌入內容，或將其移除。",
            ),
        ),
        51 => (
            "釘選訊息",
            these(
                "允許成員釘選或取消釘選此頻道中的任何訊息。",
                "允許成員釘選或取消釘選這些頻道中的任何訊息。",
            ),
        ),
        52 => (
            "略過慢速模式",
            these(
                "允許成員在此頻道中傳送訊息，不受慢速模式影響。",
                "允許成員在這些頻道中傳送訊息，不受慢速模式影響。",
            ),
        ),
        16 => (
            "閱讀訊息紀錄",
            these(
                "允許成員閱讀此頻道中先前傳送的訊息。停用此權限時，成員只能看到自己上線期間傳送的訊息。",
                "允許成員閱讀這些頻道中先前傳送的訊息。停用此權限時，成員只能看到自己上線期間傳送的訊息。",
            ),
        ),
        12 => (
            "傳送文字轉語音訊息",
            these(
                "允許成員在此頻道中以 /tts 開頭傳送文字轉語音訊息。任何正在查看此頻道的人都能聽見這些訊息。",
                "允許成員在這些頻道中以 /tts 開頭傳送文字轉語音訊息。任何正在查看該頻道的人都能聽見這些訊息。",
            ),
        ),
        31 => (
            "使用應用程式指令",
            these(
                "允許成員在此頻道中使用應用程式指令，包括斜線指令與右鍵選單指令。",
                "允許成員在這些頻道中使用應用程式指令，包括斜線指令與右鍵選單指令。",
            ),
        ),
        46 => (
            "傳送語音訊息",
            these(
                "允許成員在此頻道中傳送語音訊息。也需要「附加檔案」權限。",
                "允許成員在這些頻道中傳送語音訊息。也需要「附加檔案」權限。",
            ),
        ),
        49 => (
            "建立投票",
            these(
                "允許成員在此頻道中建立投票。",
                "允許成員在這些頻道中建立投票。",
            ),
        ),
        20 => (
            "連線",
            match (everyone, category) {
                (true, true) => {
                    "允許成員加入這些語音頻道並聽見他人。若對 @everyone 停用此權限與「檢視頻道」權限，這些頻道將成為私人頻道。"
                }
                (true, false) => {
                    "允許成員加入此語音頻道並聽見他人。若對 @everyone 停用此權限與「檢視頻道」權限，此頻道將成為私人頻道。"
                }
                (false, true) => "允許成員加入這些語音頻道並聽見他人。",
                (false, false) => "允許成員加入此語音頻道並聽見他人。",
            },
        ),
        21 => (
            "說話",
            these(
                "允許成員在此語音頻道中說話。停用此權限時，成員預設為靜音，直到具「靜音成員」權限者解除其靜音。",
                "允許成員在這些語音頻道中說話。停用此權限時，成員預設為靜音，直到具「靜音成員」權限者解除其靜音。",
            ),
        ),
        9 => (
            "影片",
            these(
                "允許成員在此語音頻道中分享影片、畫面或直播遊戲。",
                "允許成員在這些語音頻道中分享影片、畫面或直播遊戲。",
            ),
        ),
        39 => (
            "使用活動",
            these(
                "允許成員在此頻道中使用活動。",
                "允許成員在這些頻道中使用活動。",
            ),
        ),
        50 => (
            "使用外部應用程式",
            these(
                "允許成員已加入帳號的應用程式在此頻道中發布訊息。停用時，訊息將為私人訊息。",
                "允許成員已加入帳號的應用程式在這些頻道中發布訊息。停用時，訊息將為私人訊息。",
            ),
        ),
        42 => (
            "使用音效板",
            these(
                "允許成員在此語音頻道中播放伺服器音效板音效。",
                "允許成員在這些語音頻道中播放伺服器音效板音效。",
            ),
        ),
        45 => (
            "使用外部音效",
            "若成員為 Discord Nitro 會員，允許其使用其他伺服器的音效。",
        ),
        25 => (
            "使用語音活動",
            these(
                "允許成員在此語音頻道中直接說話。停用此權限時，成員必須使用按鍵說話。適合控制背景噪音或吵雜的成員。",
                "允許成員在這些語音頻道中直接說話。停用此權限時，成員必須使用按鍵說話。適合控制背景噪音或吵雜的成員。",
            ),
        ),
        8 => (
            "優先發言者",
            these(
                "讓成員在此語音頻道中更容易被聽見。啟用時，沒有此權限者的音量會自動降低。使用「按鍵說話（優先）」快速鍵可啟用優先發言者。",
                "讓成員在這些語音頻道中更容易被聽見。啟用時，沒有此權限者的音量會自動降低。使用「按鍵說話（優先）」快速鍵可啟用優先發言者。",
            ),
        ),
        22 => (
            "靜音成員",
            these(
                "允許成員在此語音頻道中將其他成員靜音（對所有人）。",
                "允許成員在這些語音頻道中將其他成員靜音（對所有人）。",
            ),
        ),
        23 => (
            "拒聽成員",
            these(
                "允許成員在此語音頻道中將其他成員拒聽，使其無法說話或聽見他人。",
                "允許成員在這些語音頻道中將其他成員拒聽，使其無法說話或聽見他人。",
            ),
        ),
        24 => (
            "移動成員",
            these(
                "允許成員中斷其他成員在此頻道的連線。他們也能將人移至自己具此權限的其他頻道。",
                "允許成員中斷其他成員在這些頻道的連線。他們也能將人移至自己具此權限的其他頻道。",
            ),
        ),
        34 => (
            these("管理討論串", "管理討論串與貼文"),
            these(
                "允許成員重新命名、刪除、關閉此頻道中的討論串，並為其開啟慢速模式。他們也可以檢視私人討論串。",
                "允許成員重新命名、刪除、關閉這些頻道中的討論串與貼文，並為其開啟慢速模式。他們也可以檢視私人討論串。",
            ),
        ),
        35 => (
            "建立公開討論串",
            these(
                "允許成員建立此頻道中所有人都能查看的討論串。",
                "允許成員建立這些頻道中所有人都能查看的討論串。",
            ),
        ),
        36 => (
            "建立私人討論串",
            these(
                "允許成員在此頻道中建立僅限受邀者的討論串。",
                "允許成員在這些頻道中建立僅限受邀者的討論串。",
            ),
        ),
        38 => (
            these(
                "在討論串中傳送訊息",
                "在討論串與貼文中傳送訊息",
            ),
            these(
                "允許成員在此頻道下的討論串中傳送訊息。",
                "允許成員在這些頻道下的討論串與貼文中傳送訊息。",
            ),
        ),
        33 => (
            "管理活動",
            these(
                "允許成員編輯與取消此頻道中的活動。",
                "允許成員編輯與取消這些頻道中的活動。",
            ),
        ),
        44 => (
            "建立活動",
            these(
                "允許成員在此頻道中建立活動。",
                "允許成員在這些頻道中建立活動。",
            ),
        ),
        48 => (
            "設定語音頻道狀態",
            "允許成員建立與編輯語音頻道狀態。",
        ),
        _ => ("", ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_lists_discords_permissions_each_with_its_words() {
        let count = |kind| -> usize {
            channel_groups(kind)
                .iter()
                .map(|(_, bits)| bits.len())
                .sum()
        };
        assert_eq!(
            (
                count(ChannelKind::Text),
                count(ChannelKind::Voice),
                count(ChannelKind::Category)
            ),
            (26, 34, 39)
        );
        for kind in [ChannelKind::Text, ChannelKind::Voice, ChannelKind::Category] {
            for (_, bits) in channel_groups(kind) {
                for &bit in *bits {
                    let (title, description) = channel_permission(bit, kind, false);
                    assert!(!title.is_empty() && !description.is_empty(), "{bit}");
                }
            }
        }
        assert_eq!(
            channel_permission(10, ChannelKind::Text, true).1,
            "允許成員預設檢視此頻道。對 @everyone 停用此權限會使此頻道成為私人頻道。"
        );
        assert_eq!(
            channel_permission(4, ChannelKind::Category, false).0,
            "管理頻道"
        );
    }
}
