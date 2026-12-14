<p align="center">
  <img src="assets/icons/app/icon.svg" width="96" height="96" alt="">
</p>

<h1 align="center">Yapfast</h1>

<p align="center">
  <a href="https://github.com/yapfast/yapfast/releases/latest"><img src="https://img.shields.io/github/v/release/yapfast/yapfast?label=beta&color=f0b232" alt="最新版本，beta 版"></a>
  <a href="#開始使用"><img src="https://img.shields.io/badge/Windows%20%7C%20Linux-0078D4" alt="Windows 與 Linux"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/yapfast/yapfast?color=blue" alt="授權：GPL 3.0"></a>
  <a href="https://yapfast.com/discord-invite"><img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="加入 Yapfast Discord 伺服器"></a>
  <a href="https://github.com/sponsors/yapfast"><img src="https://img.shields.io/badge/Sponsor-db61a2?logo=githubsponsors&logoColor=white" alt="在 GitHub 上贊助 Yapfast"></a>
</p>

<p align="center">
  <b>一款不用網頁瀏覽器的 Discord 客戶端。</b><br>
  閒置時約佔 30 MB 記憶體，Discord 官方 App 則要 720 MB（<a href="#與-discord-的實測比較">以 Vesktop 測量</a>）。
</p>

<p align="center">
  用 Rust 寫的原生 App · 語音、視訊與螢幕分享
</p>

<p align="center">
  <a href="#windows-10-和-11"><b>下載 Windows 版</b></a>
  &nbsp;·&nbsp;
  <a href="#linux"><b>下載 Linux 版</b></a>
  &nbsp;·&nbsp;
  <a href="https://yapfast.com">yapfast.com</a>
</p>

<p align="center">
  <img src="assets/images/yapfast.png" alt="Yapfast 顯示一個群組私訊，左邊是伺服器列表，中間是對話，右邊是成員列表"><br>
  <sub>假 Discord 伺服器上的測試帳號。裡面沒有人說過這些話，也沒有人為 Yapfast 背書（可惜了）。</sub>
</p>

## 為什麼做這個？

Discord 的桌面 App 根本就是一整個 Chromium 在跑 Discord 的網站，什麼都不做就佔著約 720 MB 記憶體（很扯對吧？！？）。我被煩到乾脆自己用 Rust 寫一個。

