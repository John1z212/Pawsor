//! Sound effects playback and system volume watcher.
use std::{sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc::Sender, Arc}, time::Duration};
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
        i = end + (len & 1);
    }
    wav
}

/// `wav` must remain alive until playback finishes.
pub fn play(wav: &'static [u8]) { unsafe { let _ = PlaySoundW(PCWSTR(wav.as_ptr().cast()), None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT); } }

/// Notifies whenever the system volume changes; sleeps while the app is disabled to save CPU.
pub fn watch_volume<M: Send + 'static>(tx: Sender<M>, active: Arc<AtomicBool>, thread: u32, msg: fn() -> M) {
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let read = |v: &IAudioEndpointVolume| Some((v.GetMasterVolumeLevelScalar().ok()?, v.GetMute().ok()?.as_bool()));
        loop {
            if !active.load(Relaxed) { std::thread::sleep(Duration::from_millis(400)); continue; }
            let vol = CoCreateInstance::<_, IMMDeviceEnumerator>(&MMDeviceEnumerator, None, CLSCTX_ALL)
                .and_then(|e| e.GetDefaultAudioEndpoint(eRender, eConsole)).and_then(|d| d.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None));
            let mut last = vol.as_ref().ok().and_then(read);
            for _ in 0..40 { // re-query the default audio endpoint every 6 seconds in case headphones are plugged in
                std::thread::sleep(Duration::from_millis(150));
                if !active.load(Relaxed) { break; }
                let new = vol.as_ref().ok().and_then(read);
                if new.is_some() && new != last {
                    last = new;
                    if tx.send(msg()).is_err() { return; }
                    let _ = PostThreadMessageW(thread, WM_NULL, WPARAM(0), LPARAM(0));
                }
            }
        }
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
