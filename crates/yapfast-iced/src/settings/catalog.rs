//! Every setting Settings' pages show, in one table: its name, the card
//! and page it's on, one line saying what it does, the longer explanation
//! behind its info button, and words a search finds it by.
//!
//! The pages draw a setting's row from here (`Page::row`), the search
//! lists the rows that match ([`found`]), and a card's Reset puts back
//! those of its settings that have a default ([`restore`]). A new setting
//! gets a line in [`catalog!`], under its card, and its row on its page.
//!
//! What a page has that isn't a setting (an editor, a list, a button) is
//! a [`Place`] in [`PLACES`]: the search finds it and opens its page.

use yapfast_core::{
    application::AppState,
    noise::{DEFAULT_SENSITIVITY, Strength, Suppressor},
    push_to_talk::DEFAULT_RELEASE_DELAY,
    themes::Performance,
    voice_modules::{DEFAULT_KBPS, LEAST_KBPS},
};

use super::{
    Event, Section,
    appearance::{Cosmetic, Event as Look},
    pages::Pref,
    theme_marketplace::Tab,
    voice::Event as Voice,
};
use crate::layout::{Animate, AnimationKind, DEFAULT_TEXT_SIZE, InputMode, Layout, SCROLL_SPEEDS};

/// A card of a settings page: a titled group of settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Card {
    Devices,
    Input,
    Processing,
    Video,
    VoiceAdvanced,
    Sounds,
    Soundboard,
    MessageDisplay,
    MessageSending,
    MessageShortcuts,
    NitroSim,
    Notifications,
    Language,
    DateTime,
    Reading,
    Density,
    Motion,
    Animations,
    Theme,
    BackgroundMedia,
    Font,
    Text,
    Menus,
    Sidebar,
    People,
    ThemeApplied,
    ThemeMotion,
    AppIcon,
    TitleBar,
    SeeThrough,
    Startup,
    Performance,
    Network,
    Developer,
    DiscordSync,
    Games,
    Updates,
}

impl Card {
    /// The card's title on its page.
    pub fn title(self) -> &'static str {
        match self {
            Card::Devices => "裝置",
            Card::Input => "輸入",
            Card::Processing => "語音處理",
            Card::Video => "視訊與串流",
            Card::VoiceAdvanced => "進階",
            Card::Network => "網路",
            Card::Sounds => "音效",
            Card::Soundboard => "音效板",
            Card::MessageDisplay => "顯示",
            Card::MessageSending => "傳送",
            Card::MessageShortcuts => "捷徑",
            Card::NitroSim => "Nitro 模擬",
            Card::Notifications => "桌面通知",
            Card::Language => "應用程式語言",
            Card::DateTime => "日期與時間",
            Card::Reading => "閱讀",
            Card::Density => "視覺密度",
            Card::Motion => "動態效果",
            Card::Animations => "動態圖片",
            Card::Theme => "主題",
            Card::BackgroundMedia => "背景影片與音樂",
            Card::Font => "字型",
            Card::Text => "文字",
            Card::Menus => "選單",
            Card::Sidebar => "側邊欄與成員清單",
            Card::People => "其他人的個人檔案",
            Card::ThemeApplied => "已套用的主題",
            Card::ThemeMotion => "效能與動態效果",
            Card::AppIcon => "圖示",
            Card::TitleBar => "標題列",
            Card::SeeThrough => "透明度",
            Card::Startup => "啟動與關閉",
            Card::Performance => "效能",
            Card::Developer => "開發者",
            Card::DiscordSync => "隱私與同步",
            Card::Games => "分享",
            Card::Updates => "更新",
        }
    }

    /// The page it's on.
    pub fn section(self) -> Section {
        match self {
            Card::Devices | Card::Input | Card::Processing | Card::Video | Card::VoiceAdvanced => {
                Section::Voice
            }
            Card::Sounds | Card::Soundboard => Section::Sounds,
            Card::MessageDisplay | Card::MessageSending | Card::MessageShortcuts | Card::NitroSim => {
                Section::Messages
            }
            Card::Notifications => Section::Notifications,
            Card::Language | Card::DateTime => Section::LanguageTime,
            Card::Reading | Card::Density | Card::Motion | Card::Animations => {
                Section::Accessibility
            }
            Card::Theme | Card::BackgroundMedia | Card::Font | Card::Text | Card::Menus | Card::Sidebar | Card::People => {
                Section::Appearance
            }
            Card::ThemeApplied | Card::ThemeMotion => Section::Themes,
            Card::AppIcon | Card::TitleBar | Card::SeeThrough | Card::Startup => Section::Window,
            Card::Performance | Card::Network | Card::Developer => Section::Advanced,
            Card::DiscordSync => Section::Discord,
            Card::Games => Section::Games,
            Card::Updates => Section::About,
        }
    }

    /// Folded until opened: the settings few people change.
    pub fn folds(self) -> bool {
        matches!(self, Card::VoiceAdvanced | Card::Network)
    }
}

/// A setting as the table has it.
pub struct Entry {
    pub key: Key,
    pub card: Card,
    pub label: &'static str,
    /// One line saying what it does.
    pub hint: &'static str,
    /// The rest, behind the row's info button.
    pub more: &'static str,
    /// Words a search finds it by, besides its own.
    pub words: &'static str,
}

/// The settings (`Key`) and their table (`CATALOG`), in one order.
macro_rules! catalog {
    ($($key:ident in $card:ident: $label:expr, $hint:expr, $more:expr, $words:expr;)*) => {
        /// A setting: one row of a settings page.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Key {
            $($key),*
        }

        /// Every setting, in its page's order; `Key as usize` is its place.
        pub const CATALOG: &[Entry] = &[
            $(Entry {
                key: Key::$key,
                card: Card::$card,
                label: $label,
                hint: $hint,
                more: $more,
                words: $words,
            }),*
        ];
    };
}

