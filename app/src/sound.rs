//! Tiny generated WAV chimes, played through winmm's PlaySound from memory.
//! No audio files, network requests, or extra runtimes are involved.

use windows::core::PCWSTR;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FLAGS, SND_MEMORY, SND_NODEFAULT};

#[derive(Clone, Copy, Debug)]
pub enum SoundKind {
    Add,
    Star,
    Complete,
    Delete,
    Error,
    ToggleOn,
    ToggleOff,
    Reminder(u8),
    TaskPreview,
}

impl SoundKind {
    pub fn label(self) -> &'static str {
        match self {
            SoundKind::Add => "添加任务",
            SoundKind::Star => "标星",
            SoundKind::Complete => "完成任务",
            SoundKind::Delete => "删除",
            SoundKind::Error => "提示错误",
            SoundKind::ToggleOn => "开关打开",
            SoundKind::ToggleOff => "开关关闭",
            SoundKind::Reminder(i) => ["清泉", "风铃", "冰铃", "星点"].get(i as usize).copied().unwrap_or("清泉"),
            SoundKind::TaskPreview => "任务操作",
        }
    }
}

pub struct SoundPlayer {
    wav: Vec<u8>,
}

impl SoundPlayer {
    pub fn new() -> Self {
        Self { wav: Vec::new() }
    }

    pub fn stop(&mut self) {
        unsafe {
            let _ = PlaySoundW(PCWSTR::null(), HMODULE::default(), SND_FLAGS(0));
        }
    }

    pub fn play(&mut self, kind: SoundKind, enabled: bool, volume: u8) {
        if !enabled || volume == 0 {
            return;
        }
        // Stop the old playback before replacing the only WAV buffer, so the
        // memory passed to PlaySound stays valid for as long as it is read.
        self.stop();
        self.wav = make_wav(kind, volume);
        unsafe {
            let _ = PlaySoundW(
                PCWSTR(self.wav.as_ptr() as *const u16),
                HMODULE::default(),
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            );
        }
    }

    pub fn preview_task_actions(&mut self, enabled: bool, volume: u8) {
        if enabled && volume > 0 {
            self.stop();
            self.wav = make_task_preview(volume);
            unsafe {
                let _ = PlaySoundW(
                    PCWSTR(self.wav.as_ptr() as *const u16),
                    HMODULE::default(),
                    SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
                );
            }
        }
    }
}

impl Drop for SoundPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

const SAMPLE_RATE: u32 = 44_100;

#[derive(Clone, Copy)]
struct Note {
    start: f32,
    freq: f32,
    dur: f32,
    gain: f32,
    decay: f32,
    partial: f32,
    noise: f32,
}

fn n(start: f32, freq: f32, dur: f32, gain: f32, decay: f32, partial: f32, noise: f32) -> Note {
    Note { start, freq, dur, gain, decay, partial, noise }
}

