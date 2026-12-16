//! 效能／平衡／品質快速設定：一組快取與保留上限，一鍵切換，
//! 不用逐項調整。平衡就是歷來的數值；效能約砍半，品質放寬約
//! 1.5–2 倍（仍有上限）。切換即時生效：各快取下次淘汰／載入時
//! 讀新上限，已常駐的背景圖要重開主題或重啟才會照新上限縮放，
//! 新選的 GIF 背景照新幀數／尺寸製作。既有主題不用重存。

use std::sync::atomic::{AtomicU8, Ordering};

/// 設定 → 進階 → 效能 的三段選擇。預設平衡（效能優先原則下
/// 不預設品質）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Preset {
    /// 效能優先：快取與保留約砍半，記憶體最低，圖片較常重載、
    /// 背景較軟。
    Performance,
    /// 平衡：歷來數值。
    #[default]
    Balanced,
    /// 品質優先：快取與保留放寬，捲動與切換較順、背景較清晰，
    /// 記憶體較高。
    Quality,
}

impl Preset {
    pub const ALL: [Preset; 3] = [Preset::Performance, Preset::Balanced, Preset::Quality];

    pub fn index(self) -> usize {
        match self {
            Preset::Performance => 0,
            Preset::Balanced => 1,
            Preset::Quality => 2,
        }
    }

    pub fn from_index(index: usize) -> Preset {
        Preset::ALL.get(index).copied().unwrap_or_default()
    }

    /// 這段預設的一組上限。
    pub fn params(self) -> Params {
        const MIB: usize = 1024 * 1024;
        match self {
            Preset::Performance => Params {
                listed_pictures: 15,
                kept_pictures: 30,
                kept_emoji_pictures: 50,
                pictured_around: 5,
                kept_channels: 3,
                kept_messages: 20,
                preview_cache_bytes: MIB / 2,
                frame_cache_bytes: 3 * MIB / 4,
                shared_frame_cache_bytes: 3 * MIB / 2,
                sheet_pixels: 1_048_576,
                still_pixels: 921_600,
                picture_frames: 12,
                video_frames: 1920,
                video_frame_ms: 125,
                sheet_side: 1600,
                kept_stream_previews: 2,
                picture_side: 64,
                emoji_side: 32,
                banner_size: (400, 160),
                preview_size: (400, 300),
            },
            Preset::Balanced => Params {
                listed_pictures: 60,
                kept_pictures: 120,
                kept_emoji_pictures: 200,
                pictured_around: 20,
                kept_channels: 12,
                kept_messages: 60,
                preview_cache_bytes: 2 * MIB,
                frame_cache_bytes: 3 * MIB,
                shared_frame_cache_bytes: 6 * MIB,
                sheet_pixels: 4_194_304,
                still_pixels: 2_359_296,
                picture_frames: 32,
                video_frames: 2880,
                video_frame_ms: 83,
                sheet_side: 2560,
                kept_stream_previews: 8,
                picture_side: 96,
                emoji_side: 48,
                banner_size: (480, 192),
                preview_size: (550, 400),
            },
            Preset::Quality => Params {
                listed_pictures: 120,
                kept_pictures: 240,
                kept_emoji_pictures: 400,
                pictured_around: 40,
                kept_channels: 24,
                kept_messages: 120,
                preview_cache_bytes: 4 * MIB,
                frame_cache_bytes: 6 * MIB,
                shared_frame_cache_bytes: 12 * MIB,
                sheet_pixels: 8_388_608,
                still_pixels: 4_718_592,
                picture_frames: 48,
                video_frames: 4800,
                video_frame_ms: 50,
                sheet_side: 3840,
                kept_stream_previews: 16,
                picture_side: 128,
                emoji_side: 64,
                banner_size: (600, 240),
                preview_size: (550, 400),
            },
        }
    }
}

/// 一段預設的全部上限。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Params {
    /// 私訊列表下載的頭像數。
    pub listed_pictures: usize,
    /// 畫面外保留的頭像／伺服器圖示數。
    pub kept_pictures: usize,
    /// 畫面外保留的自訂表情符號圖數。
    pub kept_emoji_pictures: usize,
    /// 畫面上下保留頭像的訊息列數。
    pub pictured_around: usize,
    /// 關閉後保留的頻道數。
    pub kept_channels: usize,
    /// 每頻道保留的最新訊息數。
    pub kept_messages: usize,
    /// 附件預覽解碼快取（bytes，全頻道共用）。
    pub preview_cache_bytes: usize,
    /// 單張動圖幀快取上限（bytes）。
    pub frame_cache_bytes: usize,
    /// 全部動圖幀快取共用上限（bytes）。
    pub shared_frame_cache_bytes: usize,
    /// GIF 背景拼圖載入後常駐像素上限（RGBA 約 4 倍 bytes）。
    pub sheet_pixels: u64,
    /// 靜態背景圖載入後常駐像素上限。
    pub still_pixels: u64,
    /// 新選 GIF 背景取樣的最多幀數。
    pub picture_frames: usize,
    /// 新選影片背景取樣的最多幀數：3–4 分鐘 OP 在效能／平衡／品質
    /// 約 8／12／20 fps，幀率有下限、寧可降單幀解析度，長度不截斷、幀多就降單幀解析度（拼圖
    /// 面積與常駐像素上限不變，記憶體有界）。
    pub video_frames: usize,
    /// 影片背景取樣間隔（毫秒），與 `video_frames` 一起決定幀率。
    pub video_frame_ms: u64,
    /// 新選 GIF 背景拼圖每邊上限。
    pub sheet_side: u32,
    /// 跨頻道 hover 直播預覽保留數。
    pub kept_stream_previews: usize,
    /// 頭像／伺服器圖示解碼邊長（顯示最大約 80px；96 已夠清晰，
    /// 64 在個人檔案卡略軟但常駐只剩四分之一）。
    pub picture_side: u32,
    /// 自訂表情符號抓圖邊長（文字中顯示約 22px，jumbo 約 48px）。
    pub emoji_side: u32,
    /// 橫幅解碼尺寸（卡片寬約 340px）。
    pub banner_size: (u32, u32),
    /// 附件預覽解碼尺寸上限。
    pub preview_size: (u32, u32),
}

static CURRENT: AtomicU8 = AtomicU8::new(1);

/// 套用預設（啟動讀設定時與使用者切換時呼叫）。即時生效：
/// 各快取下次淘汰／載入讀新值。
pub fn set(preset: Preset) {
    CURRENT.store(preset.index() as u8, Ordering::Relaxed);
}

pub fn current() -> Preset {
    Preset::from_index(CURRENT.load(Ordering::Relaxed) as usize)
}

/// 目前預設的一組上限。
pub fn params() -> Params {
    current().params()
}