catalog! {
    // Voice & Video.
    Microphone in Devices: "麥克風", "", "", "input device mic";
    MicrophoneVolume in Devices: "麥克風音量", "通話傳送麥克風聲音的音量。", "", "input gain";
    Speakers in Devices: "喇叭", "", "", "output device headphones";
    SpeakerVolume in Devices: "喇叭音量", "通話播放的音量。", "", "output";
    MicTest in Devices: "麥克風測試",
        "播放你的聲音給你聽，包含降噪與音量設定。",
        "請戴耳機，否則會有回音。",
        "microphone check playback";
    InputMode in Input: "輸入模式",
        "語音活動在你說話時傳送；按鍵說話在按住按鍵時傳送。",
        "", "ptt";
    InputSensitivity in Input: "輸入靈敏度",
        "聲音大於滑桿位置時，幸運術 就會傳送你的聲音。",
        "其他聲音要再大 18 dB 才會傳送。音量條顯示降噪後、依目前音量的麥克風聲音，也就是 幸運術 用來判斷的聲音。",
        "voice activity gate threshold level";
    PushToTalkKeybind in Input: "按鍵說話快捷鍵", "說話時要按住的按鍵。", "", "ptt shortcut";
    PushToTalkDelay in Input: "按鍵說話放開延遲",
        "放開按鍵後，麥克風繼續傳送多久。",
        "短暫延遲可避免字尾被切掉。",
        "ptt";
    UnmuteOnJoin in Input: "加入通話時開啟麥克風",
        "關閉時，你會以靜音加入，準備好再取消靜音。", "", "mute";
    NoiseSuppression in Processing: "降噪",
        "去除麥克風的背景噪音。",
        "DeepFilterNet 也會去除打字等突發噪音；RNNoise 耗用的處理較少。關閉時直接傳送麥克風原音，適合安靜的房間。通話中切換會立即生效。",
        "deepfilternet rnnoise krisp background";
    NoiseStrength in Processing: "降噪強度",
        "去除多少噪音。",
        "「完整」去除最多噪音，但可能切掉輕笑與氣音笑聲。「中等」與「輕微」會保留一點房間的聲音，聽起來較自然，也會讓多一點噪音通過。",
        "full medium light";
    LevelVoice in Processing: "平穩你的聲音",
        "靠近或遠離麥克風時，讓聲音保持穩定。",
        "耳語與喊叫仍會照原樣傳送。",
        "automatic gain control agc leveling";
    RoomEcho in Processing: "去除房間回音",
        "適合空曠或回音大的房間，那會讓聲音聽起來很遠。",
        "會多用一點處理資源，聲音也會晚 10 ms 傳出。",
        "dereverb reverb";
    Camera in Video: "攝影機", "", "", "webcam video device";
    CameraTest in Video: "攝影機預覽", "在通話顯示前，先看攝影機拍到的畫面。", "", "webcam test video";
    GpuEncoding in Video: "用 GPU 編碼串流",
        "分享畫面時使用顯示卡的視訊編碼器。",
        "幾乎不耗處理器時間，低位元率時畫質也較好。關閉或沒有編碼器時，幸運術 改用處理器編碼。",
        "hardware acceleration nvenc vaapi amf go live screen share";
    LivePreview in Video: "加強直播預覽畫質",
        "以串流本身的解析度與影格率顯示自己的預覽。",
        "會用更多資源，並套用到下一場串流。",
        "go live screen share";
    HideShareCursor in Video: "分享時隱藏游標",
        "不讓滑鼠指標出現在分享的畫面與視窗中。套用到下一場串流。",
        "", "go live screen share screenshare";
    RawMicrophone in VoiceAdvanced: "原始麥克風",
        "直接傳送麥克風原音，適合已自行處理聲音的麥克風。",
        if cfg!(windows) {
            "適合用 Equalizer APO 等工具處理的麥克風。會關閉回音消除、降噪、自動增益、聲音平穩與語音閘門，因此語音活動會一直傳送。按鍵說話仍可使用。開啟後也會讓 Windows 的音效運作，這是 Equalizer APO 需要的。"
        } else {
            "適合用 EasyEffects 等工具處理的麥克風。會關閉回音消除、降噪、自動增益、聲音平穩與語音閘門，因此語音活動會一直傳送。按鍵說話仍可使用。"
        },
        "unprocessed easyeffects equalizer apo";
    StereoMicrophone in VoiceAdvanced: "立體聲麥克風",
        "錄下麥克風或錄音介面的兩個聲道，並分開傳送。",
        "幸運術 的語音處理只聽一個聲道，所以立體聲會以原音傳出。其他人在 Discord 桌面版與 幸運術 會聽到立體聲；瀏覽器與手機可能以單聲道播放。",
        "channels audio interface";
    Bitrate in VoiceAdvanced: "位元率",
        "你的聲音佔用多少資料。未變更時 幸運術 以 128 kbps 傳送。",
        "Discord 官方應用程式使用頻道的位元率，未經伺服器變更時為 64 kbps；有三個加成的伺服器最高 384 kbps，這裡也到此為止。",
        "kbps quality opus";
    ConstantBitrate in VoiceAdvanced: "固定位元率",
        "每個時刻都用滿位元率，安靜時也一樣，而不是取平均。",
        "", "cbr";
    MicrophoneBoost in VoiceAdvanced: "麥克風增益",
        "在其他處理聽到之前，先放大太小聲的麥克風。",
        "之後仍會套用麥克風音量。增益會超出麥克風能達到的範圍，所以大聲時會破音。",
        "gain db quiet";
    PacketPriority in VoiceAdvanced: "服務品質高封包優先權",
        "提示路由器語音封包為高優先權。",
        "設定後，某些路由器或網路服務供應商可能運作異常。重新加入通話後生效。",
        "qos dscp router";
    WindowsEffects in VoiceAdvanced: "讓 Windows 處理你的麥克風",
        "執行 Windows 與音效驅動程式加到麥克風上的效果。",
        "例如它們自己的降噪。關閉時 幸運術 會跳過，因為它們可能在 幸運術 的處理之上讓聲音變悶。如果沒有它們麥克風聽起來更差（某些筆電麥克風會這樣），請開啟。",
        "audio enhancements driver";

    // Sounds.
    SoundSet in Sounds: "音效組", "幸運術 音效使用的樂器。", "", "kalimba piano marimba rhodes";
    SoundVolume in Sounds: "事件音量", "訊息、語音與串流音效播放的音量。", "", "notification sound";
    AdjustEachSound in Sounds: "調整每個音效",
        "設定每個音效的音量，佔事件音量的比例。0% 會關閉該音效。", "", "mute";
    CustomSounds in Sounds: "自訂音效組",
        "播放你自己的音效檔案。在音效選單選「自訂」來挑檔案。",
        "WAV、Ogg、Opus 與 MP3 檔案最大 1 MiB；事件音效上限 4 秒，通話鈴聲上限 6 秒。",
        "upload ringtone";
    SoundboardVolume in Soundboard: "音效板音量",
        "通話中音效板聲音的音量，包括你與其他人的。",
        "Discord 會在你所有裝置上保留此設定。", "";
    EntranceSound in Soundboard: "進場音效",
        "你加入語音頻道或私訊通話時，播放給裡面所有人聽。",
        "舞台頻道不適用。伺服器自己的音效優先於所有伺服器共用的。選擇音效需要 Nitro。",
        "join sound";

    // Messages.
    LinkPreviews in MessageDisplay: "顯示連結預覽",
        "訊息下方連結、影片與機器人的卡片。連結的圖片仍會顯示。", "", "embeds";
    CompactAvatars in MessageDisplay: "顯示使用者頭像",
        "精簡訊息顯示中，名字前的小頭像。", "", "pictures";
    CollapseLong in MessageDisplay: "摺疊長訊息",
        "長訊息與程式碼只顯示前幾行，點「顯示更多」看其餘內容。", "", "fold";
    BoostGems in MessageDisplay: "顯示加成寶石",
        "成員清單中，為 Discord 伺服器加成的成員名字旁的寶石。", "", "";
    ShareTyping in MessageSending: "讓其他人看到你正在輸入",
        "其他人輸入時，這裡仍會顯示。", "", "typing indicator";
    ReplyPing in MessageSending: "提及你回覆的人",
        "他們會收到你的回覆通知。可用回覆列上的 @ 開關切換單則回覆。", "", "ping";
    StripTracking in MessageSending: "移除你傳送連結中的追蹤參數",
        "連結仍會前往同一個頁面。",
        "移除 utm_source、fbclid 等標籤，以及 YouTube、Spotify 與 X 的分享 id。",
        "utm privacy";
    FakeNitro in NitroSim: "啟用 Nitro 模擬",
        "沒有 Nitro 時，用圖片連結冒充跨服表情符號與貼圖。有 Nitro 時請關閉，走原本的功能。", "", "fake nitro";
    FakeNitroEmoji in NitroSim: "跨服表情符號（圖片連結）",
        "別的伺服器的表情符號改送圖片連結，Discord 會嵌入成圖片。", "", "fake nitro emoji";
    FakeNitroStickers in NitroSim: "跨服貼圖（圖片送出）",
        "別的伺服器的貼圖改送圖片訊息。", "", "fake nitro sticker";
    PeekChannels in MessageShortcuts: "預覽頻道",
        "在頻道或私訊上按住 Alt，不開啟也能看最新訊息。",
        "預覽不會標記為已讀。", "preview";
    ReactionDigits in MessageShortcuts: "用數字鍵快速加反應",
        "開啟訊息選單時，1 到 4 可加上頂端的四個反應。",
        "每個反應的角落都有編號。", "emoji";
    DmSearchSwitcher in MessageShortcuts: "用快速切換器搜尋私訊",
        "私訊清單上方的欄位會開啟快速切換器，而不是篩選清單。",
        "就像 Discord 的「尋找或開始對話」。", "find conversation";

    // Notifications.
    Notifications in Notifications: "顯示桌面通知",
        "幸運術 不在前景時的新訊息通知。點一下可開啟對話。", "", "";
    NotificationText in Notifications: "顯示訊息內容",
        "關閉時只顯示誰寫的、寫在哪裡，適合別人看得到的螢幕。", "", "privacy content";
    FlashTaskbar in Notifications: "閃爍工作列",
        "有通知時閃爍，直到你回到 幸運術。",
        "無論如何，視窗標題都會計算等待中的提及與私訊。", "";

    // Language & Time.
    Language in Language: "語言", "", "", "locale";
    TimeFormat in DateTime: "時間格式", "「自動」會跟隨系統的時間格式。", "", "12-hour 24-hour clock";
    ClockSeconds in DateTime: "顯示秒數", "在訊息時間戳記中包含秒數。", "", "clock";
    DateFormat in DateTime: "日期格式", "日、月、年的順序。", "", "";

    // Accessibility.
    TextSize in Reading: "聊天文字大小", "調整聊天字型的大小。", "", "font zoom";
    ScrollSpeed in Reading: "捲動速度",
        "滑鼠滾輪或觸控板捲動清單與訊息欄的距離。", "", "wheel";
    ChatDisplay in Density: "聊天訊息顯示", "變更聊天訊息的外觀。",
        "「精簡」把每則訊息放在一行：時間、名字、文字。用自己方式排版訊息的主題會保留其版面。",
        "compact cozy irc";
    GroupSpacing in Density: "訊息群組間距",
        "調整訊息群組之間的間距。", "", "gap padding";
    ReducedMotion in Motion: "啟用減少動態效果",
        "減少動畫、懸停效果與其他動態效果。",
        "主題動畫會保持靜止，動態圖片也會停止播放。", "";
    SyncReducedMotion in Motion: "與電腦設定同步",
        "減少動態效果會跟隨桌面是否關閉動畫。", "", "";
    Animations in Animations: "播放動畫", "GIF、貼圖、表情符號與其他動態圖片何時播放。", "", "gif autoplay";
    AnimateGifs in Animations: "GIF 動畫", "", "", "";
    AnimateStickers in Animations: "貼圖動畫", "", "", "";
    AnimateEmoji in Animations: "表情符號動畫", "", "", "";
    AnimateOther in Animations: "其他圖片動畫", "例如頭像與個人檔案橫幅。", "", "avatar banner";

    // Appearance.
    Theme in Theme: "主題", "", "", "colours dark light";
    Font in Font: "你自己的字型", "", "", "typeface custom";
    FontSmoothing in Font: "字型平滑",
        "字母邊緣如何平滑。變更後重新啟動 幸運術 才生效。",
        "「灰階」用灰色階平滑字母邊緣。「子像素」用顯示器的色彩通道讓邊緣更銳利。「無」會關閉平滑。",
        "antialiasing subpixel grayscale";
    ReadableText in Text: "易讀文字",
        "訊息、名字、頻道與你輸入的文字，在每個主題都使用 幸運術 自己的字型。",
        "主題的美術、顏色與版面保持不變。", "";
    TextGlow in Text: "繪製文字光暈",
        "主題在文字周圍加的柔和邊緣。",
        "關閉時，文字保留陰影與外框，繪製也較省。", "";
    Submenus in Menus: "子選單", "列的子選單在選單旁開啟，還是在裡面往下展開。", "", "";
    SubmenusSlide in Menus: "滑動開啟子選單", "關閉時，選單清單會立刻開啟與摺疊。", "", "animation";
    DockPeople in Sidebar: "在「語音已連線」下顯示通話中的人",
        "在側邊欄底部列出通話中的前八個人。",
        "這樣在應用程式任何地方都看得到他們。", "voice users";
    BoostGoal in Sidebar: "顯示加成目標",
        "伺服器頻道上方的加成進度條。", "", "boosts progress";
    PlainFolderIcons in Sidebar: "使用簡單的資料夾圖示",
        "把關閉資料夾中的伺服器預覽換成單一彩色圖示。", "", "server list rail";
    ActivityCards in Sidebar: "顯示活動卡片",
        "伺服器成員正在玩什麼，顯示在成員清單上方。",
        "關閉時只保留「活動」標題，點眼睛圖示可再次顯示。", "";
    ProfileEffects in People: "播放個人檔案特效", "有些人放在個人檔案卡片上的動畫。", "", "";
    Decorations in People: "顯示頭像裝飾", "人們頭像周圍的圖片。", "", "";
    Nameplates in People: "顯示名牌",
        "成員清單中人們列後方、以及你的帳號卡片上的圖片。", "", "";
    MovingCosmetics in People: "裝飾與名牌動畫",
        "指向時會播放，就像 Discord 一樣。關閉時保持靜止。", "", "";
    NameStyles in People: "顯示名稱樣式", "人們給顯示名稱的字型與顏色。", "", "";
    NameColours in People: "繪製身分組顏色漸層",
        "有漸層或全息身分組顏色的名字上流動的顏色。",
        "關閉時，名字保留身分組的第一個顏色。", "";
    ServerTags in People: "顯示伺服器標籤", "人們名字旁的標籤與徽章。", "", "clan";
    ProfileFrames in People: "顯示個人檔案外框", "有些人放在個人檔案卡片周圍的外框。", "", "";
    Badges in People: "顯示徽章",
        "Discord 列在個人檔案上的徽章，以及提示顯示的等級。",
        "關閉時，不會要求它們的圖片或等級。", "";
    ProfileBackgrounds in People: "顯示個人檔案背景",
        "個人檔案卡片頂端的橫幅圖片與其顏色。",
        "關閉時，頂端保留卡片自己的顏色，也不會要求橫幅。", "banner";
    CardConnections in People: "在個人檔案卡片上顯示連結帳號",
        "人們連結的帳號，例如 Steam 或 GitHub，在卡片上如同完整個人檔案一樣顯示。", "", "";

    // Themes: the applied theme's own settings, then every theme's.
    ThemeContent in ThemeApplied: "讓主題套用樣式到人們的個人檔案與媒體",
        "關閉時，所有人的圖片、顏色與個人檔案都照他們製作的樣子顯示。", "", "avatars banners";
    ThemeNotificationSounds in ThemeApplied: "通知音效",
        "主題的訊息、提及與通話音效，取代 幸運術 的。",
        "你的音效音量與勿擾模式仍適用。", "theme sound pack";
    ThemeInterfaceSounds in ThemeApplied: "介面音效",
        "點擊、懸停、選單與傳送。只在 幸運術 在前景時，勿擾模式下絕不播放。", "",
        "theme ui click hover";
    ThemeInterfaceVolume in ThemeApplied: "介面音效音量", "主題介面音效播放的音量。", "", "";
    ThemePerformance in ThemeMotion: "效能",
        "已安裝主題執行多少：所有動畫、輕量的，或都不執行。", "",
        "full balanced light fps battery cpu animations";
    ThemeReduceMotion in ThemeMotion: "減少動態效果",
        "讓主題動畫與特效、以及 GIF、表情符號與貼圖靜止。無障礙功能裡也有此設定。",
        "無論效能設為何都適用。", "reduced accessibility";
    ThemeTransitions in ThemeMotion: "頻道間轉場",
        "效能為「完整」時，切換頻道或伺服器時主題的淡入淡出或溶解效果。",
        "關閉時，頻道會立刻顯示。", "animation fade dissolve";

    // Window.
    AppIcon in AppIcon: "應用程式圖示", "", "", "logo";
    TrayIcon in AppIcon: "在系統匣使用應用程式圖示", "關閉時，系統匣圖示有自己的選擇。", "", "";
    SystemTitleBar in TitleBar: "使用系統標題列",
        "由桌面繪製視窗標題列與按鈕。關閉時由 幸運術 自己繪製。", "", "decorations";
    DiscordBar in TitleBar: "顯示 Discord 的列",
        "返回與前進、你所在位置、收件匣與說明，如 Discord 應用程式顯示的樣子。",
        "關閉時，收件匣與說明會移到頻道標頭。", "";
    SeeThrough in SeeThrough: "透明視窗",
        "桌面有多少會透過視窗背景顯示。",
        "文字、選單與彈出視窗保持不透明。", "transparent blur frosted glass acrylic mica";
    CloseToTray in Startup: "關閉到系統匣",
        "關閉視窗後 幸運術 仍在系統匣執行，通話也繼續。",
        "從系統匣圖示選單結束。", "minimize";
    OpenOnStartup in Startup: "開機時自動啟動幸運術", "登入 Windows 時自動開啟幸運術。", "", "autostart login 開機啟動";
    StartMinimized in Startup: "最小化啟動 幸運術", "在背景啟動 幸運術，不打擾你。", "", "tray";
    MultipleWindows in Startup: "允許多個視窗",
        "幸運術 執行中再次啟動會開啟另一個 幸運術，有自己的視窗與系統匣圖示。",
        "關閉時，會把已開啟的視窗帶到前景。", "instances";

    // Advanced.
    PerfPreset in Performance: "效能／品質快速設定",
        "一鍵調整圖片快取、動圖與背景上限、頻道保留：效能優先記憶體最低，品質優先較順較清晰，平衡在中間。",
        "切換即時生效；已顯示的背景圖重開主題或重啟後照新上限。", "performance quality balanced cache memory 效能 品質 平衡 快取 記憶體";
    VideoBackground in BackgroundMedia: "影片背景",
        "主題背景可選 MP4／WebM 影片（3–4 分鐘 OP 也行），選取時取樣成動畫，不即時解碼。關閉只擋影片選取，圖片與 GIF 主題照常。",
        "幀率依效能預設（效能 8／平衡 12／品質 20 fps），長片降單幀解析度換幀率，記憶體有界。影片的聲音不保留，音樂請用下方背景音樂。",
        "video background mp4 webm op 影片 背景";
    BgMusic in BackgroundMedia: "背景音樂",
        "循環播放選的音樂檔。視窗失焦或最小化自動暫停，進語音頻道自動禁音，離開恢復。",
        "預設關閉。支援 MP3／Ogg／WAV／Opus／M4A／FLAC。",
        "background music bgm 音樂";
    BgMusicFile in BackgroundMedia: "音樂檔案", "選擇要循環播放的音樂檔。", "", "music file mp3";
    BgMusicVolume in BackgroundMedia: "音樂音量", "背景音樂的音量。", "", "music volume";
    GpuRendering in Performance: "用 GPU 繪製",
        "硬體加速。關閉時 幸運術 用處理器繪製，記憶體用量約一半。",
        "", "graphics card";
    VoicePrime in Network: "加入通話前先傳送封包",
        "某些封鎖通話的網路，在幾個小封包後就會放行。",
        "通話連線前，先傳幾個小封包到語音伺服器再等待，如 Discord Drover 的做法。加入通話會多等這段時間。",
        "drover blocked censorship";
    Proxy in Network: "代理伺服器", "用於 Discord 的訊息、圖片、驗證碼，以及通話開始時的連線。",
        "通話的聲音與視訊不會經過它。只使用你信任的代理伺服器。socks5h:// 讓代理伺服器查詢 Discord 的位址，適用於你的網路查詢被封鎖時。",
        "socks5 http blocked";
    DeveloperMode in Developer: "開發者模式",
        "選單會提供伺服器、頻道與人們的「複製 ID」。",
        "寫使用 Discord API 的應用程式時很有幫助。", "copy id";
    DiscordLinks in Developer: "在 幸運術 開啟 Discord 連結",
        "其他應用程式與捷徑的 discord:// 連結會在這裡開啟，而不是 Discord。",
        "關閉後會還給原本處理它們的應用程式。", "protocol handler";
    LogLevel in Developer: "記錄等級", "幸運術 寫入記錄的詳細程度。", "", "diagnostics debug";

    // Discord.
    HiddenChannels in DiscordSync: "顯示你無法存取的頻道",
        "它們會顯示為鎖定。伺服器管理員是刻意隱藏的。", "", "";
    SyncReads in DiscordSync: "在 Discord 標記訊息為已讀",
        "你在 幸運術 讀過的頻道，在 Discord 應用程式也會顯示為已讀。", "", "ack";
    ShowIdle in DiscordSync: "我離開時顯示為閒置",
        "10 分鐘未使用 幸運術 後，如 Discord 一樣。",
        "無論如何，你離開時手機都會收到通知。", "afk status";
    HideBlocked in DiscordSync: "隱藏你封鎖的人的訊息",
        "完全不顯示，而不是顯示一行可展開的提示。", "", "";

    // Game Activity.
    ShareGame in Games: "分享你玩的遊戲",
        "你的 Discord 帳號會保留此設定，所以在 Discord 應用程式也相同。",
        "幸運術 會在執行中的程式裡找遊戲，在 Linux 上也會接收遊戲傳送的 Rich Presence。",
        "rich presence status playing";

    // About.
    CheckUpdates in Updates: "自動檢查更新", "啟動時與每 6 小時向 Google 雲端檢查新 build。", "", "upgrade";
    AutoInstall in Updates: "自動下載安裝", "有新 build 時自動下載、覆蓋並重新啟動，不再詢問。", "", "auto update install";
}