fn pattern(kind: SoundKind) -> Vec<Note> {
    match kind {
        SoundKind::Add => vec![n(0.0, 660.0, 0.085, 0.45, 24.0, 0.18, 0.03)],
        SoundKind::Star => vec![
            n(0.0, 1320.0, 0.11, 0.38, 22.0, 0.24, 0.0),
            n(0.075, 1760.0, 0.17, 0.36, 18.0, 0.22, 0.0),
        ],
        SoundKind::Complete => vec![
            n(0.0, 523.25, 0.16, 0.34, 13.0, 0.16, 0.0),
            n(0.085, 659.25, 0.17, 0.33, 12.0, 0.16, 0.0),
            n(0.17, 783.99, 0.3, 0.36, 9.0, 0.18, 0.0),
        ],
        SoundKind::Delete => vec![
            n(0.0, 783.99, 0.07, 0.30, 30.0, 0.32, 0.02),
            n(0.065, 587.33, 0.10, 0.25, 27.0, 0.27, 0.0),
        ],
        SoundKind::Error => vec![
            n(0.0, 196.0, 0.16, 0.27, 12.0, 0.38, 0.0),
            n(0.16, 185.0, 0.23, 0.25, 11.0, 0.38, 0.0),
        ],
        SoundKind::ToggleOn => vec![
            n(0.0, 880.0, 0.065, 0.28, 30.0, 0.22, 0.0),
            n(0.060, 1318.51, 0.15, 0.29, 21.0, 0.30, 0.0),
        ],
        SoundKind::ToggleOff => vec![
            n(0.0, 783.99, 0.07, 0.24, 29.0, 0.20, 0.0),
            n(0.060, 523.25, 0.15, 0.22, 20.0, 0.20, 0.0),
        ],
        SoundKind::Reminder(0) => vec![
            n(0.0, 880.0, 1.15, 0.36, 4.3, 0.30, 0.015),
            n(0.18, 1174.66, 1.15, 0.34, 4.1, 0.28, 0.012),
            n(0.37, 1567.98, 1.35, 0.31, 3.8, 0.24, 0.010),
        ],
        SoundKind::Reminder(1) => vec![
            n(0.0, 1567.98, 1.25, 0.24, 3.7, 0.35, 0.0),
            n(0.12, 1975.53, 1.25, 0.22, 3.4, 0.36, 0.0),
            n(0.24, 2637.02, 1.45, 0.18, 3.1, 0.32, 0.0),
        ],
        SoundKind::Reminder(2) => vec![
            n(0.0, 1046.50, 0.24, 0.30, 12.0, 0.52, 0.0),
            n(0.075, 1567.98, 0.22, 0.27, 13.0, 0.48, 0.0),
            n(0.150, 2093.00, 0.32, 0.22, 11.0, 0.44, 0.0),
        ],
        SoundKind::Reminder(3) => vec![
            n(0.0, 1318.51, 0.13, 0.27, 17.0, 0.40, 0.0),
            n(0.060, 1975.53, 0.14, 0.24, 16.0, 0.36, 0.0),
            n(0.140, 1567.98, 0.18, 0.22, 12.0, 0.38, 0.0),
            n(0.225, 2349.32, 0.34, 0.19, 10.5, 0.30, 0.0),
        ],
        SoundKind::Reminder(_) => pattern(SoundKind::Reminder(0)),
        SoundKind::TaskPreview => vec![
            n(0.0, 660.0, 0.085, 0.45, 24.0, 0.18, 0.03),
            n(0.15, 1320.0, 0.11, 0.35, 22.0, 0.24, 0.0),
            n(0.225, 1760.0, 0.17, 0.33, 18.0, 0.22, 0.0),
        ],
    }
}

fn make_task_preview(volume: u8) -> Vec<u8> {
    let notes = pattern(SoundKind::TaskPreview);
    render(&notes, volume, 0.68)
}

fn make_wav(kind: SoundKind, volume: u8) -> Vec<u8> {
    let mut notes = pattern(kind);
    let tail = match kind {
        SoundKind::Reminder(_) => 0.35,
        SoundKind::TaskPreview => 0.2,
        _ => 0.12,
    };
    notes.sort_by(|a, b| a.start.partial_cmp(&b.start).unwrap_or(std::cmp::Ordering::Equal));
    render(&notes, volume, tail)
}

