use serde::Serialize;

#[derive(Serialize)]
pub struct AppInfo {
    name: &'static str,
    version: &'static str,
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo { name: "LYBMEDIA", version: env!("CARGO_PKG_VERSION") }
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

use crate::engine::controller::{Controller, Status};
use std::sync::Mutex;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
pub struct Player(Mutex<Option<Controller>>);

#[tauri::command]
pub async fn player_open(app: tauri::AppHandle, player: State<'_, Player>) -> Result<(), String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Semua media", &["mp3", "flac", "wav", "aac", "m4a", "ogg", "opus", "wma", "aiff", "aif", "mp4", "mkv", "avi", "mov", "wmv", "webm", "mpg", "mpeg", "ts"])
        .add_filter("Audio", &["mp3", "flac", "wav", "aac", "m4a", "ogg", "opus", "wma", "aiff", "aif"])
        .add_filter("Video (suara saja)", &["mp4", "mkv", "avi", "mov", "wmv", "webm", "mpg", "mpeg", "ts"])
        .blocking_pick_file();
    let Some(file) = picked else { return Ok(()) };
    let file = file.into_path().map_err(|e| e.to_string())?;
    let path = file.to_str().ok_or("Nama file tidak didukung")?;
    let mut slot = player.0.lock().map_err(|e| e.to_string())?;
    if slot.is_none() {
        *slot = Some(Controller::new(&[])?);
    }
    slot.as_mut().ok_or("Pemutar belum siap")?.open(path)
}

#[tauri::command]
pub fn player_toggle(player: State<'_, Player>) -> Result<(), String> {
    match player.0.lock().map_err(|e| e.to_string())?.as_mut() {
        Some(controller) => controller.toggle(),
        None => Ok(()),
    }
}

#[tauri::command]
pub fn player_status(player: State<'_, Player>) -> Result<Status, String> {
    let slot = player.0.lock().map_err(|e| e.to_string())?;
    Ok(slot.as_ref().map(Controller::status).unwrap_or_default())
}

#[tauri::command]
pub fn player_seek(player: State<'_, Player>, seconds: f64) -> Result<(), String> {
    match player.0.lock().map_err(|e| e.to_string())?.as_mut() {
        Some(controller) => controller.seek(seconds),
        None => Ok(()),
    }
}

#[tauri::command]
pub fn player_volume(player: State<'_, Player>, volume: f64) -> Result<(), String> {
    match player.0.lock().map_err(|e| e.to_string())?.as_mut() {
        Some(controller) => controller.volume(volume),
        None => Ok(()),
    }
}
