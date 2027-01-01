use crate::engine::controller::{Controller, Status};
use serde::Serialize;
use std::sync::Mutex;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

#[derive(Serialize)]
pub struct AppInfo {
    name: &'static str,
    version: &'static str,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo { name: "LYBMEDIA", version: env!("CARGO_PKG_VERSION") }
}

#[derive(Default)]
pub struct Player(Mutex<Option<Controller>>, Mutex<crate::engine::session::Store>);
impl Player {
    pub fn open(&self, dir: &std::path::Path) {
        if let Ok(mut store) = self.1.lock() {
            store.open(dir);
        }
    }
}

fn pick_media(app: &tauri::AppHandle) -> Result<Vec<String>, String> {
    let audio = &["mp3", "flac", "wav", "aac", "m4a", "ogg", "opus", "wma", "aiff", "aif"];
    let video = &["mp4", "mkv", "avi", "mov", "wmv", "webm", "mpg", "mpeg", "ts"];
    let all = &["mp3", "flac", "wav", "aac", "m4a", "ogg", "opus", "wma", "aiff", "aif", "mp4", "mkv", "avi", "mov", "wmv", "webm", "mpg", "mpeg", "ts"];
    let Some(files) = app.dialog().file()
        .add_filter("Semua media", all)
        .add_filter("Audio", audio)
        .add_filter("Video", video)
        .blocking_pick_files()
    else {
        return Ok(Vec::new());
    };
    files.into_iter()
        .map(|f| f.into_path().map_err(|e| e.to_string())?.to_str().map(str::to_string).ok_or_else(|| "Nama file tidak didukung".into()))
        .collect()
}

fn with_player<T>(player: &State<'_, Player>, create: bool, f: impl FnOnce(&mut Controller) -> Result<T, String>) -> Result<Option<T>, String> {
    let mut slot = player.0.lock().map_err(|e| e.to_string())?;
    if slot.is_none() {
        let mut store = player.1.lock().map_err(|e| e.to_string())?;
        if create || !store.saved.items.is_empty() {
            let mut controller = Controller::new(&[])?;
            if let Err(e) = controller.restore(store.saved.clone()) {
                log::warn!("gagal memulihkan sesi: {e}");
            }
            store.touch();
            *slot = Some(controller);
        }
    }
    slot.as_mut().map(f).transpose()
}

#[tauri::command]
pub async fn player_open(app: tauri::AppHandle, player: State<'_, Player>) -> Result<(), String> {
    let paths = pick_media(&app)?;
    if !paths.is_empty() { with_player(&player, true, |c| c.open_many(paths))?; }
    Ok(())
}

#[tauri::command]
pub async fn player_add(app: tauri::AppHandle, player: State<'_, Player>) -> Result<(), String> {
    let paths = pick_media(&app)?;
    if !paths.is_empty() { with_player(&player, true, |c| c.enqueue_many(paths))?; }
    Ok(())
}

#[tauri::command]
pub fn player_toggle(player: State<'_, Player>) -> Result<(), String> {
    with_player(&player, false, Controller::toggle)?; Ok(())
}

#[tauri::command]
pub fn player_next(player: State<'_, Player>) -> Result<(), String> {
    with_player(&player, false, Controller::next)?; Ok(())
}

#[tauri::command]
pub fn player_prev(player: State<'_, Player>) -> Result<(), String> {
    with_player(&player, false, Controller::previous)?; Ok(())
}

#[tauri::command]
pub fn player_toggle_shuffle(player: State<'_, Player>) -> Result<(), String> {
    with_player(&player, false, |c| { c.toggle_shuffle(); Ok(()) })?; Ok(())
}

#[tauri::command]
pub fn player_cycle_repeat(player: State<'_, Player>) -> Result<(), String> {
    with_player(&player, false, |c| { c.cycle_repeat(); Ok(()) })?; Ok(())
}

#[tauri::command]
pub fn player_seek(player: State<'_, Player>, seconds: f64) -> Result<(), String> {
    with_player(&player, false, |c| c.seek(seconds))?; Ok(())
}

