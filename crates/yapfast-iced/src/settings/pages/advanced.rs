//! Advanced: the GPU for drawing, the network for blocked places (folded
//! until opened), Developer Mode, Discord links, and the log.

use iced::{
    Element,
    widget::{column, text},
};

use super::{Pref, pref};
use crate::settings::{Card, Drop, Event, Key, Page};
use crate::{
    app::Message,
    controls::{Kind, action, slider},
    form,
    pictures::Icon,
};

impl<'a> Page<'a> {
    pub(in crate::settings) fn advanced_page(self) -> Element<'a, Message> {
        let look = self.cx.look;
        let prefs = &self.cx.layout.prefs;
        let mut render = self.switch(
            Key::GpuRendering,
            prefs.gpu_rendering,
            Some(pref(Pref::GpuRendering(!prefs.gpu_rendering))),
        );
        if let Some(restart) = self.restart_row() {
            render = render.below(restart);
        }
        let preset = prefs.perf_preset.unwrap_or_default();
        let preset_row = self
            .row(Key::PerfPreset)
            .end(self.end_dropdown(
                Drop::PerfPreset,
                &["效能優先", "平衡", "品質優先"],
                preset.index(),
                |index| {
                    pref(Pref::PerfPreset(
                        yapfast_core::perf::Preset::from_index(index),
                    ))
                },
            ))
            .below(text(match preset {
                yapfast_core::perf::Preset::Performance => {
                    "極致省記憶體：快取與保留大幅縮減、頭像與背景較小，切到其他程式會釋放記憶體；圖片較常重載、畫面較軟。"
                }
                yapfast_core::perf::Preset::Balanced => {
                    "目前的數值：記憶體與順暢度取中間。"
                }
                yapfast_core::perf::Preset::Quality => {
                    "快取與保留放寬，捲動切換較順、背景較清晰；記憶體較高。"
                }
            }).size(13).color(look.theme.muted));
        let performance = self
            .card(Card::Performance)
            .push(preset_row.view(look))
            .push(render.view(look));
        form::sections(
            performance
                .view(look)
                .into_iter()
                .chain(self.network_card())
                .chain(self.developer_card()),
        )
    }

    /// Developer Mode, Discord's links where the desktop can hand them
    /// over, and how much the log takes.
    fn developer_card(self) -> Option<Element<'a, Message>> {
        let look = self.cx.look;
        let mut card = self.card(Card::Developer).push(self.flip(
            Key::DeveloperMode,
            self.cx.layout.developer_mode,
            Pref::DeveloperMode,
        ));
        if let Some(links) = self.s.platform.discord_links {
            card = card.push(self.flip(Key::DiscordLinks, links, Pref::DiscordLinks));
        }
        card.view(look)
    }

    /// Network: for places where Discord is blocked or slowed. Packets
    /// sent before a call connects, as Discord Drover sends them, and a
    /// proxy for Discord's connections; the card says first that it's off
    /// Discord's own path, and stays folded until opened.
    fn network_card(self) -> Option<Element<'a, Message>> {
        use super::Net;
        use yapfast_core::yapfast_discord::net::MOST_DELAY;
        let look = self.cx.look;
        let theme = look.theme;
        let card = self.card(Card::Network);
        if !self.unfolded(Card::Network) {
            return card.view(look);
        }
        let network = &self.cx.layout.network;
        let net = |change: Net| pref(Pref::Network(change));
        let mut prime = self.switch(
            Key::VoicePrime,
            network.voice_prime,
            Some(net(Net::Prime(!network.voice_prime))),
        );
        if network.voice_prime {
            let most = MOST_DELAY.as_millis() as u32;
            let mut fields = column![
                text("以十六進位表示的封包，以逗號分隔")
                    .size(14)
                    .color(theme.text),
                form::field(
                    theme,
                    "settings-network-packets",
                    yapfast_core::yapfast_discord::net::DROVER_PACKETS,
                    network.packets_text(),
                )
                .on_input(move |text| net(Net::Packets(text))),
                text("你自己的封包，以十六進位表示，會優先送出（選填）")
                    .size(14)
                    .color(theme.text),
                form::field(
                    theme,
                    "settings-network-extra",
                    "空白：無",
                    &network.prime_extra,
                )
                .on_input(move |text| net(Net::Extra(text))),
                slider(
                    "連線前等待",
                    network.delay_ms(),
                    most,
                    move |ms| net(Net::Delay(ms)),
                )
                .step(10)
                // Milliseconds: no 100% to mark or snap to.
                .mark(false)
                .shown(format!("{} ms", network.delay_ms()))
                .view(theme),
            ]
            .spacing(8);
            if let Err(error) = network.prime() {
                fields = fields.push(form::error(theme, error));
            }
            prime = prime.below(fields);
        }
        let mut proxy = column![
            form::field(
                theme,
                "settings-network-proxy",
                "socks5h://127.0.0.1:1080 或 http://user:password@host:8080",
                &network.proxy,
            )
            .on_input(move |text| net(Net::Proxy(text))),
        ]
        .spacing(8);
        match network.proxy() {
            Err(error) => proxy = proxy.push(form::error(theme, error)),
            Ok(wanted) => {
                if wanted != yapfast_core::yapfast_discord::net::proxy() {
                    let ink = crate::theme::rgb(theme.text);
                    let restart = action(
                        theme,
                        "重新啟動 幸運術",
                        Kind::Plain,
                        Some(crate::app::settings(Event::Restart)),
                    )
                    .icon(look.icon(Icon::Refresh, 18, ink));
                    proxy = proxy.push(form::beside(
                        text(
                            "Proxy 設定會在 幸運術 重新啟動時生效。重新啟動會離開所有通話。",
                        )
                        .size(14)
                        .color(theme.text),
                        restart,
                    ));
                }
            }
        }
        card.push(form::padded(form::note(
            theme,
            "適用於 Discord 或其通話遭到封鎖的地方。這些設定會以 Discord 官方應用程式不會使用的方式改變 幸運術 與 Discord 的通訊方式，因此除非有需要，否則請保持關閉。",
        )))
        .push(prime.view(look))
        .push(self.row(Key::Proxy).below(proxy).view(look))
        .view(look)
    }

    /// While the GPU setting differs from what draws now: when it takes
    /// effect, and Restart Yapfast. The renderer is chosen once as Yapfast
    /// starts (`graphics::plan`).
    fn restart_row(self) -> Option<Element<'a, Message>> {
        let gpu = self.cx.layout.prefs.gpu_rendering;
        if gpu == crate::renderer::gpu() {
            return None;
        }
        let theme = self.cx.look.theme;
        let words = if gpu {
            "幸運術 會在重新啟動時切換到 GPU。重新啟動會離開所有通話。"
        } else {
            "幸運術 會在重新啟動時切換到處理器。重新啟動會離開所有通話。"
        };
        let ink = crate::theme::rgb(theme.text);
        let restart = action(
            theme,
            "重新啟動 幸運術",
            Kind::Plain,
            Some(crate::app::settings(Event::Restart)),
        )
        .icon(self.cx.look.icon(Icon::Refresh, 18, ink));
        Some(form::beside(
            text(words).size(14).color(theme.text),
            restart,
        ))
    }
}