impl Key {
    pub fn entry(self) -> &'static Entry {
        &CATALOG[self as usize]
    }

    pub fn card(self) -> Card {
        self.entry().card
    }

    pub fn section(self) -> Section {
        self.card().section()
    }

    /// The key a NEW tag knows it by (`yapfast_core::new_tags`).
    pub fn tag(self) -> Option<&'static str> {
        match self {
            Key::CheckUpdates => Some("check-updates"),
            Key::AutoInstall => Some("auto-install-updates"),
            _ => None,
        }
    }
}

/// The settings on `card`, in their order.
pub fn keys(card: Card) -> impl Iterator<Item = Key> {
    CATALOG
        .iter()
        .filter(move |entry| entry.card == card)
        .map(|entry| entry.key)
}

/// Whether a search for `query` finds something described by `texts`:
/// every word of it is in one of them, whatever the case. No words find
/// nothing.
pub fn matches(query: &str, texts: &[&str]) -> bool {
    let query = query.to_lowercase();
    let mut words = query.split_whitespace().peekable();
    words.peek().is_some()
        && words.all(|word| texts.iter().any(|text| text.to_lowercase().contains(word)))
}

/// The settings a search for `query` finds: every word of it is in the
/// setting's name, what it does, its card or page, or its search words.
pub fn found(query: &str) -> impl Iterator<Item = &'static Entry> {
    let query = query.to_owned();
    CATALOG.iter().filter(move |entry| {
        matches(
            &query,
            &[
                entry.label,
                entry.hint,
                entry.more,
                entry.words,
                entry.card.title(),
                entry.card.section().title(),
            ],
        )
    })
}