#[tauri::command]
pub fn player_volume(player: State<'_, Player>, volume: f64) -> Result<(), String> {
    with_player(&player, false, |c| c.volume(volume))?; Ok(())
}

#[tauri::command]
pub fn player_status(player: State<'_, Player>, library: State<'_, crate::library::Library>) -> Result<Status, String> {
    let Some((status, played, session)) = with_player(&player, false, |c| {
        let status = c.poll_status()?;
        Ok((status, c.take_play(), c.session()))
    })?
    else {
        return Ok(Status::default());
    };
    if let Err(e) = player.1.lock().map_err(|e| e.to_string())?.save(session) {
        log::warn!("gagal menyimpan sesi: {e}");
    }
    if let Some(path) = played {
        library.record_play(&path)?;
        library.set_duration(&path, status.duration)?;
    }
    Ok(status)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn app_info_has_name_and_version() {
        let info = app_info();
        assert_eq!(info.name, "LYBMEDIA");
        assert!(!info.version.is_empty());
    }
}

pub(crate) fn is_media(path: &str) -> bool {
    const EXT: &[&str] = &["mp3", "flac", "wav", "aac", "m4a", "ogg", "opus", "wma", "aiff", "aif", "mp4", "mkv", "avi", "mov", "wmv", "webm", "mpg", "mpeg", "ts"];
    let path = std::path::Path::new(path);
    path.is_file()
        && path.extension().and_then(|e| e.to_str()).is_some_and(|e| EXT.contains(&e.to_ascii_lowercase().as_str()))
}

#[tauri::command]
pub fn player_drop(player: State<'_, Player>, paths: Vec<String>) -> Result<(), String> {
    let media: Vec<String> = paths.into_iter().filter(|p| is_media(p)).collect();
    if media.is_empty() {
        return Err("Tidak ada file media yang didukung".into());
    }
    with_player(&player, true, |c| c.open_many(media))?;
    Ok(())
}

#[tauri::command]
pub fn player_queue(player: State<'_, Player>) -> Result<Vec<crate::engine::queue::QueueItem>, String> {
    Ok(with_player(&player, false, |c| Ok(c.queue_list()))?.unwrap_or_default())
}

#[tauri::command]
pub fn player_jump(player: State<'_, Player>, index: usize) -> Result<(), String> {
    with_player(&player, false, |c| c.jump(index))?;
    Ok(())
}

#[tauri::command]
pub fn player_remove(player: State<'_, Player>, index: usize) -> Result<(), String> {
    with_player(&player, false, |c| c.remove(index))?;
    Ok(())
}

#[tauri::command]
pub async fn player_track(player: State<'_, Player>) -> Result<crate::metadata::Track, String> {
    let list = with_player(&player, false, |c| Ok(c.queue_list()))?.unwrap_or_default();
    Ok(list.iter().find(|i| i.current).map(|i| crate::metadata::read(&i.path)).unwrap_or_default())
}

#[tauri::command]
pub fn player_play_list(player: State<'_, Player>, paths: Vec<String>, start: usize) -> Result<(), String> {
    with_player(&player, true, |c| c.play_list(paths, start))?;
    Ok(())
}

#[tauri::command]
pub fn player_speed(player: State<'_, Player>, speed: f64) -> Result<(), String> {
    with_player(&player, false, |c| c.speed(speed))?;
    Ok(())
}
#[tauri::command]
pub fn player_mute(player: State<'_, Player>) -> Result<(), String> {
    with_player(&player, false, Controller::toggle_mute)?;
    Ok(())
}

#[tauri::command]
pub fn player_eq_set(player: State<'_, Player>, gains: Vec<f64>) -> Result<(), String> {
    with_player(&player, true, |c| c.equalizer(gains))?;
    Ok(())
}
#[tauri::command]
pub fn player_eq_get(player: State<'_, Player>) -> Result<Vec<f64>, String> {
    Ok(with_player(&player, true, |c| Ok(c.equalizer_gains()))?.unwrap_or_default())
}

