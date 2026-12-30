use lofty::{file::{AudioFile, TaggedFileExt}, tag::Accessor};
use rusqlite::{Connection, params};
use std::{path::Path, sync::Mutex};
use tauri::State;
use tauri_plugin_dialog::DialogExt;

pub struct Library(Mutex<Connection>);

#[derive(serde::Serialize)]
pub struct Item {
    id: i64,
    path: String,
    title: String,
    artist: Option<String>,
    album: Option<String>,
    duration: f64,
    is_video: bool,
    favorite: bool,
    play_count: i64,
    last_played: Option<i64>,
    added: i64,
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

struct Found {
    path: String,
    title: String,
    artist: Option<String>,
    album: Option<String>,
    duration: f64,
    is_video: bool,
}

fn inspect(path: &Path) -> Option<Found> {
    let text = path.to_str()?;
    if !crate::commands::is_media(text) {
        return None;
    }
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    let file = lofty::read_from_path(path).ok();
    let tag = file.as_ref().and_then(|f| f.primary_tag().or_else(|| f.first_tag()));
    let title = tag
        .and_then(|t| t.title().map(|v| v.into_owned()))
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| path.file_stem().unwrap_or_default().to_string_lossy().into_owned());
    Some(Found {
        path: text.to_string(),
        title,
        artist: tag.and_then(|t| t.artist().map(|v| v.into_owned())),
        album: tag.and_then(|t| t.album().map(|v| v.into_owned())),
        duration: file.as_ref().map(|f| f.properties().duration().as_secs_f64()).unwrap_or(0.0),
        is_video: ["mp4", "mkv", "avi", "mov", "wmv", "webm", "mpg", "mpeg", "ts"].contains(&ext.as_str()),
    })
}

impl Library {
    pub fn open(dir: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(dir).map_err(err)?;
        let db = Connection::open(dir.join("library.db")).map_err(err)?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(err)?;
        if version < 1 {
            db.execute_batch(
                "BEGIN;
                 CREATE TABLE media_folders (path TEXT PRIMARY KEY);
                 CREATE TABLE media_items (
                   id INTEGER PRIMARY KEY, path TEXT NOT NULL UNIQUE, folder TEXT NOT NULL,
                   title TEXT NOT NULL, artist TEXT, album TEXT, duration REAL NOT NULL DEFAULT 0,
                   is_video INTEGER NOT NULL DEFAULT 0, favorite INTEGER NOT NULL DEFAULT 0,
                   play_count INTEGER NOT NULL DEFAULT 0, last_played INTEGER,
                   added INTEGER NOT NULL DEFAULT (strftime('%s','now')));
                 CREATE INDEX media_folder ON media_items(folder);
                 PRAGMA user_version = 1;
                 COMMIT;",
            )
            .map_err(err)?;
        }
        Ok(Self(Mutex::new(db)))
    }

