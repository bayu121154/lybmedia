use super::queue::Repeat;
use serde::{Deserialize, Serialize};
use std::{path::{Path, PathBuf}, time::{Duration, Instant}};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub items: Vec<String>,
    pub current: usize,
    pub position: f64,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub speed: f64,
    pub muted: bool,
    pub resume: Vec<(String, f64)>,
    pub eq: Vec<f64>,
    pub device: String,
    pub replaygain: String,
}

#[derive(Default)]
pub struct Store {
    path: Option<PathBuf>,
    pub saved: Session,
    at: Option<Instant>,
}

impl Store {
    pub fn open(&mut self, dir: &Path) {
        let path = dir.join("session.json");
        self.saved = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        self.path = Some(path);
    }
    pub fn touch(&mut self) {
        self.at = Some(Instant::now());
    }
    /// Writes at most every 3 seconds, and only when something changed.
    pub fn save(&mut self, session: Session) -> Result<(), String> {
        if session == self.saved || self.at.is_some_and(|t| t.elapsed() < Duration::from_secs(3)) {
            return Ok(());
        }
        let Some(path) = &self.path else {
            return Ok(());
        };
        let temp = path.with_extension("tmp");
        let bytes = serde_json::to_vec(&session).map_err(|e| e.to_string())?;
        std::fs::write(&temp, bytes).map_err(|e| e.to_string())?;
        std::fs::rename(&temp, path).map_err(|e| e.to_string())?;
        self.saved = session;
        self.touch();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_reads_back() {
        let dir = std::env::temp_dir().join("lybmedia-session-test");
        std::fs::create_dir_all(&dir).unwrap();
        let _ = std::fs::remove_file(dir.join("session.json"));
        let mut store = Store::default();
        store.open(&dir);
        let session = Session { items: vec!["a.mp3".into()], position: 12.0, speed: 1.5, ..Session::default() };
        store.save(session.clone()).unwrap();
        let mut again = Store::default();
        again.open(&dir);
        assert_eq!(again.saved, session);
    }
}