#[tauri::command]
pub fn player_audio(player: State<'_, Player>) -> Result<Option<crate::engine::controller::AudioSettings>, String> {
    with_player(&player, true, |c| Ok(c.audio_settings()))
}
#[tauri::command]
pub fn player_set_device(player: State<'_, Player>, name: String) -> Result<(), String> {
    with_player(&player, true, |c| c.set_device(&name))?;
    Ok(())
}
#[tauri::command]
pub fn player_set_replaygain(player: State<'_, Player>, mode: String) -> Result<(), String> {
    with_player(&player, true, |c| c.set_replaygain(&mode))?;
    Ok(())
}

/// Play/pause, next and previous keys on the keyboard.
pub fn media_keys(app: &tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    use tauri_plugin_global_shortcut::{Builder, Code, GlobalShortcutExt, Shortcut, ShortcutState};
    let plugin = Builder::new()
        .with_handler(|app, shortcut, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            let player = app.state::<Player>();
            let result = match shortcut.key {
                Code::MediaPlayPause => with_player(&player, false, Controller::toggle),
                Code::MediaTrackNext => with_player(&player, false, Controller::next),
                Code::MediaTrackPrevious => with_player(&player, false, Controller::previous),
                _ => return,
            };
            if let Err(e) = result {
                log::warn!("tombol media gagal: {e}");
            }
        })
        .build();
    app.plugin(plugin).map_err(|e| e.to_string())?;
    for code in [Code::MediaPlayPause, Code::MediaTrackNext, Code::MediaTrackPrevious] {
        if let Err(e) = app.global_shortcut().register(Shortcut::new(None, code)) {
            log::warn!("tombol media sudah dipakai aplikasi lain: {e}");
        }
    }
    Ok(())
}

fn lrc_path(media: &str) -> Result<std::path::PathBuf, String> {
    if !is_media(media) {
        return Err("File media tidak ditemukan".into());
    }
    Ok(std::path::Path::new(media).with_extension("lrc"))
}
#[tauri::command]
pub fn lyrics_load(path: String) -> Result<Option<String>, String> {
    match std::fs::read(lrc_path(&path)?) {
        Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).trim_start_matches('\u{feff}').to_string())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
#[tauri::command]
pub fn lyrics_save(path: String, text: String) -> Result<(), String> {
    if text.trim().is_empty() {
        return Err("Lirik kosong, tidak disimpan".into());
    }
    std::fs::write(lrc_path(&path)?, text).map_err(|e| e.to_string())
}
#[cfg(test)]
mod lyrics_tests {
    use super::*;
    #[test]
    fn saves_next_to_the_song() {
        let song = std::env::temp_dir().join(format!("lyb-lirik-{}.mp3", std::process::id()));
        std::fs::write(&song, "x").unwrap();
        let path = song.to_str().unwrap().to_string();
        assert_eq!(lyrics_load(path.clone()).unwrap(), None);
        lyrics_save(path.clone(), "[00:01.00]halo".into()).unwrap();
        assert_eq!(lyrics_load(path.clone()).unwrap().as_deref(), Some("[00:01.00]halo"));
        assert!(lyrics_save(path, "  ".into()).is_err());
        std::fs::remove_file(song.with_extension("lrc")).unwrap();
        std::fs::remove_file(song).unwrap();
    }
}

#[tauri::command]
pub fn player_tracks(player: State<'_, Player>) -> Result<crate::engine::controller::TrackInfo, String> {
    let mut info = Default::default();
    with_player(&player, false, |c| {
        info = c.tracks();
        Ok(())
    })?;
    Ok(info)
}

#[tauri::command]
pub fn player_select_track(player: State<'_, Player>, kind: String, id: Option<i64>) -> Result<(), String> {
    with_player(&player, false, |c| c.select_track(&kind, id))?;
    Ok(())
}

#[tauri::command]
pub fn player_sub_delay(player: State<'_, Player>, seconds: f64) -> Result<(), String> {
    with_player(&player, false, |c| c.sub_delay(seconds))?;
    Ok(())
}

