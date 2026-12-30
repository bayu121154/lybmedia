use super::{mpv::Mpv, state::PlaybackState};

#[derive(Debug, Default, serde::Serialize)]
pub struct Status {
    pub state: PlaybackState,
    pub title: Option<String>,
    pub position: f64,
    pub duration: f64,
}

pub struct Controller {
    mpv: Mpv,
    loaded: bool,
}

impl Controller {
    pub fn new(extra: &[(&str, &str)]) -> Result<Self, String> {
        let mut options = vec![("vid", "no"), ("audio-display", "no"), ("idle", "yes"), ("keep-open", "yes")];
        options.extend_from_slice(extra);
        Ok(Self { mpv: Mpv::new(&options)?, loaded: false })
    }

    pub fn open(&mut self, path: &str) -> Result<(), String> {
        self.mpv.set("pause", "no")?;
        self.mpv.command(&["loadfile", path])?;
        self.loaded = true;
        Ok(())
    }

    fn is(&self, property: &str) -> bool {
        self.mpv.get(property).as_deref() == Some("yes")
    }

    fn number(&self, property: &str) -> f64 {
        self.mpv.get(property).and_then(|v| v.parse().ok()).unwrap_or(0.0)
    }

    pub fn toggle(&mut self) -> Result<(), String> {
        if !self.loaded {
            return Ok(());
        }
        if self.is("eof-reached") {
            self.mpv.command(&["seek", "0", "absolute"])?;
            self.mpv.set("pause", "no")
        } else {
            self.mpv.command(&["cycle", "pause"])
        }
    }

    pub fn seek(&mut self, seconds: f64) -> Result<(), String> {
        if !self.loaded {
            return Ok(());
        }
        self.mpv.command(&["seek", &seconds.max(0.0).to_string(), "absolute"])
    }

    pub fn volume(&mut self, volume: f64) -> Result<(), String> {
        self.mpv.set("volume", &volume.clamp(0.0, 100.0).to_string())
    }

    pub fn status(&self) -> Status {
        if !self.loaded {
            return Status::default();
        }
        let duration = self.number("duration");
        let state = if self.is("idle-active") {
            PlaybackState::Error
        } else if self.is("eof-reached") {
            PlaybackState::Ended
        } else if duration <= 0.0 {
            PlaybackState::Loading
        } else if self.is("pause") {
            PlaybackState::Paused
        } else {
            PlaybackState::Playing
        };
        Status { state, title: self.mpv.get("media-title"), position: self.number("time-pos"), duration }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn silent_wav(seconds: u32) -> Vec<u8> {
        let rate = 8000u32;
        let data = rate * seconds * 2;
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&rate.to_le_bytes());
        wav.extend_from_slice(&(rate * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data.to_le_bytes());
        wav.resize(wav.len() + data as usize, 0);
        wav
    }

    #[test]
    fn plays_and_pauses_a_file() {
        let path = std::env::temp_dir().join("lybmedia-test.wav");
        std::fs::write(&path, silent_wav(5)).unwrap();
        let mut player = Controller::new(&[("ao", "null")]).unwrap();
        player.open(path.to_str().unwrap()).unwrap();
        for _ in 0..100 {
            if player.status().state == PlaybackState::Playing {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert_eq!(player.status().state, PlaybackState::Playing);
        player.toggle().unwrap();
        assert_eq!(player.status().state, PlaybackState::Paused);
        player.volume(40.0).unwrap();
        player.seek(3.0).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(player.status().position >= 2.5);
    }
}
