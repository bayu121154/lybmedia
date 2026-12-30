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
        if version < 2 {
            db.execute_batch(
                "BEGIN;
                 CREATE TABLE playlists (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
                 CREATE TABLE playlist_items (playlist INTEGER NOT NULL, position INTEGER NOT NULL, path TEXT NOT NULL,
                   PRIMARY KEY (playlist, position));
                 PRAGMA user_version = 2;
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
                 ON CONFLICT(path) DO UPDATE SET title = ?3, artist = ?4, album = ?5, duration = CASE WHEN ?6 > 0 THEN ?6 ELSE duration END",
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

#[derive(serde::Serialize)]
pub struct Playlist {
    id: i64,
    name: String,
    paths: Vec<String>,
}
impl Library {
    pub fn set_duration(&self, path: &str, duration: f64) -> Result<(), String> {
        self.0.lock().map_err(err)?
            .execute("UPDATE media_items SET duration = ?2 WHERE path = ?1 AND duration <= 0", params![path, duration])
            .map(|_| ())
            .map_err(err)
    }
    fn list_playlists(&self) -> Result<Vec<Playlist>, String> {
        let db = self.0.lock().map_err(err)?;
        let mut q = db.prepare("SELECT id, name FROM playlists ORDER BY name COLLATE NOCASE").map_err(err)?;
        let heads: Vec<(i64, String)> = q
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(err)?
            .collect::<Result<_, _>>()
            .map_err(err)?;
        let mut q = db.prepare("SELECT path FROM playlist_items WHERE playlist = ?1 ORDER BY position").map_err(err)?;
        heads
            .into_iter()
            .map(|(id, name)| {
                let paths = q.query_map([id], |r| r.get(0)).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
                Ok(Playlist { id, name, paths })
            })
            .collect()
    }
    fn create_playlist(&self, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("Nama playlist kosong".into());
        }
        self.exec("INSERT INTO playlists (name) VALUES (?1)", name)
    }
    fn delete_playlist(&self, id: i64) -> Result<(), String> {
        self.set_playlist(id, &[])?;
        self.0.lock().map_err(err)?.execute("DELETE FROM playlists WHERE id = ?1", [id]).map(|_| ()).map_err(err)
    }
    fn set_playlist(&self, id: i64, paths: &[String]) -> Result<(), String> {
        let mut db = self.0.lock().map_err(err)?;
        let tx = db.transaction().map_err(err)?;
        tx.execute("DELETE FROM playlist_items WHERE playlist = ?1", [id]).map_err(err)?;
        for (position, path) in paths.iter().enumerate() {
            tx.execute(
                "INSERT INTO playlist_items (playlist, position, path) VALUES (?1, ?2, ?3)",
                params![id, position as i64, path],
            )
            .map_err(err)?;
        }
        tx.commit().map_err(err)
    }
}
#[tauri::command]
pub fn playlists(library: State<'_, Library>) -> Result<Vec<Playlist>, String> {
    library.list_playlists()
}
#[tauri::command]
pub fn playlist_create(library: State<'_, Library>, name: String) -> Result<(), String> {
    library.create_playlist(&name)
}
#[tauri::command]
pub fn playlist_delete(library: State<'_, Library>, id: i64) -> Result<(), String> {
    library.delete_playlist(id)
}
#[tauri::command]
pub fn playlist_set(library: State<'_, Library>, id: i64, paths: Vec<String>) -> Result<(), String> {
    library.set_playlist(id, &paths)
}
/// Rescans a library folder once its files have been quiet for 3 seconds.
pub fn watch(app: tauri::AppHandle) {
    std::thread::spawn(move || {
        if let Err(e) = watch_loop(&app) {
            log::warn!("pemantau folder berhenti: {e}");
        }
    });
}
fn watch_loop(app: &tauri::AppHandle) -> Result<(), String> {
    use notify::{RecursiveMode, Watcher};
    use std::{collections::HashSet, path::PathBuf, sync::mpsc, time::Duration};
    use tauri::{Emitter, Manager};
    let (tx, rx) = mpsc::channel::<Vec<PathBuf>>();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        if let Ok(event) = event {
            if !event.kind.is_access() {
                let _ = tx.send(event.paths);
            }
        }
    })
    .map_err(err)?;
    let mut watched: HashSet<String> = HashSet::new();
    let mut changed: HashSet<PathBuf> = HashSet::new();
    loop {
        match rx.recv_timeout(Duration::from_secs(3)) {
            Ok(paths) => {
                changed.extend(paths);
                continue;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(e) => return Err(err(e)),
        }
        let library = app.state::<Library>();
        let folders = library.folders()?;
        watched.retain(|f| {
            let keep = folders.contains(f);
            if !keep {
                let _ = watcher.unwatch(Path::new(f));
            }
            keep
        });
        for f in &folders {
            if !watched.contains(f) && watcher.watch(Path::new(f), RecursiveMode::Recursive).is_ok() {
                watched.insert(f.clone());
            }
        }
        let mut updated = false;
        for f in folders.iter().filter(|f| changed.iter().any(|p| p.starts_with(f))) {
            match library.scan(f) {
                Ok(()) => updated = true,
                Err(e) => log::warn!("scan otomatis gagal: {e}"),
            }
        }
        changed.clear();
        if updated {
            let _ = app.emit("library-changed", ());
        }
    }
}
#[cfg(test)]
mod playlist_tests {
    use super::*;
    #[test]
    fn create_reorder_delete() {
        let root = std::env::temp_dir().join(format!("lyb-playlist-{}", std::process::id()));
        let lib = Library::open(&root).unwrap();
        lib.create_playlist("Santai").unwrap();
        let id = lib.list_playlists().unwrap()[0].id;
        lib.set_playlist(id, &["a".into(), "b".into()]).unwrap();
        lib.set_playlist(id, &["b".into(), "a".into()]).unwrap();
        assert_eq!(lib.list_playlists().unwrap()[0].paths, ["b", "a"]);
        lib.delete_playlist(id).unwrap();
        assert!(lib.list_playlists().unwrap().is_empty());
        std::fs::remove_dir_all(root).unwrap();
    }
}

fn parse_playlist(text: &str, pls: bool, base: &Path) -> Vec<String> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter_map(|line| {
            if pls {
                let (key, value) = line.split_once('=')?;
                key.to_ascii_lowercase().starts_with("file").then_some(value)
            } else {
                (!line.is_empty() && !line.starts_with('#')).then_some(line)
            }
        })
        .map(|entry| {
            let entry = if cfg!(windows) { entry.replace('/', "\\") } else { entry.to_string() };
            base.join(entry).to_string_lossy().into_owned()
        })
        .collect()
}
impl Library {
    fn import_playlist(&self, name: &str, paths: &[String]) -> Result<(), String> {
        let id = {
            let db = self.0.lock().map_err(err)?;
            db.execute("INSERT INTO playlists (name) VALUES (?1)", [name]).map_err(err)?;
            db.last_insert_rowid()
        };
        self.set_playlist(id, paths)
    }
}
#[tauri::command]
pub async fn playlist_import(app: tauri::AppHandle, library: State<'_, Library>) -> Result<(), String> {
    let Some(file) = app.dialog().file().add_filter("Playlist", &["m3u", "m3u8", "pls"]).blocking_pick_file() else {
        return Ok(());
    };
    let file = file.into_path().map_err(err)?;
    let text = String::from_utf8_lossy(&std::fs::read(&file).map_err(err)?).into_owned();
    let pls = file.extension().is_some_and(|e| e.eq_ignore_ascii_case("pls"));
    let mut paths = parse_playlist(&text, pls, file.parent().unwrap_or(Path::new("")));
    paths.retain(|p| crate::commands::is_media(p));
    if paths.is_empty() {
        return Err("Tidak ada file media yang ditemukan di playlist".into());
    }
    library.import_playlist(&file.file_stem().unwrap_or_default().to_string_lossy(), &paths)
}
#[tauri::command]
pub async fn playlist_export(app: tauri::AppHandle, library: State<'_, Library>, id: i64) -> Result<(), String> {
    let list = library.list_playlists()?.into_iter().find(|p| p.id == id).ok_or("Playlist tidak ditemukan")?;
    let name: String = list.name.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).collect();
    let Some(file) = app.dialog().file()
        .add_filter("Playlist M3U8", &["m3u8"])
        .set_file_name(format!("{name}.m3u8"))
        .blocking_save_file()
    else {
        return Ok(());
    };
    let text = format!("#EXTM3U\n{}\n", list.paths.join("\n"));
    std::fs::write(file.into_path().map_err(err)?, text).map_err(err)
}
#[cfg(test)]
mod m3u_tests {
    use super::*;
    #[test]
    fn parses_m3u_and_pls() {
        let base = Path::new("music");
        let expected = vec![base.join("a.mp3").to_string_lossy().into_owned()];
        assert_eq!(parse_playlist("\u{feff}#EXTM3U\r\n#EXTINF:1,A\r\na.mp3\r\n", false, base), expected);
        assert_eq!(parse_playlist("[playlist]\nFile1=a.mp3\nTitle1=A\n", true, base), expected);
    }
}