#[tauri::command]
pub async fn player_add_subtitle(app: tauri::AppHandle, player: State<'_, Player>) -> Result<(), String> {
    use tauri_plugin_dialog::DialogExt;
    let Some(file) = app.dialog().file().add_filter("Subtitle", &["srt", "ass", "ssa", "vtt"]).blocking_pick_file() else {
        return Ok(());
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let path = path.to_string_lossy().into_owned();
    with_player(&player, false, |c| c.add_subtitle(&path))?;
    Ok(())
}

/// Files from "Open with" or a double click. Explorer starts one process per selected file.
pub fn open_files(app: &tauri::AppHandle, args: Vec<String>, cwd: &str) {
    use tauri::Manager;
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let paths: Vec<String> = args.iter()
        .map(|a| std::path::Path::new(cwd).join(a).to_string_lossy().into_owned())
        .filter(|p| is_media(p))
        .collect();
    if paths.is_empty() {
        return;
    }
    let Ok(mut last) = LAST.lock() else { return };
    let more = last.is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(1500));
    *last = Some(std::time::Instant::now());
    let player = app.state::<Player>();
    if let Err(e) = with_player(&player, true, |c| if more { c.enqueue_many(paths) } else { c.open_many(paths) }) {
        log::warn!("gagal membuka file: {e}");
    }
}

#[tauri::command]
pub fn window_mini(window: tauri::WebviewWindow, on: bool) -> Result<(), String> {
    static BEFORE: Mutex<Option<(tauri::PhysicalSize<u32>, bool)>> = Mutex::new(None);
    let mut before = BEFORE.lock().map_err(|e| e.to_string())?;
    let text = |e: tauri::Error| e.to_string();
    if on {
        let maximized = window.is_maximized().map_err(text)?;
        if maximized {
            window.unmaximize().map_err(text)?;
        }
        *before = Some((window.inner_size().map_err(text)?, maximized));
        window.set_size(tauri::LogicalSize::new(400.0, 240.0)).map_err(text)?;
    } else if let Some((size, maximized)) = before.take() {
        window.set_size(size).map_err(text)?;
        if maximized {
            window.maximize().map_err(text)?;
        }
    }
    window.set_always_on_top(on).map_err(text)
}

/// Runs in Rust so playback continues correctly while the window is minimized.
pub fn watch_player(app: tauri::AppHandle) {
    use tauri::Manager;
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(500));
        if let Err(e) = with_player(&app.state::<Player>(), false, Controller::advance) {
            log::warn!("gagal lanjut ke lagu berikutnya: {e}");
        }
        if let Err(e) = player_status(app.state(), app.state()) {
            log::warn!("gagal memperbarui status: {e}");
        }
    });
}

#[tauri::command]
pub fn window_card(window: tauri::WebviewWindow, on: bool, width: f64, height: f64) -> Result<(), String> {
    use tauri::Manager;
    static BEFORE: Mutex<Option<(tauri::PhysicalSize<u32>, bool)>> = Mutex::new(None);
    let mut before = BEFORE.lock().map_err(|e| e.to_string())?;
    let text = |e: tauri::Error| e.to_string();
    if on {
        if before.is_none() {
            let maximized = window.is_maximized().map_err(text)?;
            if maximized {
                window.unmaximize().map_err(text)?;
            }
            *before = Some((window.inner_size().map_err(text)?, maximized));
        }
        window.set_decorations(false).map_err(text)?;
        window.set_shadow(false).map_err(text)?;
        window.set_min_size(None::<tauri::LogicalSize<f64>>).map_err(text)?;
        window.set_size(tauri::LogicalSize::new(width, height)).map_err(text)?;
        window.set_resizable(false).map_err(text)?;
    } else if let Some((size, maximized)) = before.take() {
        window.set_resizable(true).map_err(text)?;
        window.set_decorations(true).map_err(text)?;
        window.set_shadow(true).map_err(text)?;
        window.set_size(size).map_err(text)?;
        let config = window.app_handle().config().app.windows.first();
        if let Some((Some(w), Some(h))) = config.map(|c| (c.min_width, c.min_height)) {
            window.set_min_size(Some(tauri::LogicalSize::new(w, h))).map_err(text)?;
        }
        if maximized {
            window.maximize().map_err(text)?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn window_drag(window: tauri::WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn window_minimize(window: tauri::WebviewWindow) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn window_close(window: tauri::WebviewWindow) -> Result<(), String> {
    window.close().map_err(|e| e.to_string())
}