/// What a search led to, which its page shows found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    Setting(Key),
    /// One of Keybinds' default shortcuts: its group (`None`, the list's
    /// own shortcut over the groups) and its place in it.
    Shortcut(Option<usize>, usize),
}

impl Found {
    /// The page it's on.
    pub fn section(self) -> Section {
        match self {
            Found::Setting(key) => key.section(),
            Found::Shortcut(..) => Section::Keybinds,
        }
    }
}

/// Something a page has that isn't a setting with a row in the table: an
/// editor, a list, a button. A search finds it and opens its page, on
/// its tab where the page has tabs.
pub struct Place {
    pub section: Section,
    pub label: &'static str,
    pub hint: &'static str,
    pub words: &'static str,
    /// Only there with a Discord account linked, outside the preview.
    pub linked: bool,
    /// The tab of Themes it's on.
    pub tab: Option<Tab>,
}

const fn place(
    section: Section,
    label: &'static str,
    hint: &'static str,
    words: &'static str,
) -> Place {
    Place {
        section,
        label,
        hint,
        words,
        linked: false,
        tab: None,
    }
}

const fn linked(place: Place) -> Place {
    Place {
        linked: true,
        ..place
    }
}

const fn on_tab(place: Place, tab: Tab) -> Place {
    Place {
        tab: Some(tab),
        ..place
    }
}