impl Library {
    fn backup(&self, target: &Path) -> Result<(), String> {
        let temp = target.with_extension("tmp");
        if temp.exists() {
            std::fs::remove_file(&temp).map_err(err)?;
        }
        let text = temp.to_str().ok_or("Nama file tidak didukung")?;
        self.exec("VACUUM INTO ?1", text)?;
        std::fs::rename(&temp, target).map_err(err)
    }
    /// Replaces the library with a backup. Nothing changes if any step fails.
    fn restore(&self, source: &Path) -> Result<(), String> {
        if !source.is_file() {
            return Err("File backup tidak ditemukan".into());
        }
        let mut db = self.0.lock().map_err(err)?;
        db.execute("ATTACH DATABASE ?1 AS src", [source.to_str().ok_or("Nama file tidak didukung")?]).map_err(err)?;
        let result = (|| {
            let version: i64 = db.query_row("PRAGMA src.user_version", [], |r| r.get(0)).map_err(err)?;
            if version != 2 {
                return Err("Bukan file backup LYBMEDIA yang cocok".to_string());
            }
            let tx = db.transaction().map_err(err)?;
            for table in ["media_folders", "media_items", "playlists", "playlist_items"] {
                tx.execute_batch(&format!("DELETE FROM main.{table}; INSERT INTO main.{table} SELECT * FROM src.{table};"))
                    .map_err(err)?;
            }
            tx.commit().map_err(err)
        })();
        db.execute_batch("DETACH DATABASE src").map_err(err)?;
        result
    }
}
#[tauri::command]
pub async fn library_backup(app: tauri::AppHandle, library: State<'_, Library>) -> Result<(), String> {
    let Some(file) = app.dialog().file().add_filter("Backup LYBMEDIA", &["db"]).set_file_name("lybmedia-backup.db").blocking_save_file() else {
        return Ok(());
    };
    library.backup(&file.into_path().map_err(err)?)
}
#[tauri::command]
pub async fn library_restore(app: tauri::AppHandle, library: State<'_, Library>) -> Result<(), String> {
    let Some(file) = app.dialog().file().add_filter("Backup LYBMEDIA", &["db"]).blocking_pick_file() else {
        return Ok(());
    };
    library.restore(&file.into_path().map_err(err)?)
}
#[cfg(test)]
mod backup_tests {
    use super::*;
    #[test]
    fn backup_and_restore() {
        let root = std::env::temp_dir().join(format!("lyb-backup-{}", std::process::id()));
        let lib = Library::open(&root).unwrap();
        lib.create_playlist("Santai").unwrap();
        let file = root.join("cadangan.db");
        lib.backup(&file).unwrap();
        lib.backup(&file).unwrap();
        let id = lib.list_playlists().unwrap()[0].id;
        lib.delete_playlist(id).unwrap();
        lib.restore(&file).unwrap();
        assert_eq!(lib.list_playlists().unwrap().len(), 1);
        std::fs::write(root.join("rusak.db"), "bukan database").unwrap();
        assert!(lib.restore(&root.join("rusak.db")).is_err());
        assert_eq!(lib.list_playlists().unwrap().len(), 1);
        std::fs::remove_dir_all(root).unwrap();
    }
}