Yapfast 做同樣的事（什麼都不做）只要約 30 MB。裡面和周邊完全沒有瀏覽器引擎：它自己跟 Discord 的 API 溝通，用 [iced](https://iced.rs) 畫自己的視窗，就像遊戲一樣。你的伺服器、私訊、好友、語音和 GIF 都在，如果你熟悉 Discord，你已經知道每個東西在哪裡。

它開啟也超快。我計時過，從點圖示到讀到訊息：Discord 在我的 Windows 電腦上要 8 秒，Yapfast 只要 0.22 秒，因為它會先顯示上次存下來的訊息，邊讀邊補上新的。

## 與 Discord 的實測比較

<table>
  <tr><th></th><th>Vesktop 記憶體</th><th>Yapfast 記憶體</th><th>Vesktop CPU</th><th>Yapfast CPU</th></tr>
  <tr><td>閒置</td><td>724 MB</td><td>30 MB (−96%)</td><td>0.11%</td><td>0.015% (−86%)</td></tr>
  <tr><td>圖片很多的頻道</td><td>706 MB</td><td>41 MB (−94%)</td><td>0.17%</td><td>0.008% (−95%)</td></tr>
  <tr><td>通話中</td><td>888 MB</td><td>44 MB (−95%)</td><td>0.46%</td><td>0.33% (−28%)</td></tr>
  <tr><td>分享螢幕¹</td><td>1,013 MB</td><td>113 MB (−89%)</td><td>2.15%</td><td>1.1% (−48%)</td></tr>
  <tr><th></th><th colspan="2">Discord</th><th colspan="2">Yapfast</th></tr>
  <tr><td>開啟 App²</td><td colspan="2" align="center">8 s</td><td colspan="2" align="center">0.22 s（快 36 倍）</td></tr>
</table>

<details>
<summary><b>關於這些數字</b></summary>

<br>

Vesktop 基本上就是 Discord 自己的 App：同一個 Discord 網頁 App、同一個 Electron，上面再加 Vencord。所以它的數字可以代表 Discord 的。CPU 以整個處理器為 100% 計算。

¹ 通話中分享 1920×1080 螢幕、每秒 30 幀。Yapfast 在顯示卡有編碼器時用顯示卡編碼，這裡是 NVIDIA RTX 3090 送 H264。改用處理器以 x264 編碼則要 2.5%，比 Vesktop 多一點。

² 從點圖示到讀到訊息，對手是 Discord 自己的 App 而不是 Vesktop，在我的 Windows 電腦上計時。Yapfast 會先顯示上次存下來的訊息，邊讀邊補上新的。

記憶體與 CPU 於 2026 年 10 月 25 日測量，螢幕分享於 10 月 27 日，全部在同一台電腦上。機器規格、「記憶體」怎麼算、每個情境怎麼跑，都在[測量文件](docs/measurements/README.md)裡。你的數字會依你有多少伺服器和私訊而不同。

</details>

## 功能

### 我的最愛

Discord 存好的我的最愛會出現在伺服器欄星號後面，分類和順序都照舊。右鍵點頻道、私訊或群組私訊即可加入或移除；變更會同步到同一個 Discord 帳號的清單。見[我的最愛](docs/discord/favorites.md)。

### GIF 選擇器

我最喜歡的部分 :p 你的我的最愛以 40 KB 的片段存在硬碟上，所以一打開就在，不用再尷尬地等那張神 GIF 載入。

<img src="assets/images/features/gif-picker.webp" alt="GIF 選擇器在 #general 上方打開我的最愛，其中一張被傳到頻道。">

### 語音、鏡頭與 Go Live

語音頻道與私訊通話，有靜音、拒聽、每個人各自的音量、噪音抑制、回音消除，還有可調整的語音門檻，或在任何 App 裡按住任意按鍵或組合鍵的按鍵說話。快捷鍵也能在任何 App 裡靜音、拒聽或按住靜音（[快捷鍵](docs/keybinds.md)）。Go Live、看別人的直播，想看幾個就看幾個、打開你的鏡頭、播放音效板。你讀其他頻道時通話會繼續，忙碌的語音頻道會顯示通話已經持續多久，把游標指向 Discord 語音頻道會顯示誰在裡面、誰在直播、誰的鏡頭開著。

不過噪音抑制可以再更好。知道有做得更好的開源方案嗎？拜託告訴我。

<img src="assets/images/features/voice.webp" alt="一個七人的語音頻道，其中兩人開著鏡頭。一個人的直播放大顯示，然後格狀畫面回來。">

### 論壇與投票

以卡片瀏覽論壇貼文，含標籤、第一則訊息、熱門反應和縮圖；搜尋、發文，並在論壇旁邊閱讀。在投票中投票、看票數進來、建立自己的投票並提早結束。

<img src="assets/images/features/forum.webp" alt="一個求助論壇的貼文以卡片呈現；其中一篇在列表旁打開並顯示回覆，然後關閉。">

<p align="center">
  <img src="assets/images/features/poll.webp" width="640" alt="一個電影之夜投票：選了一個答案並投票，結果填了進去。">
</p>

### 主題

共二十一個，包括 Catppuccin、Solarized 和 Tokyo Night，還有 Bonfire，也就是 Discord 自己的配色。**設定 → 主題**可以從[主題目錄](https://github.com/yapfast/themes)或 GitHub 連結安裝更多，或在主題編輯器裡做自己的，邊輸入每個顏色邊看視窗變化。

<img src="assets/images/features/themes.webp" alt="同一個頻道依序套用十個內建主題。">

### 個人檔案上的遊戲

你正在玩的遊戲，會從 Linux、Windows 和 macOS 上執行中的程式找到，包括 Steam 和 Wine 的；Linux 與 Windows 上還有遊戲送出的 Rich Presence，含詳細資訊、經過時間、圖片和按鈕。

**設定 → 遊戲活動**可以像 Discord 自己的設定一樣開啟或關閉分享、為 Yapfast 不認識的遊戲命名，並列出永遠不顯示為遊戲的程式。見[遊戲偵測](docs/discord/people.md#game-detection)與 [Rich Presence](docs/discord/people.md#rich-presence)。

你連結的 Spotify 帳號播放的內容，只開 Yapfast 就會顯示為「正在聆聽 Spotify」，任何播放器都可以，依 Discord 自己的「將 Spotify 顯示為你的狀態」設定。見 [Spotify](docs/discord/people.md#listening-to-spotify)。

**設定 → 已連結的 App**會列出連結到你帳號的帳號、透過瀏覽器連結更多、在個人檔案或狀態上顯示，並列出你授權過的 App，讓你看每個 App 能做什麼或取消授權。見[已連結的 App](docs/discord/people.md#connected-apps)。

<p align="center">
  <img src="assets/images/features/playing.webp" width="260" alt="一張寫著正在玩 Deadlock 的個人檔案卡，含遊戲圖示。">
</p>

### 管理伺服器

伺服器設定含身分組、表情符號、貼圖、封鎖、稽核記錄，以及你的身分組允許你使用的其他頁面，還有含權限的頻道設定。建立與編輯頻道和類別、邀請別人、發放身分組、改暱稱、禁言、踢出與封鎖。在語音裡可以伺服器靜音、拒聽，並從選單或拖曳把人移到另一個頻道。編輯你的伺服器個人檔案，以及離開伺服器。用邀請加入伺服器，從你伺服器下方的 + 或聊天中的連結：目前邀請會在瀏覽器的 Discord 中打開，你加入後 Yapfast 就接手，含伺服器的新手引導與規則。從排程活動的連結打開它，把自己標記為有興趣。資料夾的呈現方式和 Discord 一樣。

<p align="center">
  <img src="assets/images/features/server-settings.webp" width="640" alt="身分組顯示頁面上的伺服器設定：名稱、選好的金色與圖示。">
</p>

### 其他所有功能

- **伺服器、頻道、私訊與群組私訊**，全部即時更新，含成員列表。從選單釘選、靜音或關閉私訊，離開群組私訊，接受或忽略訊息請求。
- **訊息**可以傳送、回覆、編輯、反應、釘選、轉傳、標記為未讀、複製連結與附加檔案，支援 Markdown、嵌入、自訂表情符號、貼圖與暴雷遮罩。語音訊息可以播放，含速度與音量。機器人的按鈕、下拉選單與表單也能用，包括單選按鈕、核取方塊與檔案上傳；App 的斜線指令也可以：輸入 `/`、挑一個並填寫選項，含檔案與自動完成；App 的回應會顯示是誰用了哪個指令。App 的訊息與使用者指令在訊息或個人的選單中的 App 底下。Discord 自己指向伺服器、頻道、訊息與個人檔案的連結會在 Yapfast 中打開，包括桌面交給它的連結。
- **討論串**：從訊息建立、瀏覽頻道的討論串、加入或離開，並在頻道旁邊閱讀。
- **搜尋**整個伺服器，使用 Discord 的篩選器，並瀏覽頻道的釘選訊息。
- **個人檔案**照 Discord 的畫法呈現：徽章、伺服器標籤、頭像裝飾、名牌、名稱樣式、個人檔案特效與框、別人在做什麼含 Rich Presence 按鈕，以及完整個人檔案的 Board、願望清單與近期活動。編輯個人檔案可以改你自己的主題、名稱樣式與伺服器標籤。
- **好友**：請求、用使用者名稱加入、暱稱、備註、個人檔案卡、你的狀態與自訂狀態（含自訂表情符號）。從選單封鎖與忽略別人，從個人檔案封鎖與解除封鎖，隱藏被封鎖的人寫的內容，並在設定中的清單解除封鎖。Active Now 位於好友列表旁邊。
- **多個帳號**：想連結幾個就連結幾個，從帳號卡切換，或在對話框中管理，就像 Discord 自己的 App 一樣。
- **通知**遵循你的 Discord 設定，頻道、類別與伺服器的靜音，以及未讀標記。收件匣列出未讀頻道與你近期的提及，以 ping 篩選，點了就跳到訊息。
- **柔和音效**，加入、離開、靜音與訊息都有，共六組。

### 還沒有的功能

- 活動（Activities）。
- 建立與變更伺服器資料夾。
- 驗證碼，算是吧。如果 Discord 在你連結或加入伺服器時要求驗證碼，Yapfast 會在瀏覽器中打開它，但我還沒在真正的 Discord 上遇過，所以誰知道呢..

在此之前，這些就用瀏覽器版 Discord 吧；它全都有，而且你反正有瀏覽器開著。[Discord 計畫](docs/discord/README.md)有其餘項目，依我處理的順序排列。

這是 beta 版，也是我每天用來上 Discord 的工具，所以它最好能用。還是有粗糙的地方；遇到時[開一個 issue](https://github.com/yapfast/yapfast/issues)，我會修，或來 [Yapfast Discord 伺服器](https://yapfast.com/discord-invite)跟我說。

### 不適合你？

- [Vesktop](https://vesktop.dev)，如果你想要原汁原味的 Vencord 插件組。Yapfast 的插件是它自己的：從 git URL 安裝的 WebAssembly 模組，每個都有你在安裝時同意的權限清單。見[插件](docs/plugins/README.md)。
- [Ripcord](https://cancel.fm/ripcord/)，如果你想要更樸素的。它也是原生的，但不開源，而且還能順便用 Slack。

## Discord 會封鎖我嗎？

> [!WARNING]
> 大概不會，但我不能保證。第三方客戶端，包括 Yapfast，都違反 Discord 的服務條款。實務上 Discord 很少因為使用第三方客戶端而封鎖任何人；被封鎖的帳號幾乎都是在洗版或跑自動化。Yapfast 只做你點的操作，並遵守與 Discord 自己的 App 相同的限制。
>
> 如果失去帳號會是災難，就不要用任何第三方客戶端，這個或其他都一樣。也不要在管理員可能會因此封鎖你的伺服器裡貼它的截圖。Yapfast 在顯示登入碼之前會再把這些都告訴你一次。

## 你的訊息去哪裡

直接從你的電腦到 Discord，或到你的 Matrix 伺服器。我沒有營運 Yapfast 伺服器，所以中間沒有任何東西能留副本（我得付伺服器錢就為了偷看你的私訊，謝謝不用 :D）。

- 你用 Discord 手機 App 掃 QR Code 連結帳號，所以 Yapfast 永遠看不到你的密碼。
- 登入權杖留在你系統的憑證儲存區，而且只會送到 Discord。取消連結會刪除它，並登出 QR Code 建立的工作階段。貼上的權杖的工作階段會留著，因為那是你複製它的那個 App。
- 它不傳送分析或當機報告。只有你在**設定 → 關於**開啟**檢查更新**時，它才會查看更新，向 GitHub 發一個不包含你任何資訊的請求。
- 圖片與 GIF 從它們託管的地方載入，例如 Discord 或 Tenor。

不想只聽我說？合理，程式碼全都在這裡。

## 開始使用

### Windows 10 和 11

1. 從[最新版本](https://github.com/yapfast/yapfast/releases/latest)下載 `Yapfast-…-windows-x64-setup.exe`。
2. 執行它。它只為你安裝，不會跳管理員提示。安裝程式還沒簽名，所以 SmartScreen 可能會緊張：選**其他資訊**，然後選**仍要執行**。
3. Yapfast 會顯示 QR Code。在手機上打開 Discord，前往**設定 → 掃描 QR Code**，把相機對準它。

想跳過安裝程式？版本中也有可攜式 ZIP：解壓縮後雙擊 `yapfast.exe`。在 ARM64 電腦上，例如 Snapdragon 筆電，ARM64 的可攜式 ZIP 目前在 nightly 建置中；正式版本只有 x64。

Yapfast 會隨 Windows 啟動並在系統匣等待，所以訊息與通話還是找得到你。在安裝程式中取消勾選，或之後在**設定 → 進階**關閉。

### Linux

它在 X11 與 Wayland 上都跑得很好，螢幕分享也是（這裡用 Hyprland）。每個版本都有兩個套件，在[最新版本](https://github.com/yapfast/yapfast/releases/latest)中：

- **AppImage**，`Yapfast-…-x86_64.AppImage`，適用於 glibc 2.39 或更新的任何發行版，例如 Ubuntu 24.04、Fedora 40 或 Debian 13。把它設為可執行（`chmod +x`，或在屬性中選「允許執行」）然後執行。它會把自己加入你的 App 選單，並使用你自己的顯示卡驅動程式，Mesa 或 NVIDIA。aarch64 AppImage（給 ARM64）目前在 nightly 建置中。
- **Arch 套件**，`yapfast-…-x86_64.pkg.tar.zst`。用 `sudo pacman -U` 加上檔案或其連結安裝。想自己建置？[PKGBUILD](packaging/arch/PKGBUILD) 會從原始碼建置該版本的標籤。

然後像 Windows 一樣用 QR Code 連結你的帳號。

<details>
<summary><b>使用 Nix</b></summary>

<br>

只要一個指令（應該啦 :D），你就能在啟動器中得到與正式版本相同的純 Discord App：

```sh
nix profile add github:yapfast/yapfast#yapfast
```

它會從原始碼編譯，所以給它幾分鐘。glibc 較舊又沒有 Nix？那就[自己建置](#自己建置)。

</details>

### 更新

在**設定 → 關於**開啟**檢查更新**，Yapfast 會在新版本推出時告訴你。Windows 安裝程式的那份與 AppImage 之後可以用**更新並重新啟動**自我更新；它們只安裝以 Yapfast 金鑰簽名的版本。可攜式 ZIP 與 Arch 套件請用你安裝它們的方式更新。

### macOS

還沒有，抱歉 :( 我很想做，但我沒有 Apple 機器可以測試。

<details>
<summary><b>Nightly 建置</b></summary>

<br>

想用 `main` 上現在的版本，不想等正式版或自己建置？每隔一段時間我會推出純 Discord App 的 nightly 建置。它們在[版本頁面](https://github.com/yapfast/yapfast/releases)上，標記為 **Pre-release**，最新的在最前面，每個都附變更清單：

- **Windows：**安裝程式，或 x64／ARM64 的可攜式 ZIP。解壓縮 ZIP 後雙擊 `yapfast.exe`。
- **Linux：**x86_64 或 aarch64 的 AppImage。`chmod +x` 後執行。
- **Arch Linux：**`.pkg.tar.zst`。用 `sudo pacman -U` 加上檔案或其連結安裝。

它們在正式版本之間未經測試，所以要有偶爾粗糙的心理準備。

</details>

## 其他問題

<details>
<summary><b>Matrix 呢？</b></summary>

<br>

Yapfast 一開始是 [Matrix](https://matrix.org) 客戶端，而 Matrix 仍然可用：加密房間、以 Spaces 作為伺服器、透過 MatrixRTC 的語音頻道，與 Discord 在同一個視窗中。正式版本目前只有 Discord，所以[自己建置](#自己建置)才能兩者都有。

之後我也想把 Telegram、Signal、WhatsApp、Instagram 與 Messenger 放進去。不知道何時，但希望總有一天 :p

</details>

<details>
<summary><b>為什麼不用 Tauri？</b></summary>

<br>

Tauri App 也跑網站；只是借用你系統的 web view，而不是自己帶 Chromium。瀏覽器正是我想拿掉的東西，所以絕對不要。

</details>

<details>
<summary><b>為什麼用處理器繪圖？</b></summary>

<br>

它已經能餵飽 180 Hz 螢幕，而且用更少記憶體。也有 GPU 渲染器，在設定中的**使用 GPU 渲染**後面，如果你比較想用那個。

</details>

<details>
<summary><b>我可以用我的 Vencord 插件嗎？</b></summary>

<br>

不行。它們需要 JavaScript 執行環境，而 Yapfast 的內部與它們預期的完全不同。Yapfast 自己的插件是從 git URL 安裝的 WebAssembly 模組，有小型 JSON API 與安裝時顯示的權限清單；見[插件](docs/plugins/README.md)。開源的 Vencord 插件可以移植成一個。

</details>

<details>
<summary><b>它與 Serein 有什麼不同？</b></summary>

<br>

Serein 用 wgpu 繪圖，在你打開任何頻道之前就用更多記憶體。Yapfast 用 iced 繪圖，預設在處理器上（輕很多）或你要求時用 GPU。它也有 Matrix（目前需從原始碼）、在 RNNoise 之上的 DeepFilterNet 噪音抑制、語音門檻，以及快取的 GIF 選擇器。它還缺一些東西，例如活動與建立伺服器資料夾。

</details>

<details>
<summary><b>你用 AI 寫的嗎？</b></summary>

<br>

是啊。Opus 5.5 寫了大部分程式碼，6.1 Sol 與 6 Astra 做了對抗式審查並幫忙處理最棘手的 bug（網路協定混 VP8 對業餘專案來說有點太過了 :D）。不過不是一個提示就完成。我每天用它用了好幾週，用 perf 做效能分析、讀程式碼，並把 UX 彎成我的肌肉記憶，讓切換過來盡量不痛。

</details>

## 自己建置

在 Windows 上，直接用 Cargo 開發、建置與測試。依[原生前置需求](docs/building.md#windows)所述安裝含 C++ 與 Windows SDK 的 Visual Studio Build Tools、LLVM/Clang（包括 `clang-cl` 與 `libclang`）和 NASM，然後在 Developer PowerShell for VS 中從專案資料夾執行：

```powershell
cargo build --locked --profile fast
cargo run --locked --profile fast -- --preview
cargo test --locked --profile fast --workspace
```

在 Linux 上，使用釘選的 [Nix](https://nixos.org) 環境，它會帶來正確的 Rust、Clang 與原生函式庫。從專案資料夾：

```sh
# 不用帳號試用 UI
nix develop path:./nix --command cargo run --locked --profile fast -- --preview

# 真正執行：只有 Discord，像正式版本一樣
nix develop path:./nix --command cargo run --locked --profile fast

# 連 Matrix 一起
nix develop path:./nix --command cargo run --locked --profile fast --features matrix

# Windows 安裝程式與 ZIP，從 Linux 交叉建置，到 target/dist
nix develop path:./nix#windows --command scripts/build-windows
# ARM64 ZIP，同樣方式
nix develop path:./nix#windows-arm64 --command scripts/build-windows

# 格式化、lint 與測試全部
scripts/check --fast
```

Windows 指令使用 `rust-toolchain.toml` 中釘選的 Rust 版本。完整檢查（每個系統）與對假 Discord 伺服器執行的方式，見[貢獻指南](CONTRIBUTING.md#build-and-test)。

### 不用 Nix

在 Linux 上，`cargo run --locked` 不用 Nix 也能跑，搭配 rustup（它會從 `rust-toolchain.toml` 安裝 Rust 1.100.1），以及 Arch 套件建置用的工具與函式庫，在 `packaging/arch/PKGBUILD` 中。Cargo 會下載 Nix shell 釘選的同一個 libwebrtc 壓縮檔。

| 讀這個 | 用途 |
| --- | --- |
| [貢獻指南](CONTRIBUTING.md) | 規劃變更、準備 pull request 與回報檢查 |
| [程式碼風格](docs/code-style.md) | Rust 設計原則與格式化工具 |
| [開發](docs/development.md) | 日常工作：預覽、本機 Matrix 與 LiveKit 伺服器、語音測試 |
| [架構](docs/architecture.md) | `yapfast-core` 與視窗如何配合 |
| [建置](docs/building.md) | 工具鏈、Cargo 功能、檢查、發布 |
| [Discord](docs/discord/README.md) | 已完成什麼、下一步是什麼，以及測試用的假伺服器 |
| [語音](docs/voice.md) | 通話、裝置與音訊處理 |
| [Windows](docs/windows-beta.md) | 打包、安裝程式與 Windows 檢查 |
| [測量](docs/measurements/README.md) | 記憶體與 CPU 如何測量 |

## 授權

Yapfast 是依 [GNU General Public License](LICENSE) 第 3 版或更新版本授權的自由軟體。含 Matrix 的建置也包括 AGPL 授權的 MatrixRTC 函式庫。每個版本都附其相依套件自己的授權。拿去吧，我根本不在乎，baka。

## 感謝

Yapfast 以 Discord 自己的 App 的方式與 Discord 溝通，如 [Discord Userdoccers](https://docs.discord.food) 所記錄，這是記錄 Discord API 使用者面的社群努力。感謝所有撰寫它的人 <3

它站在 [iced](https://iced.rs)、[LiveKit](https://livekit.io) 與 WebRTC、[matrix-rust-sdk](https://github.com/matrix-org/matrix-rust-sdk) 和 [DeepFilterNet](https://github.com/Rikorose/DeepFilterNet) 之上。我對 iced 的修補在 [`vendor/`](vendor) 中，與其餘程式碼一起。

<sub>Yapfast 與 Discord Inc. 無隸屬關係，也未獲其背書。Discord 是 Discord Inc. 的商標。</sub>