/// The places, in their pages' order.
pub const PLACES: &[Place] = &[
    linked(place(
        Section::Account,
        "使用者名稱",
        "變更你的 Discord 使用者名稱。",
        "name handle rename",
    )),
    linked(place(
        Section::Account,
        "自訂狀態",
        "你名字下方的文字與表情符號。",
        "emoji away message",
    )),
    place(
        Section::Account,
        "登出",
        "在此裝置登出此帳號。",
        "log out logout switch account",
    ),
    place(
        Section::Profiles,
        "主要個人檔案",
        "你的顯示名稱、代名詞、頭像、橫幅與簡介。",
        "about me nickname picture colour edit",
    ),
    place(
        Section::Profiles,
        "各伺服器個人檔案",
        "為單一伺服器設定名稱、頭像、橫幅與簡介。",
        "nickname guild edit",
    ),
    place(
        Section::ConnectedApps,
        "連結帳號",
        "連結到你 Discord 帳號的帳號，例如 Steam、Spotify 或 GitHub。",
        "link twitch youtube xbox playstation reddit",
    ),
    place(
        Section::ConnectedApps,
        "已授權的應用程式",
        "允許使用你 Discord 帳號的應用程式與機器人。",
        "oauth bot deauthorize permissions",
    ),
    place(
        Section::Keybinds,
        "自訂快捷鍵",
        "在任何應用程式靜音、拒聽或說話。",
        "global hotkey shortcut push to talk push to mute toggle mute toggle deafen vad",
    ),
    on_tab(
        place(
            Section::Themes,
            "已安裝主題",
            "套用、更新或移除你擁有的主題。",
            "uninstall delete",
        ),
        Tab::Installed,
    ),
    on_tab(
        place(
            Section::Themes,
            "主題市集",
            "瀏覽人們製作的主題並安裝。",
            "download get more store",
        ),
        Tab::Marketplace,
    ),
    on_tab(
        place(
            Section::Themes,
            "從 URL 新增主題",
            "從 GitHub 儲存庫安裝主題。",
            "link import",
        ),
        Tab::AddFromUrl,
    ),
    on_tab(
        place(
            Section::Themes,
            "建立主題",
            "用顏色或圖片製作你自己的主題。",
            "custom new editor make",
        ),
        Tab::Create,
    ),
];

