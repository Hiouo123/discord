//! 背景音樂：使用者選的音樂檔循環播放，串流解碼（不整首載入），
//! 視窗失焦／最小化／進語音時由介面把 `audible` 關掉就地暫停
//! （保留播放位置），回來再繼續。預設關閉；關閉或暫停時執行緒
//! 只睡著等，不耗 CPU。解碼走既有 FFmpeg（`crate::video` 的
//! sound-only 路徑，訊息影片／音檔播放同一套），不新增依賴。

use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::Duration,
};

use crate::{audio_io::Output, video::Video};

const RATE: u32 = 48_000;

#[derive(Default)]
struct Shared {
    path: Mutex<Option<PathBuf>>,
    /// 0..=100。
    volume: AtomicU32,
    audible: AtomicBool,
    /// 換檔／開關時遞增，播放執行緒據此重開或停下。
    generation: AtomicU32,
}

fn shared() -> &'static Arc<Shared> {
    static SHARED: OnceLock<Arc<Shared>> = OnceLock::new();
    SHARED.get_or_init(|| {
        let shared = Arc::new(Shared::default());
        shared.volume.store(30, Ordering::Relaxed);
        let worker = shared.clone();
        std::thread::Builder::new()
            .name("bg-music".into())
            .spawn(move || run(&worker))
            .ok();
        shared
    })
}

/// 介面每次狀態變化時同步：檔案、音量、現在能不能出聲
/// （開關開、視窗聚焦未最小化、不在語音）。
pub fn set(path: Option<PathBuf>, volume: u8, audible: bool) {
    let shared = shared();
    shared
        .volume
        .store(u32::from(volume.min(100)), Ordering::Relaxed);
    let changed = {
        let mut held = shared.path.lock().unwrap_or_else(|e| e.into_inner());
        if *held != path {
            *held = path;
            true
        } else {
            false
        }
    };
    if changed {
        shared.generation.fetch_add(1, Ordering::Relaxed);
    }
    shared.audible.store(audible, Ordering::Relaxed);
}

fn run(shared: &Shared) {
    loop {
        // 等到能出聲且有檔案；睡著等，零耗電。
        let (path, generation) = loop {
            let path = shared
                .path
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .clone();
            if shared.audible.load(Ordering::Relaxed) {
                if let Some(path) = path {
                    break (path, shared.generation.load(Ordering::Relaxed));
                }
            }
            std::thread::sleep(Duration::from_millis(200));
        };
        play(shared, &path, generation);
    }
}

/// 播一遍；結束回 `run` 重開即循環。暫停（失焦／語音）就地等，
/// 不丟位置；換檔或關閉（generation 變／path 清掉）才離開。
fn play(shared: &Shared, path: &PathBuf, generation: u32) {
    let Ok(file) = std::fs::File::open(path) else {
        std::thread::sleep(Duration::from_secs(2));
        return;
    };
    let Some(mut video) = Video::open_sound(file) else {
        tracing::warn!(?path, "背景音樂讀不出來");
        std::thread::sleep(Duration::from_secs(2));
        return;
    };
    let Ok(mut output) =
        Output::<f32>::open_or_default(None, "背景音樂", RATE, 2, Some(Duration::from_millis(200)))
    else {
        std::thread::sleep(Duration::from_secs(2));
        return;
    };
    let mut carry: f64 = 0.0;
    loop {
        if shared.generation.load(Ordering::Relaxed) != generation {
            return;
        }
        if !shared.audible.load(Ordering::Relaxed) {
            output.flush();
            while !shared.audible.load(Ordering::Relaxed) {
                if shared.generation.load(Ordering::Relaxed) != generation {
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
        match video.decode_sound() {
            Ok(Some(_)) => {
                let sound = video.sound();
                if sound.rate == 0 || sound.channels == 0 || sound.samples.is_empty() {
                    continue;
                }
                let volume = shared.volume.load(Ordering::Relaxed) as f32 / 100.0;
                let stereo = to_stereo_48k(sound.samples, sound.channels, sound.rate, &mut carry);
                let scaled: Vec<f32> = stereo.iter().map(|s| s * volume).collect();
                if output.write(&scaled).is_err() {
                    return;
                }
            }
            Ok(None) => return, // 播完，run 重開循環
            Err(error) => {
                tracing::warn!(%error, "背景音樂解碼失敗");
                return;
            }
        }
    }
}

/// 交錯樣本轉 48 kHz 立體聲（線性插值，`carry` 保留相位跨 chunk）。
fn to_stereo_48k(samples: &[f32], channels: usize, rate: u32, carry: &mut f64) -> Vec<f32> {
    let frames = samples.len() / channels;
    if frames == 0 {
        return Vec::new();
    }
    let stereo: Vec<[f32; 2]> = (0..frames)
        .map(|i| {
            let left = samples[i * channels];
            let right = if channels > 1 {
                samples[i * channels + 1]
            } else {
                left
            };
            [left, right]
        })
        .collect();
    if rate == RATE {
        *carry = 0.0;
        return stereo.into_iter().flatten().collect();
    }
    let step = f64::from(rate) / f64::from(RATE);
    let mut out = Vec::with_capacity((frames as f64 / step) as usize * 2);
    let mut at = *carry;
    while at < (frames - 1) as f64 {
        let index = at as usize;
        let frac = (at - index as f64) as f32;
        for ch in 0..2 {
            out.push(stereo[index][ch] * (1.0 - frac) + stereo[index + 1][ch] * frac);
        }
        at += step;
    }
    *carry = at - (frames - 1) as f64;
    out
}
