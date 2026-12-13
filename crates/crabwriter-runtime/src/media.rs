//! Una reproducción por canal. Los datos de voz se envían únicamente por stdin.
use crate::Job;
use std::{
    io::Write,
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

#[derive(Clone, Copy)]
pub enum Sound {
    Rain,
    Sea,
}
pub struct Playback {
    cancel: Arc<AtomicBool>,
    task: Job<bool>,
}
impl Drop for Playback {
    fn drop(&mut self) {
        self.stop();
    }
}
impl Playback {
    pub fn start(
        text: String,
        sound: Option<Sound>,
        wake: impl FnOnce() + Send + 'static,
    ) -> std::io::Result<Self> {
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let task = Job::start(move || play(&text, sound, &flag).unwrap_or(false), wake)?;
        Ok(Self { task, cancel })
    }
    pub fn stop(&self) {
        self.cancel.store(true, Ordering::Release);
    }
    pub fn done(&self) -> Option<bool> {
        self.task.poll().unwrap_or(Some(false))
    }
}
fn wave(sound: Sound) -> Vec<u8> {
    let count = 22050u32 * 12;
    let mut data = Vec::new();
    data.extend(b"RIFF");
    data.extend((count * 2 + 36).to_le_bytes());
    data.extend(b"WAVEfmt ");
    data.extend(16u32.to_le_bytes());
    data.extend([1, 0, 1, 0]);
    data.extend(22050u32.to_le_bytes());
    data.extend(44100u32.to_le_bytes());
    data.extend([2, 0, 16, 0]);
    data.extend(b"data");
    data.extend((count * 2).to_le_bytes());
    let mut seed = 1u32;
    let mut low = 0f32;
    for i in 0..count {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = (seed >> 16) as f32 / 32768. - 1.;
        low = low * 0.956 + noise * 0.044;
        let envelope = (i.min(count - i) as f32 / 1600.).min(1.);
        let sample = match sound {
            Sound::Rain => noise * 520. + low * 1800.,
            Sound::Sea => {
                low * (2800. + 1900. * (i as f32 * std::f32::consts::TAU / 132300.).sin())
            }
        };
        data.extend(((sample * envelope) as i16).to_le_bytes());
    }
    data
}
fn play(text: &str, sound: Option<Sound>, cancel: &AtomicBool) -> std::io::Result<bool> {
    let mut audio = None;
    if let Some(s) = sound {
        let mut file = tempfile::Builder::new().suffix(".wav").tempfile()?;
        file.write_all(&wave(s))?;
        file.flush()?;
        audio = Some(file);
    }
    loop {
        if cancel.load(Ordering::Acquire) {
            return Ok(true);
        }
        #[cfg(windows)]
        let mut command = {
            use std::os::windows::process::CommandExt;
            let root = std::path::PathBuf::from(
                std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()),
            );
            let mut c = Command::new(root.join("System32/WindowsPowerShell/v1.0/powershell.exe"));
            c.creation_flags(0x08000000)
                .args(["-NoProfile", "-NonInteractive", "-Command"]);
            if let Some(f) = &audio {
                c.env("CW_WAVE",f.path()).arg(r"$ErrorActionPreference='Stop'; $player=New-Object System.Media.SoundPlayer $env:CW_WAVE; $player.PlaySync()");
            } else {
                c.arg(r"$ErrorActionPreference='Stop'; [Console]::InputEncoding=[Text.Encoding]::UTF8; Add-Type -AssemblyName System.Speech; $speaker=New-Object System.Speech.Synthesis.SpeechSynthesizer; $speaker.Speak([Console]::In.ReadToEnd()); $speaker.Dispose()");
            }
            c
        };
        #[cfg(not(windows))]
        let mut command = {
            let mac = cfg!(target_os = "macos");
            if let Some(f) = &audio {
                let mut c = Command::new(if mac {
                    "/usr/bin/afplay"
                } else {
                    "/usr/bin/aplay"
                });
                c.arg(f.path());
                c
            } else if mac {
                Command::new("/usr/bin/say")
            } else {
                let mut c = Command::new("/usr/bin/espeak-ng");
                c.args(["-v", "es", "--stdin"]);
                c
            }
        };
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let input = child.stdin.take();
        let writer = if audio.is_none() {
            let bytes = text.as_bytes().to_vec();
            input.map(|mut pipe| std::thread::spawn(move || pipe.write_all(&bytes)))
        } else {
            drop(input);
            None
        };
        let success = loop {
            if cancel.load(Ordering::Acquire) {
                let _ = child.kill();
                let _ = child.wait();
                break true;
            }
            if let Some(status) = child.try_wait()? {
                break status.success();
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        if let Some(handle) = writer {
            let _ = handle.join();
        }
        if audio.is_none() || !success {
            return Ok(success);
        }
    }
}
#[test]
fn wav_header() {
    for s in [Sound::Sea, Sound::Rain] {
        let bytes = wave(s);
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(bytes.len(), 44 + 44100 * 12);
    }
}
