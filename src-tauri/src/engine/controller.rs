use super::{
    mpv::Mpv,
    queue::{Queue, Repeat},
    state::PlaybackState,
};

#[derive(Debug, Default, serde::Serialize)]
pub struct Status {
    pub state: PlaybackState,
    pub title: Option<String>,
    pub position: f64,
    pub duration: f64,
    pub queue_pos: usize,
    pub queue_len: usize,
    pub has_prev: bool,
    pub has_next: bool,
    pub shuffle: bool,
    pub repeat: Repeat,
}

pub struct Controller {
    mpv: Mpv,
    queue: Queue,
    loaded: bool,
    eof_handled: bool,
    counted: bool,
}

impl Controller {
    pub fn new(extra: &[(&str, &str)]) -> Result<Self, String> {
        let mut options = vec![("vid", "auto"), ("input-vo-keyboard", "yes"), ("hwdec", "auto-safe"), ("title", "LYBMEDIA - ${media-title}"), ("audio-display", "no"), ("idle", "yes"), ("keep-open", "yes")];
        options.extend_from_slice(extra);
        let mpv = Mpv::new(&options)?;
        mpv.command(&["keybind", "CLOSE_WIN", "set pause yes; set vid no"])?;
        for (key, action) in [
            ("MBTN_LEFT_DBL", "cycle fullscreen"),
            ("f", "cycle fullscreen"),
            ("ESC", "set fullscreen no"),
            ("SPACE", "cycle pause"),
            ("LEFT", "seek -5"),
            ("RIGHT", "seek 5"),
        ] {
            mpv.command(&["keybind", key, action])?;
        }
        Ok(Self { mpv, queue: Queue::default(), loaded: false, eof_handled: false, counted: false })
    }

    fn load_current(&mut self) -> Result<(), String> {
        let Some(path) = self.queue.current().map(str::to_string) else {
            return Ok(());
        };
        self.mpv.set("vid", "auto")?;
        self.mpv.set("pause", "no")?;
        self.mpv.command(&["loadfile", &path])?;
        self.loaded = true;
        self.eof_handled = false;
        self.counted = false;
        Ok(())
    }

    pub fn open_many(&mut self, paths: Vec<String>) -> Result<(), String> {
        if paths.is_empty() {
            return Ok(());
        }
        self.queue.replace(paths);
        self.load_current()
    }

    pub fn enqueue_many(&mut self, paths: Vec<String>) -> Result<(), String> {
        if paths.is_empty() {
            return Ok(());
        }
        self.queue.add_many(paths);
        if !self.loaded { self.load_current() } else { Ok(()) }
    }

    pub fn next(&mut self) -> Result<(), String> {
        if self.queue.next().is_some() { self.load_current() } else { Ok(()) }
    }

    pub fn previous(&mut self) -> Result<(), String> {
        if self.queue.previous().is_some() { self.load_current() } else { Ok(()) }
    }

    pub fn toggle_shuffle(&mut self) {
        self.queue.set_shuffle(!self.queue.shuffle);
    }

    pub fn cycle_repeat(&mut self) {
        self.queue.repeat = self.queue.repeat.cycle();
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
            self.eof_handled = false;
            self.mpv.set("pause", "no")
        } else {
            self.mpv.command(&["cycle", "pause"])
        }
    }

    pub fn seek(&mut self, seconds: f64) -> Result<(), String> {
        if !self.loaded {
            return Ok(());
        }
        self.eof_handled = false;
        self.mpv.command(&["seek", &seconds.max(0.0).to_string(), "absolute"])
    }

    pub fn volume(&mut self, volume: f64) -> Result<(), String> {
        self.mpv.set("volume", &volume.clamp(0.0, 100.0).to_string())
    }

    pub fn poll_status(&mut self) -> Result<Status, String> {
        if self.loaded {
            let eof = self.is("eof-reached");
            if !eof {
                self.eof_handled = false;
            } else if !self.eof_handled {
                self.eof_handled = true;
                if self.queue.track_ended().is_some() {
                    self.load_current()?;
                }
            }
        }
        Ok(self.status())
    }

    pub fn status(&self) -> Status {
        let base = Status {
            queue_pos: self.queue.position(),
            queue_len: self.queue.len(),
            has_prev: self.queue.has_prev(),
            has_next: self.queue.has_next(),
            shuffle: self.queue.shuffle,
            repeat: self.queue.repeat,
            ..Status::default()
        };
        if !self.loaded {
            return base;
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
        Status { state, title: self.mpv.get("media-title"), position: self.number("time-pos"), duration, ..base }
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
    fn plays_seeks_and_navigates_queue() {
        let a = std::env::temp_dir().join("lybmedia-test-a.wav");
        let b = std::env::temp_dir().join("lybmedia-test-b.wav");
        std::fs::write(&a, silent_wav(5)).unwrap();
        std::fs::write(&b, silent_wav(5)).unwrap();
        let mut player = Controller::new(&[("ao", "null")]).unwrap();
        player.open_many(vec![a.to_str().unwrap().into(), b.to_str().unwrap().into()]).unwrap();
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
        player.next().unwrap();
        assert_eq!(player.status().queue_pos, 2);
        player.previous().unwrap();
        assert_eq!(player.status().queue_pos, 1);
    }
}

impl Controller {
    pub fn queue_list(&self) -> Vec<super::queue::QueueItem> {
        self.queue.list()
    }

    pub fn jump(&mut self, at: usize) -> Result<(), String> {
        if self.queue.jump(at) { self.load_current() } else { Ok(()) }
    }

    pub fn remove(&mut self, at: usize) -> Result<(), String> {
        let paused = self.is("pause");
        if !self.queue.remove(at) {
            return Ok(());
        }
        if self.queue.len() == 0 {
            self.loaded = false;
            return self.mpv.command(&["stop"]);
        }
        self.load_current()?;
        if paused { self.mpv.set("pause", "yes") } else { Ok(()) }
    }
}

impl Controller {
    pub fn play_list(&mut self, paths: Vec<String>, start: usize) -> Result<(), String> {
        self.queue.replace_at(paths, start);
        self.load_current()
    }

    /// The current path, once per playback, after 30 seconds or half the track.
    pub fn take_play(&mut self) -> Option<String> {
        let duration = self.number("duration");
        if !self.loaded || self.counted || duration <= 0.0 || self.number("time-pos") < (duration / 2.0).min(30.0) {
            return None;
        }
        self.counted = true;
        self.queue.current().map(str::to_string)
    }
}