fn render(notes: &[Note], volume: u8, tail: f32) -> Vec<u8> {
    let total = notes.iter().map(|x| x.start + x.dur).fold(0.0f32, f32::max) + tail;
    let frames = (total * SAMPLE_RATE as f32).ceil() as usize;
    let amp = (volume.clamp(0, 100) as f32 / 100.0) * 0.42;
    let mut samples = vec![0.0f32; frames];
    let mut noise_state: u32 = 0x9e3779b9;
    let mut noise = move || {
        // xorshift32 – deterministic, cheap, and only used for soft texture.
        noise_state ^= noise_state << 13;
        noise_state ^= noise_state >> 17;
        noise_state ^= noise_state << 5;
        (noise_state as f32 / u32::MAX as f32) * 2.0 - 1.0
    };
    for note in notes {
        let first = (note.start * SAMPLE_RATE as f32) as usize;
        let count = (note.dur * SAMPLE_RATE as f32) as usize;
        for i in 0..count {
            let t = i as f32 / SAMPLE_RATE as f32;
            let age = i as f32 / count as f32;
            // Short attack, exponential decay, then a smooth fade to silence.
            let attack = (t / 0.006).min(1.0);
            let release = ((1.0 - age) / 0.13).min(1.0);
            let env = attack * release * (-t * note.decay).exp();
            let phase = std::f32::consts::TAU * note.freq * t;
            let mut s = phase.sin();
            s += note.partial * (phase * 2.0).sin();
            s += (note.partial * 0.35) * (phase * 3.01).sin();
            if note.noise > 0.0 {
                s += noise() * note.noise * 18.0;
            }
            if let Some(dst) = samples.get_mut(first + i) {
                *dst += s * env * note.gain;
            }
        }
    }
    let peak = samples.iter().fold(1.0f32, |m, x| m.max(x.abs()));
    let gain = amp / peak.max(0.0001);
    let mut data = Vec::with_capacity(44 + frames * 2);
    let data_len = (frames * 2) as u32;
    data.extend_from_slice(b"RIFF");
    data.extend_from_slice(&(36 + data_len).to_le_bytes());
    data.extend_from_slice(b"WAVEfmt ");
    data.extend_from_slice(&16u32.to_le_bytes());
    data.extend_from_slice(&1u16.to_le_bytes()); // PCM
    data.extend_from_slice(&1u16.to_le_bytes()); // mono
    data.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    data.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    data.extend_from_slice(&2u16.to_le_bytes());
    data.extend_from_slice(&16u16.to_le_bytes());
    data.extend_from_slice(b"data");
    data.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s * gain).clamp(-1.0, 1.0);
        data.extend_from_slice(&((v * 26000.0) as i16).to_le_bytes());
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_wav_files_are_valid_and_distinct() {
        let a = make_wav(SoundKind::Reminder(0), 64);
        let b = make_wav(SoundKind::Reminder(1), 64);
        let c = make_wav(SoundKind::Complete, 64);
        assert_eq!(&a[0..4], b"RIFF");
        assert_eq!(&a[8..12], b"WAVE");
        assert!(a.len() > 10_000);
        assert_ne!(a.len(), b.len());
        assert_ne!(a.len(), c.len());
    }

    /// Run with: cargo test export_all_sound_previews -- --ignored --nocapture
    #[test]
    #[ignore]
    fn export_all_sound_previews() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("docs")
            .join("sound-audition")
            .join("sounds");
        std::fs::create_dir_all(&dir).unwrap();
        let items: [(&str, SoundKind); 12] = [
            ("reminder-01-qingquan.wav", SoundKind::Reminder(0)),
            ("reminder-02-fengling.wav", SoundKind::Reminder(1)),
            ("reminder-03-bingling.wav", SoundKind::Reminder(2)),
            ("reminder-04-xingdian.wav", SoundKind::Reminder(3)),
            ("task-01-add.wav", SoundKind::Add),
            ("task-02-star.wav", SoundKind::Star),
            ("task-03-complete.wav", SoundKind::Complete),
            ("task-04-delete.wav", SoundKind::Delete),
            ("task-05-error.wav", SoundKind::Error),
            ("task-06-toggle-on.wav", SoundKind::ToggleOn),
            ("task-07-toggle-off.wav", SoundKind::ToggleOff),
            ("task-09-preview.wav", SoundKind::TaskPreview),
        ];
        for (name, kind) in items {
            let wav = if matches!(kind, SoundKind::TaskPreview) {
                make_task_preview(64)
            } else {
                make_wav(kind, 64)
            };
            std::fs::write(dir.join(name), wav).unwrap();
        }
    }
}
