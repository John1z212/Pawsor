//! Sound effects playback and system volume watcher.
use std::{sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc::Sender, Arc}, time::{Duration, Instant}};
use windows::{core::PCWSTR, Win32::{Foundation::{LPARAM, WPARAM}, Media::Audio::{*, Endpoints::IAudioEndpointVolume}, System::Com::*, UI::WindowsAndMessaging::{PostThreadMessageW, WM_NULL}}};

/// Scales the volume of 16-bit PCM WAV data; other formats are left unchanged.
pub fn scaled(mut wav: Vec<u8>, volume: u32) -> Vec<u8> {
    let u32_at = |w: &[u8], i: usize| w.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    let (mut i, mut bits) = (12, 0);
    while let Some(len) = u32_at(&wav, i + 4) {
        let from = i + 8;
        let end = from.saturating_add(len).min(wav.len());
        match &wav[i..i + 4] {
            b"fmt " if len >= 16 && end - from >= 16 => bits = wav[from + 14],
            b"data" if bits == 16 => for s in wav[from..end].as_chunks_mut::<2>().0 {
                let v = i16::from_le_bytes(*s) as i32 * volume as i32 / 100;
                *s = (v as i16).to_le_bytes();
            },
            _ => {}
        }
        let next = end.saturating_add(len & 1);
        if next <= i { break; }
        i = next;
    }
    wav
}

/// `wav` must remain alive until playback finishes.
pub fn play(wav: &'static [u8]) { unsafe { let _ = PlaySoundW(PCWSTR(wav.as_ptr().cast()), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); } }

/// Notifies whenever the system volume changes; reuses a single COM device enumerator and only
/// re-activates the audio endpoint when the default device actually changes (~0% CPU/battery).
pub fn watch_volume<M: Send + 'static>(tx: Sender<M>, active: Arc<AtomicBool>, stop: Arc<AtomicBool>, thread: u32, msg: fn() -> M) {
    let _ = std::thread::Builder::new().name("vol-watch".into()).spawn(move || unsafe {
        let com_ok = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let read = |v: &IAudioEndpointVolume| Some((v.GetMasterVolumeLevelScalar().ok()?, v.GetMute().ok()?.as_bool()));
        let enumerator = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL).ok();
        let mut cur_id: Option<String> = None;
        let mut vol: Option<IAudioEndpointVolume> = None;
        let mut last: Option<(f32, bool)> = None;
        let mut last_dev_check = Instant::now() - Duration::from_secs(60);

        while !stop.load(Relaxed) {
            if !active.load(Relaxed) {
                vol = None;
                cur_id = None;
                last = None;
                std::thread::sleep(Duration::from_millis(800));
                continue;
            }
            if vol.is_none() || last_dev_check.elapsed() >= Duration::from_secs(15) {
                last_dev_check = Instant::now();
                if let Some(en) = &enumerator {
                    if let Ok(dev) = en.GetDefaultAudioEndpoint(eRender, eConsole) {
                        let id = dev.GetId().ok().and_then(|p| {
                            let s = p.to_string().ok();
                            CoTaskMemFree(Some(p.0.cast()));
                            s
                        });
                        if vol.is_none() || id != cur_id {
                            cur_id = id;
                            vol = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None).ok();
                            last = vol.as_ref().and_then(read);
                        }
                    } else {
                        vol = None;
                        cur_id = None;
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(250));
            if stop.load(Relaxed) || !active.load(Relaxed) { continue; }
            let new = vol.as_ref().and_then(read);
            if new.is_none() {
                // Endpoint disconnected (e.g. USB headset unplugged); re-acquire on next tick
                vol = None;
                cur_id = None;
                continue;
            }
            if new != last {
                last = new;
                if tx.send(msg()).is_err() { break; }
                let _ = PostThreadMessageW(thread, WM_NULL, WPARAM(0), LPARAM(0));
            }
        }
        drop(vol);
        drop(enumerator);
        if com_ok { CoUninitialize(); }
    });
}

#[cfg(test)]
mod tests {
    #[test] fn scales_samples_and_survives_junk() {
        let mut w = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\0\0\0\0\0\0\0\0\x02\0\x10\0data\x04\0\0\0".to_vec();
        w.extend(1000i16.to_le_bytes()); w.extend((-1000i16).to_le_bytes());
        let o = super::scaled(w.clone(), 40);
        assert_eq!((&o[44..46], &o[46..48]), (&400i16.to_le_bytes()[..], &(-400i16).to_le_bytes()[..]));
        for cut in 0..w.len() { super::scaled(w[..cut].to_vec(), 10); }
        super::scaled(vec![255; 50], 10);
    }
}
