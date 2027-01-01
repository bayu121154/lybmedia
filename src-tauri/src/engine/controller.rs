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
    pub speed: f64,
    pub muted: bool,
}

pub struct Controller {
    mpv: Mpv,
    queue: Queue,
    loaded: bool,
    eof_handled: bool,
    counted: bool,
    resume: Vec<(String, f64)>,
    hidden: bool,
    eq: Vec<f64>,
}

impl Controller {
    pub fn new(extra: &[(&str, &str)]) -> Result<Self, String> {
        let mut options = vec![("load-auto-profiles", "no"), ("vid", "auto"), ("input-vo-keyboard", "yes"), ("hwdec", "auto-safe"), ("title", "LYBMEDIA - ${media-title}"), ("audio-display", "no"), ("idle", "yes"), ("keep-open", "yes")];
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
            ("j", "cycle sub"),
            ("a", "cycle audio"),
            ("v", "cycle sub-visibility"),
            ("s", "screenshot"),
            ("m", "cycle mute"),
        ] {
            mpv.command(&["keybind", key, action])?;
        }
        // Nama opsinya beda antar versi mpv, jadi kegagalan diabaikan.
        let _ = mpv.set("screenshot-dir", "~~desktop/");
        let _ = mpv.set("screenshot-directory", "~~desktop/");
        Ok(Self { mpv, queue: Queue::default(), loaded: false, eof_handled: false, counted: false, resume: Vec::new(), hidden: false, eq: Vec::new() })
    }

    fn load_current(&mut self) -> Result<(), String> {
        let Some(path) = self.queue.current().map(str::to_string) else {
            return Ok(());
        };
        self.mpv.set("vid", "auto")?;
        let start = self.resume.iter().find(|(p, _)| p == &path).map_or_else(|| "none".to_string(), |(_, s)| s.to_string());
        self.mpv.set("start", &start)?;
        self.hidden = false;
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
        if self.hidden {
            self.mpv.set("vid", "auto")?;
            self.hidden = false;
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

    /// Moves to the next track when the current one ends.
    pub fn advance(&mut self) -> Result<(), String> {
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
        Ok(())
    }
    pub fn poll_status(&mut self) -> Result<Status, String> {
        self.remember();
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
            speed: self.number("speed"),
            muted: self.is("mute"),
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

impl Controller {
    pub fn speed(&mut self, speed: f64) -> Result<(), String> {
        self.mpv.set("speed", &speed.clamp(0.5, 2.0).to_string())
    }
    pub fn toggle_mute(&mut self) -> Result<(), String> {
        self.mpv.command(&["cycle", "mute"])
    }
    /// Keeps a resume point for videos and for audio of 10 minutes or more.
    fn remember(&mut self) {
        if !self.loaded {
            return;
        }
        let Some(path) = self.queue.current().map(str::to_string) else {
            return;
        };
        if self.mpv.get("path").as_deref() != Some(path.as_str()) {
            return;
        }
        let Some(position) = self.mpv.get("time-pos").and_then(|v| v.parse::<f64>().ok()) else {
            return;
        };
        let duration = self.number("duration");
        if duration <= 0.0 {
            return;
        }
        let video = std::path::Path::new(&path).extension().and_then(|e| e.to_str()).is_some_and(|e| {
            ["mp4", "mkv", "avi", "mov", "wmv", "webm", "mpg", "mpeg", "ts"].contains(&e.to_ascii_lowercase().as_str())
        });
        self.resume.retain(|(p, _)| p != &path);
        if (video || duration >= 600.0) && position > 10.0 && position < duration - 15.0 {
            self.resume.push((path, position));
            if self.resume.len() > 200 {
                self.resume.remove(0);
            }
        }
    }
    pub fn session(&self) -> super::session::Session {
        let (items, current) = self.queue.snapshot();
        let position = if self.loaded && !self.is("eof-reached") { self.number("time-pos") } else { 0.0 };
        super::session::Session {
            items,
            current,
            position,
            shuffle: self.queue.shuffle,
            repeat: self.queue.repeat,
            speed: self.number("speed"),
            muted: self.is("mute"),
            resume: self.resume.clone(),
            eq: self.eq.clone(),
            device: self.mpv.get("audio-device").unwrap_or_default(),
            replaygain: self.mpv.get("replaygain").unwrap_or_default(),
        }
    }
    /// Restores the last queue, paused and without opening the video window.
    pub fn restore(&mut self, s: super::session::Session) -> Result<(), String> {
        self.resume = s.resume;
        let _ = self.equalizer(s.eq);
        let _ = self.set_replaygain(&s.replaygain);
        if self.devices().iter().any(|d| d.name == s.device) {
            let _ = self.mpv.set("audio-device", &s.device);
        }
        if s.speed > 0.0 {
            self.speed(s.speed)?;
        }
        self.mpv.set("mute", if s.muted { "yes" } else { "no" })?;
        self.queue.shuffle = s.shuffle;
        self.queue.repeat = s.repeat;
        let current = s.items.get(s.current).cloned();
        let items: Vec<String> = s.items.into_iter().filter(|p| std::path::Path::new(p).is_file()).collect();
        if items.is_empty() {
            return Ok(());
        }
        let found = current.and_then(|c| items.iter().position(|p| p == &c));
        let position = if found.is_some() { s.position } else { 0.0 };
        self.queue.replace_at(items, found.unwrap_or(0));
        let Some(path) = self.queue.current().map(str::to_string) else {
            return Ok(());
        };
        self.mpv.set("vid", "no")?;
        self.mpv.set("pause", "yes")?;
        let start = if position > 0.0 { position.to_string() } else { "none".to_string() };
        self.mpv.set("start", &start)?;
        self.mpv.command(&["loadfile", &path])?;
        self.loaded = true;
        self.hidden = true;
        self.eof_handled = false;
        self.counted = position > 0.0;
        Ok(())
    }
}

impl Controller {
    /// Preamp followed by 10 bands in dB. Empty or all zero switches the filter off.
    pub fn equalizer(&mut self, gains: Vec<f64>) -> Result<(), String> {
        if !gains.is_empty() && gains.len() != 11 {
            return Err("Data equalizer tidak valid".into());
        }
        let gains: Vec<f64> = gains.iter().map(|g| g.clamp(-12.0, 12.0)).collect();
        let filter = if gains.iter().all(|g| *g == 0.0) {
            String::new()
        } else {
            let bands = [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
            let mut chain = vec![format!("volume={}dB", gains[0])];
            chain.extend(bands.iter().zip(&gains[1..]).map(|(f, g)| format!("equalizer=f={f}:t=o:w=1:g={g}")));
            format!("lavfi=[{}]", chain.join(","))
        };
        self.mpv.set("af", &filter)?;
        self.eq = gains;
        Ok(())
    }
    pub fn equalizer_gains(&self) -> Vec<f64> {
        self.eq.clone()
    }
}
#[cfg(test)]
mod eq_tests {
    use super::*;
    #[test]
    fn equalizer_is_accepted_and_kept() {
        let mut player = Controller::new(&[("ao", "null")]).unwrap();
        player.equalizer(vec![3.0; 11]).unwrap();
        assert_eq!(player.session().eq, vec![3.0; 11]);
        player.equalizer(Vec::new()).unwrap();
        assert!(player.equalizer(vec![1.0]).is_err());
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Device {
    pub name: String,
    pub description: String,
}
#[derive(serde::Serialize)]
pub struct AudioSettings {
    pub devices: Vec<Device>,
    pub device: String,
    pub replaygain: String,
}
impl Controller {
    fn devices(&self) -> Vec<Device> {
        self.mpv.get("audio-device-list").and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default()
    }
    pub fn audio_settings(&self) -> AudioSettings {
        AudioSettings {
            devices: self.devices(),
            device: self.mpv.get("audio-device").unwrap_or_default(),
            replaygain: self.mpv.get("replaygain").unwrap_or_default(),
        }
    }
    pub fn set_device(&mut self, name: &str) -> Result<(), String> {
        if !self.devices().iter().any(|d| d.name == name) {
            return Err("Perangkat audio tidak ditemukan".into());
        }
        self.mpv.set("audio-device", name)
    }
    pub fn set_replaygain(&mut self, mode: &str) -> Result<(), String> {
        if !["no", "track", "album"].contains(&mode) {
            return Err("Mode ReplayGain tidak valid".into());
        }
        self.mpv.set("replaygain", mode)
    }
}
#[cfg(test)]
mod audio_tests {
    use super::*;
    #[test]
    fn replaygain_and_devices() {
        let mut player = Controller::new(&[("ao", "null")]).unwrap();
        player.set_replaygain("track").unwrap();
        assert_eq!(player.audio_settings().replaygain, "track");
        assert!(player.set_replaygain("salah").is_err());
        assert!(!player.audio_settings().devices.is_empty());
        assert!(player.set_device("tidak-ada").is_err());
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct MediaTrack {
    pub id: i64,
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub lang: Option<String>,
    #[serde(default)]
    pub selected: bool,
    #[serde(default)]
    pub albumart: bool,
}

#[derive(Default, serde::Serialize)]
pub struct TrackInfo {
    pub tracks: Vec<MediaTrack>,
    pub sub_delay: f64,
}

impl Controller {
    pub fn tracks(&self) -> TrackInfo {
        if !self.loaded {
            return TrackInfo::default();
        }
        TrackInfo {
            tracks: self.mpv.get("track-list").and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default(),
            sub_delay: self.number("sub-delay"),
        }
    }

    /// `None` switches the track off.
    pub fn select_track(&mut self, kind: &str, id: Option<i64>) -> Result<(), String> {
        let property = match kind {
            "audio" => "aid",
            "sub" => "sid",
            _ => return Err("Jenis track tidak valid".into()),
        };
        self.mpv.set(property, &id.map_or_else(|| "no".to_string(), |i| i.to_string()))
    }

    pub fn add_subtitle(&mut self, path: &str) -> Result<(), String> {
        if !self.loaded {
            return Err("Belum ada media yang diputar".into());
        }
        self.mpv.command(&["sub-add", path, "select"])
    }

    pub fn sub_delay(&mut self, seconds: f64) -> Result<(), String> {
        self.mpv.set("sub-delay", &seconds.clamp(-60.0, 60.0).to_string())
    }
}

#[cfg(test)]
mod track_tests {
    use super::*;

    #[test]
    fn lists_and_selects_tracks() {
        let dir = std::env::temp_dir();
        let wav = dir.join("lybmedia-test-tracks.wav");
        let srt = dir.join("lybmedia-test-tracks.srt");
        let mut data = b"RIFF".to_vec();
        data.extend_from_slice(&80036u32.to_le_bytes());
        data.extend_from_slice(b"WAVEfmt ");
        for part in [&16u32.to_le_bytes()[..], &1u16.to_le_bytes(), &1u16.to_le_bytes(), &8000u32.to_le_bytes(), &16000u32.to_le_bytes(), &2u16.to_le_bytes(), &16u16.to_le_bytes()] {
            data.extend_from_slice(part);
        }
        data.extend_from_slice(b"data");
        data.extend_from_slice(&80000u32.to_le_bytes());
        data.resize(data.len() + 80000, 0);
        std::fs::write(&wav, data).unwrap();
        std::fs::write(&srt, "1\n00:00:00,000 --> 00:00:04,000\nHalo\n").unwrap();
        let mut player = Controller::new(&[("ao", "null")]).unwrap();
        player.open_many(vec![wav.to_str().unwrap().into()]).unwrap();
        for _ in 0..100 {
            if player.status().state == PlaybackState::Playing {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        for _ in 0..100 {
            if player.tracks().tracks.iter().any(|t| t.kind == "audio" && t.selected) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(player.tracks().tracks.iter().any(|t| t.kind == "audio" && t.selected));
        player.add_subtitle(srt.to_str().unwrap()).unwrap();
        assert!(player.tracks().tracks.iter().any(|t| t.kind == "sub" && t.selected));
        player.select_track("sub", None).unwrap();
        assert!(!player.tracks().tracks.iter().any(|t| t.kind == "sub" && t.selected));
        assert!(player.select_track("salah", None).is_err());
    }
}