    fn folders(&self) -> Result<Vec<String>, String> {
        let db = self.0.lock().map_err(err)?;
        let mut q = db.prepare("SELECT path FROM media_folders ORDER BY path").map_err(err)?;
        let rows = q.query_map([], |r| r.get(0)).map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)
    }

    fn scan(&self, folder: &str) -> Result<(), String> {
        if !Path::new(folder).is_dir() {
            return Ok(()); // drive unplugged: keep what we know
        }
        let found: Vec<Found> = walkdir::WalkDir::new(folder)
            .into_iter()
            .filter_map(Result::ok)
            .filter_map(|e| inspect(e.path()))
            .collect();
        let mut db = self.0.lock().map_err(err)?;
        let tx = db.transaction().map_err(err)?;
        tx.execute("INSERT OR IGNORE INTO media_folders (path) VALUES (?1)", [folder]).map_err(err)?;
        for f in &found {
            tx.execute(
                "INSERT INTO media_items (path, folder, title, artist, album, duration, is_video)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(path) DO UPDATE SET title = ?3, artist = ?4, album = ?5, duration = ?6",
                params![f.path, folder, f.title, f.artist, f.album, f.duration, f.is_video],
            )
            .map_err(err)?;
        }
        let known: Vec<String> = {
            let mut q = tx.prepare("SELECT path FROM media_items WHERE folder = ?1").map_err(err)?;
            let rows = q.query_map([folder], |r| r.get(0)).map_err(err)?;
            rows.collect::<Result<_, _>>().map_err(err)?
        };
        for path in known.iter().filter(|p| !Path::new(p).exists()) {
            tx.execute("DELETE FROM media_items WHERE path = ?1", [path]).map_err(err)?;
        }
        tx.commit().map_err(err)
    }

    fn items(&self) -> Result<Vec<Item>, String> {
        let db = self.0.lock().map_err(err)?;
        let mut q = db
            .prepare("SELECT id, path, title, artist, album, duration, is_video, favorite, play_count, last_played, added FROM media_items ORDER BY title COLLATE NOCASE")
            .map_err(err)?;
        let rows = q
            .query_map([], |r| {
                Ok(Item {
                    id: r.get(0)?, path: r.get(1)?, title: r.get(2)?, artist: r.get(3)?, album: r.get(4)?,
                    duration: r.get(5)?, is_video: r.get(6)?, favorite: r.get(7)?, play_count: r.get(8)?,
                    last_played: r.get(9)?, added: r.get(10)?,
                })
            })
            .map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)
    }

    fn exec(&self, sql: &str, value: &str) -> Result<(), String> {
        self.0.lock().map_err(err)?.execute(sql, [value]).map(|_| ()).map_err(err)
    }

    pub fn record_play(&self, path: &str) -> Result<(), String> {
        self.exec("UPDATE media_items SET play_count = play_count + 1, last_played = strftime('%s','now') WHERE path = ?1", path)
    }

    fn toggle_favorite(&self, path: &str) -> Result<(), String> {
        self.exec("UPDATE media_items SET favorite = 1 - favorite WHERE path = ?1", path)
    }

    fn remove_folder(&self, path: &str) -> Result<(), String> {
        self.exec("DELETE FROM media_items WHERE folder = ?1", path)?;
        self.exec("DELETE FROM media_folders WHERE path = ?1", path)
    }
}

#[tauri::command]
pub async fn library_add_folder(app: tauri::AppHandle, library: State<'_, Library>) -> Result<(), String> {
    let Some(folder) = app.dialog().file().blocking_pick_folder() else { return Ok(()) };
    let folder = folder.into_path().map_err(err)?;
    library.scan(folder.to_str().ok_or("Nama folder tidak didukung")?)
}

#[tauri::command]
pub async fn library_rescan(library: State<'_, Library>) -> Result<(), String> {
    for folder in library.folders()? {
        library.scan(&folder)?;
    }
    Ok(())
}

#[tauri::command]
pub fn library_items(library: State<'_, Library>) -> Result<Vec<Item>, String> {
    library.items()
}

#[tauri::command]
pub fn library_folders(library: State<'_, Library>) -> Result<Vec<String>, String> {
    library.folders()
}

#[tauri::command]
pub fn library_remove_folder(library: State<'_, Library>, path: String) -> Result<(), String> {
    library.remove_folder(&path)
}

#[tauri::command]
pub fn library_favorite(library: State<'_, Library>, path: String) -> Result<(), String> {
    library.toggle_favorite(&path)
}

#[tauri::command]
pub async fn library_cover(path: String) -> Option<String> {
    crate::metadata::read(&path).cover
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_favorite_and_play_count_survive_rescan() {
        let root = std::env::temp_dir().join(format!("lyb-lib-{}", std::process::id()));
        let music = root.join("music");
        std::fs::create_dir_all(&music).unwrap();
        std::fs::write(music.join("lagu.mp3"), "x").unwrap();
        std::fs::write(music.join("catatan.txt"), "x").unwrap();
        let lib = Library::open(&root).unwrap();
        let folder = music.to_str().unwrap();
        lib.scan(folder).unwrap();
        let path = lib.items().unwrap()[0].path.clone();
        lib.toggle_favorite(&path).unwrap();
        lib.record_play(&path).unwrap();
        lib.scan(folder).unwrap();
        let items = lib.items().unwrap();
        assert_eq!(items.len(), 1);
        assert!(items[0].favorite);
        assert_eq!(items[0].play_count, 1);
        std::fs::remove_dir_all(root).unwrap();
    }
}