/// The places a search for `query` finds, each with its place in
/// [`PLACES`].
pub fn places(query: &str) -> impl Iterator<Item = (usize, &'static Place)> {
    let query = query.to_owned();
    PLACES.iter().enumerate().filter(move |(_, place)| {
        matches(
            &query,
            &[place.label, place.hint, place.words, place.section.title()],
        )
    })
}

/// What puts `key` back to its default, when it has one and isn't at it:
/// the events its own control would send. A device, a key, a file or a
/// choice with no default of its own has none.
pub fn restore(key: Key, layout: &Layout, state: &AppState) -> Vec<Event> {
    let prefs = &layout.prefs;
    let voice = &layout.voice;
    let modules = voice.voice_modules;
    let on = |value: Option<bool>| value.unwrap_or(true);
    let pref = |pref: Pref| vec![Event::Pref(pref)];
    let call = |event: Voice| vec![Event::Voice(event)];
    let look = |event: Look| vec![Event::Theme(event)];
    // A switch that's on unless turned off, and one that's off unless on.
    let back_on = |value: Option<bool>, make: fn(bool) -> Pref| {
        if on(value) {
            Vec::new()
        } else {
            pref(make(true))
        }
    };
    let back_off = |value: bool, make: fn(bool) -> Pref| {
        if value { pref(make(false)) } else { Vec::new() }
    };
    let cosmetics = prefs.cosmetics();
    let stock = yapfast_core::application::Cosmetics::default();
    let cosmetic = |now: bool, stock: bool, which: Cosmetic| {
        if now == stock {
            Vec::new()
        } else {
            look(Look::Profile(which, stock))
        }
    };
    let animated = |kind: AnimationKind| {
        if kind.enabled(prefs) {
            Vec::new()
        } else {
            pref(Pref::AnimateKind(kind, true))
        }
    };
    match key {
        Key::MicrophoneVolume if voice.microphone_volume.unwrap_or(100) != 100 => {
            call(Voice::Volume(true, 100, true))
        }
        Key::SpeakerVolume if voice.speaker_volume.unwrap_or(100) != 100 => {
            call(Voice::Volume(false, 100, true))
        }
        Key::InputMode if voice.input_mode != InputMode::VoiceActivity => {
            call(Voice::InputMode(false))
        }
        Key::InputSensitivity
            if voice
                .input_sensitivity
                .is_some_and(|at| at != DEFAULT_SENSITIVITY as i32) =>
        {
            call(Voice::Sensitivity(
                (DEFAULT_SENSITIVITY as i32 + 80) as u32,
                true,
            ))
        }
        Key::PushToTalkDelay
            if voice
                .push_to_talk_release_delay
                .is_some_and(|delay| delay != DEFAULT_RELEASE_DELAY) =>
        {
            call(Voice::TalkDelay(DEFAULT_RELEASE_DELAY, true))
        }
        Key::UnmuteOnJoin if !on(layout.unmute_on_join) => call(Voice::UnmuteOnJoin(true)),
        Key::NoiseSuppression if voice.noise_suppression != Suppressor::default() => {
            call(Voice::Noise(0))
        }
        Key::NoiseStrength if voice.noise_strength != Strength::default() => {
            call(Voice::Strength(1))
        }
        Key::LevelVoice if !on(voice.level_voice) => call(Voice::LevelVoice(true)),
        Key::RoomEcho if voice.reduce_room_echo => call(Voice::Dereverb(false)),
        Key::GpuEncoding => back_on(voice.gpu_encoding, Pref::GpuEncoding),
        Key::LivePreview => back_off(voice.enhanced_live_preview, Pref::EnhancedLivePreview),
        Key::HideShareCursor => back_off(voice.hide_share_cursor, Pref::HideShareCursor),
        Key::RawMicrophone if modules.raw => call(Voice::RawMicrophone(false)),
        Key::StereoMicrophone if modules.stereo => call(Voice::StereoMicrophone(false)),
        Key::Bitrate if modules.bitrate_kbps != DEFAULT_KBPS => {
            call(Voice::Bitrate(DEFAULT_KBPS - LEAST_KBPS, true))
        }
        Key::ConstantBitrate if modules.constant_bitrate => call(Voice::ConstantBitrate(false)),
        Key::MicrophoneBoost if modules.boost_db != 0.0 => call(Voice::Boost(0, true)),
        Key::PacketPriority if voice.discord_voice_qos => call(Voice::DiscordVoiceQos(false)),
        Key::WindowsEffects if voice.windows_microphone_effects => {
            call(Voice::WindowsEffects(false))
        }
        Key::SoundVolume if voice.sound_volume.unwrap_or(100) != 100 => {
            pref(Pref::SoundVolume(100, true))
        }
        Key::AdjustEachSound => back_off(voice.adjust_each_sound, Pref::AdjustEach),
        Key::LinkPreviews => back_on(prefs.link_previews, Pref::LinkPreviews),
        Key::CompactAvatars => back_off(prefs.display_compact_avatars, Pref::CompactAvatars),
        Key::CollapseLong => back_off(layout.collapse_long, Pref::CollapseLong),
        Key::BoostGems => back_on(prefs.boost_gems, Pref::BoostGems),
        Key::ShareTyping => back_on(prefs.share_typing, Pref::ShareTyping),
        Key::ReplyPing => back_on(prefs.reply_ping, Pref::ReplyPing),
        Key::StripTracking => back_on(prefs.strip_tracking, Pref::StripTracking),
        Key::VideoBackground => back_on(prefs.video_background, Pref::VideoBackground),
        Key::BgMusic => back_off(prefs.bg_music, Pref::BgMusic),
        Key::BgMusicVolume if prefs.bg_music_volume.unwrap_or(30) != 30 => {
            pref(Pref::BgMusicVolume(30, true))
        }
        Key::PerfPreset if prefs.perf_preset.unwrap_or_default() != yapfast_core::perf::Preset::Balanced => {
            pref(Pref::PerfPreset(yapfast_core::perf::Preset::Balanced))
        }
        Key::FakeNitro => back_off(prefs.fake_nitro.unwrap_or(false), Pref::FakeNitro),
        Key::FakeNitroEmoji => {
            back_on(prefs.fake_nitro_emoji, Pref::FakeNitroEmoji)
        }
        Key::FakeNitroStickers => {
            back_on(prefs.fake_nitro_stickers, Pref::FakeNitroStickers)
        }
        Key::PeekChannels => back_off(layout.peek_channels, Pref::PeekChannels),
        Key::ReactionDigits => back_off(layout.reaction_digits, Pref::ReactionDigits),
        Key::DmSearchSwitcher => back_off(layout.dm_search_switcher, Pref::DmSearchSwitcher),
        Key::Notifications => back_on(prefs.notifications, Pref::Notifications),
        Key::NotificationText => back_on(prefs.notification_text, Pref::NotificationText),
        Key::FlashTaskbar => back_on(prefs.flash_taskbar, Pref::FlashTaskbar),
        Key::TimeFormat if prefs.twelve_hour_clock.is_some() => pref(Pref::TimeFormat(None)),
        Key::ClockSeconds => back_off(prefs.clock_seconds, Pref::Seconds),
        Key::TextSize if prefs.text_px() != DEFAULT_TEXT_SIZE => vec![
            Event::Pref(Pref::TextPx(DEFAULT_TEXT_SIZE)),
            Event::Pref(Pref::KeepTextPx),
        ],
        Key::ScrollSpeed if prefs.scroll_speed() != 100 => SCROLL_SPEEDS
            .iter()
            .position(|&speed| speed == 100)
            .map(|index| Event::Pref(Pref::ScrollSpeed(index)))
            .into_iter()
            .collect(),
        // Default sets the spacing back to the display's own, as Discord's
        // client does.
        Key::ChatDisplay => back_off(prefs.message_display_compact, Pref::CompactDisplay),
        Key::GroupSpacing if prefs.group_spacing().is_some() => pref(Pref::GroupSpacing(None)),
        Key::ReducedMotion => back_off(layout.reduce_motion, Pref::ReducedMotion),
        Key::SyncReducedMotion => back_off(layout.sync_reduced_motion, Pref::SyncReducedMotion),
        Key::Animations if prefs.animate != Animate::default() => pref(Pref::Animate(0)),
        Key::AnimateGifs => animated(AnimationKind::Gif),
        Key::AnimateStickers => animated(AnimationKind::Sticker),
        Key::AnimateEmoji => animated(AnimationKind::Emoji),
        Key::AnimateOther => animated(AnimationKind::Other),
        Key::ReadableText if layout.readable_text => look(Look::ReadableText(false)),
        Key::TextGlow if !on(prefs.text_glow) => look(Look::TextGlow(true)),
        Key::Submenus if crate::menus::folds(layout) => pref(Pref::SubmenusBeside(true)),
        Key::SubmenusSlide => back_on(layout.submenus_slide, Pref::SubmenusSlide),
        Key::DockPeople if layout.dock_people => call(Voice::DockPeople(false)),
        Key::BoostGoal => back_on(prefs.boost_goal, Pref::BoostGoal),
        Key::PlainFolderIcons => back_off(prefs.plain_folder_icons, Pref::PlainFolderIcons),
        Key::ActivityCards if state.activity_cards_hidden => {
            look(Look::Profile(Cosmetic::MemberActivity, true))
        }
        Key::ProfileEffects => cosmetic(cosmetics.effects, stock.effects, Cosmetic::Effects),
        Key::Decorations => cosmetic(
            cosmetics.decorations,
            stock.decorations,
            Cosmetic::Decorations,
        ),
        Key::Nameplates => cosmetic(on(prefs.nameplates), true, Cosmetic::Nameplates),
        Key::MovingCosmetics => cosmetic(cosmetics.moving, stock.moving, Cosmetic::Moving),
        Key::NameStyles => cosmetic(
            cosmetics.name_styles,
            stock.name_styles,
            Cosmetic::NameStyles,
        ),
        Key::NameColours => cosmetic(
            cosmetics.name_colours,
            stock.name_colours,
            Cosmetic::NameColours,
        ),
        Key::ServerTags => cosmetic(
            cosmetics.server_tags,
            stock.server_tags,
            Cosmetic::ServerTags,
        ),
        Key::ProfileFrames => cosmetic(cosmetics.frames, stock.frames, Cosmetic::Frames),
        Key::Badges => cosmetic(cosmetics.badges, stock.badges, Cosmetic::Badges),
        Key::ProfileBackgrounds => {
            cosmetic(cosmetics.background, stock.background, Cosmetic::Background)
        }
        Key::CardConnections if prefs.card_connections => look(Look::CardConnections(false)),
        // The applied theme's own settings are kept per theme: no one
        // default to go back to.
        Key::ThemePerformance if layout.theme_performance != Performance::default() => {
            look(Look::Performance(Performance::default().index()))
        }
        Key::ThemeReduceMotion => back_off(layout.reduce_motion, Pref::ReducedMotion),
        Key::ThemeTransitions if layout.theme_transitions => look(Look::ThemeTransitions(false)),
        Key::DiscordBar => back_on(layout.discord_bar, Pref::DiscordBar),
        Key::CloseToTray => back_on(prefs.close_to_tray, Pref::CloseToTray),
        Key::MultipleWindows => back_off(prefs.multiple_windows, Pref::MultipleWindows),
        Key::DeveloperMode => back_off(layout.developer_mode, Pref::DeveloperMode),
        Key::HiddenChannels => back_off(prefs.show_hidden_channels, Pref::ShowHiddenChannels),
        Key::SyncReads => back_on(prefs.sync_discord_reads, Pref::SyncReads),
        Key::ShowIdle => back_on(prefs.show_idle, Pref::ShowIdle),
        Key::HideBlocked => back_off(layout.hide_blocked, Pref::HideBlocked),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_setting_is_at_its_own_place_in_the_table() {
        for (place, entry) in CATALOG.iter().enumerate() {
            assert_eq!(entry.key as usize, place, "{:?}", entry.key);
            assert!(!entry.label.is_empty(), "{:?}", entry.key);
        }
    }

    /// Every key the core tags has a setting that carries its tag.
    #[test]
    fn every_tagged_setting_has_its_tag() {
        for tag in &yapfast_core::new_tags::NEW {
            assert!(
                CATALOG.iter().any(|entry| entry.key.tag() == Some(tag.key)),
                "{}",
                tag.key
            );
        }
    }

    #[test]
    fn a_search_finds_settings_by_their_words_card_and_page() {
        let labels = |query: &str| -> Vec<&str> { found(query).map(|entry| entry.label).collect() };
        assert_eq!(labels("room echo"), ["Take out your room's echo"]);
        assert!(labels("ptt").contains(&"Push to talk keybind"));
        assert!(labels("noise").contains(&"Noise suppression strength"));
        // A card's title finds its settings, and so does a page's.
        assert!(labels("soundboard").contains(&"Entrance sound"));
        assert!(labels("accessibility").contains(&"Scroll speed"));
        assert!(labels("  ").is_empty());
        assert!(labels("no such setting").is_empty());
    }

    #[test]
    fn a_hint_fits_on_a_line_or_two() {
        for entry in CATALOG {
            assert!(
                entry.hint.len() <= 100,
                "{:?}'s hint is {} long; put the rest behind its info button",
                entry.key,
                entry.hint.len()
            );
        }
    }

    #[test]
    fn a_setting_at_its_default_has_nothing_to_put_back() {
        let layout = Layout::default();
        let state = AppState::default();
        for entry in CATALOG {
            assert!(
                restore(entry.key, &layout, &state).is_empty(),
                "{:?}",
                entry.key
            );
        }
    }
}
