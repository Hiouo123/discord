//! Discord's permissions as a role's Permissions tab lists them: its
//! groups, in its order, with Discord's titles and descriptions. Those
//! Discord shows only in some servers say where; those only behind its
//! experiments, or on servers that sell subscriptions, aren't listed.

/// A group of permissions under its heading.
#[derive(Debug)]
pub struct PermissionGroup {
    pub heading: &'static str,
    pub permissions: &'static [PermissionInfo],
}

/// A permission as its switch shows it.
#[derive(Debug)]
pub struct PermissionInfo {
    /// Its bit's number in Discord's permissions.
    pub bit: u32,
    pub title: &'static str,
    pub description: &'static str,
    /// Discord lists it only on Community servers.
    pub community: bool,
    /// A warning after the description, in bold.
    pub warning: Option<&'static str>,
}

const fn permission(bit: u32, title: &'static str, description: &'static str) -> PermissionInfo {
    PermissionInfo {
        bit,
        title,
        description,
        community: false,
        warning: None,
    }
}

const fn community(bit: u32, title: &'static str, description: &'static str) -> PermissionInfo {
    PermissionInfo {
        community: true,
        ..permission(bit, title, description)
    }
}

/// A role's permissions, as Discord's Permissions tab groups them.
pub const ROLE_PERMISSIONS: [PermissionGroup; 8] = [
    PermissionGroup {
        heading: "一般伺服器權限",
        permissions: &[
            permission(
                10,
                "檢視頻道",
                "允許成員預設檢視頻道（私人頻道除外）。",
            ),
            permission(
                4,
                "管理頻道",
                "允許成員建立、編輯或刪除頻道。",
            ),
            permission(
                28,
                "管理身分組",
                "允許成員建立新身分組，並編輯或刪除低於其最高身分組的身分組。也允許成員變更他們可存取的個別頻道權限。",
            ),
            permission(
                43,
                "建立表情",
                "允許成員在此伺服器中新增自訂表情符號、貼圖與音效。",
            ),
            permission(
                30,
                "管理表情",
                "允許成員編輯或移除此伺服器中的自訂表情符號、貼圖與音效。",
            ),
            permission(
                7,
                "檢視稽核紀錄",
                "允許成員查看此伺服器中誰做了哪些變更的紀錄。",
            ),
            community(
                19,
                "檢視伺服器洞察",
                "允許成員查看伺服器洞察，其中顯示社群成長、參與度等資料。這將允許他們查看頻道活動的某些資料，即使是他們無法存取的頻道。",
            ),
            permission(
                29,
                "管理 Webhook",
                "允許成員建立、編輯或刪除 Webhook，Webhook 可將其他應用程式或網站的訊息發布到此伺服器。",
            ),
            permission(
                5,
                "管理伺服器",
                "允許成員變更此伺服器名稱、切換地區、查看所有邀請、將應用程式加入此伺服器，以及建立和更新 AutoMod 規則。",
            ),
        ],
    },
    PermissionGroup {
        heading: "成員資格權限",
        permissions: &[
            permission(
                0,
                "建立邀請",
                "允許成員邀請新人加入此伺服器。",
            ),
            permission(
                26,
                "變更暱稱",
                "允許成員變更自己的暱稱，也就是僅在此伺服器使用的自訂名稱。",
            ),
            permission(
                27,
                "管理暱稱",
                "允許成員變更其他成員的暱稱。",
            ),
            permission(
                1,
                "踢出、核准與拒絕成員",
                "踢出會將其他成員移出此伺服器。被踢出的成員若有另一份邀請，仍可重新加入。若伺服器啟用成員要求，此權限也允許核准或拒絕申請加入的成員。",
            ),
            permission(
                2,
                "停權成員",
                "允許成員永久停權其他成員，並刪除其在此伺服器的訊息紀錄。",
            ),
            permission(
                40,
                "將成員逾時",
                "將使用者逾時後，他們將無法在聊天中傳送訊息、在討論串中回覆、對訊息做出反應，或在語音或舞台頻道中說話。",
            ),
        ],
    },
    PermissionGroup {
        heading: "文字頻道權限",
        permissions: &[
            permission(
                11,
                "傳送訊息與建立貼文",
                "允許成員在文字頻道中傳送訊息，並在論壇頻道中建立貼文。",
            ),
            permission(
                38,
                "在討論串與貼文中傳送訊息",
                "允許成員在討論串及論壇頻道的貼文中傳送訊息。",
            ),
            permission(
                35,
                "建立公開討論串",
                "允許成員建立頻道中所有人都能查看的討論串。",
            ),
            permission(
                36,
                "建立私人討論串",
                "允許成員建立僅限受邀者的討論串。",
            ),
            permission(
                14,
                "嵌入連結",
                "允許成員分享的連結在文字頻道中顯示嵌入內容。",
            ),
            permission(
                15,
                "附加檔案",
                "允許成員在文字頻道中上傳檔案或媒體。",
            ),
            permission(
                6,
                "新增反應",
                "允許成員為訊息新增新的表情符號反應。停用此權限時，成員仍可使用訊息上已有的反應。",
            ),
            permission(
                18,
                "使用外部表情符號",
                "若成員為 Discord Nitro 會員，允許其使用其他伺服器的表情符號。",
            ),
            permission(
                37,
                "使用外部貼圖",
                "若成員為 Discord Nitro 會員，允許其使用其他伺服器的貼圖。",
            ),
            permission(
                17,
                "提及 @everyone、@here 與所有身分組",
                "允許成員使用 @everyone（伺服器中所有人）或 @here（僅該頻道中上線的成員）。他們也可以提及所有身分組，即使該身分組的「允許任何人提及此身分組」權限已停用。",
            ),
            permission(
                13,
                "管理訊息",
                "允許成員刪除其他成員訊息的嵌入內容，或將其移除。",
            ),
            permission(
                51,
                "釘選訊息",
                "允許成員釘選或取消釘選任何訊息。",
            ),
            permission(
                52,
                "略過慢速模式",
                "允許成員傳送訊息，不受慢速模式影響。",
            ),
            permission(
                34,
                "管理討論串與貼文",
                "允許成員重新命名、刪除、關閉討論串與貼文，並為其開啟慢速模式。他們也可以檢視私人討論串。",
            ),
            permission(
                16,
                "閱讀訊息紀錄",
                "允許成員閱讀頻道中先前傳送的訊息。停用此權限時，成員只能看到自己上線期間傳送的訊息。此限制不完全適用於討論串與論壇貼文。",
            ),
            permission(
                12,
                "傳送文字轉語音訊息",
                "允許成員以 /tts 開頭傳送文字轉語音訊息。任何正在查看該頻道的人都能聽見這些訊息。",
            ),
            permission(
                46,
                "傳送語音訊息",
                "允許成員傳送語音訊息。",
            ),
            permission(49, "建立投票", "允許成員建立投票。"),
        ],
    },
    PermissionGroup {
        heading: "語音頻道權限",
        permissions: &[
            permission(
                20,
                "連線",
                "允許成員加入語音頻道並聽見他人。",
            ),
            permission(
                21,
                "說話",
                "允許成員在語音頻道中說話。停用此權限時，成員預設為靜音，直到具「靜音成員」權限者解除其靜音。",
            ),
            permission(
                9,
                "影片",
                "允許成員在此伺服器中分享影片、畫面或直播遊戲。",
            ),
            permission(
                42,
                "使用音效板",
                "允許成員播放伺服器音效板音效。",
            ),
            permission(
                45,
                "使用外部音效",
                "若成員為 Discord Nitro 會員，允許其使用其他伺服器的音效。",
            ),
            permission(
                25,
                "使用語音活動",
                "允許成員在語音頻道中直接說話。停用此權限時，成員必須使用按鍵說話。適合控制背景噪音或吵雜的成員。",
            ),
            permission(
                8,
                "優先發言者",
                "讓成員在語音頻道中更容易被聽見。啟用時，沒有此權限者的音量會自動降低。",
            ),
            permission(
                22,
                "靜音成員",
                "允許成員在語音頻道中將其他成員靜音（對所有人）。",
            ),
            permission(
                23,
                "拒聽成員",
                "允許成員在語音頻道中將其他成員拒聽，使其無法說話或聽見他人。",
            ),
            permission(
                24,
                "移動成員",
                "允許成員中斷其他成員的連線，或在具此權限者可存取的語音頻道之間移動他們。",
            ),
            permission(
                48,
                "設定語音頻道狀態",
                "允許成員建立與編輯語音頻道狀態。",
            ),
        ],
    },
    PermissionGroup {
        heading: "應用程式權限",
        permissions: &[
            permission(
                31,
                "使用應用程式指令",
                "允許成員使用應用程式指令，包括斜線指令與右鍵選單指令。",
            ),
            permission(39, "使用活動", "允許成員使用活動。"),
            permission(
                50,
                "使用外部應用程式",
                "允許成員已加入帳號的應用程式發布訊息。停用時，訊息將為私人訊息。",
            ),
        ],
    },
    PermissionGroup {
        heading: "舞台頻道權限",
        permissions: &[community(
            32,
            "申請發言",
            "允許在舞台頻道中申請發言。舞台管理員會手動核准或拒絕每項申請。",
        )],
    },
    PermissionGroup {
        heading: "活動權限",
        permissions: &[
            permission(44, "建立活動", "允許成員建立活動。"),
            permission(
                33,
                "管理活動",
                "允許成員編輯與取消活動。",
            ),
        ],
    },
    PermissionGroup {
        heading: "進階權限",
        permissions: &[PermissionInfo {
            warning: Some("授予此權限很危險。"),
            ..permission(
                3,
                "管理員",
                "具此權限的成員將擁有所有權限，並略過所有頻道專屬權限或限制（例如，這些成員可存取所有私人頻道）。",
            )
        }],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_permission_shows_once_as_discord_counts_them() {
        let all: Vec<u32> = ROLE_PERMISSIONS
            .iter()
            .flat_map(|group| group.permissions.iter().map(|info| info.bit))
            .collect();
        let mut unique = all.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), all.len());
        let plain = ROLE_PERMISSIONS
            .iter()
            .flat_map(|group| group.permissions)
            .filter(|info| !info.community)
            .count();
        assert_eq!((plain, all.len()), (49, 51));
    }
}
