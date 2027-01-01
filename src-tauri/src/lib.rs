mod commands;
mod engine;
mod library;
mod metadata;
mod tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(commands::Player::default())
        .plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            commands::open_files(app, args, &cwd);
            if let Some(w) = tauri::Manager::get_webview_window(app, "main") {
                let _ = w.unminimize();
                let _ = w.show();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![visualizer::visualizer_levels, commands::window_card, commands::window_drag, commands::window_minimize, commands::window_close, commands::window_mini, 
                        commands::app_info,
            commands::player_open,
            commands::player_add,
            commands::player_toggle,
            commands::player_next,
            commands::player_prev,
            commands::player_toggle_shuffle,
            commands::player_cycle_repeat,
            commands::player_seek,
            commands::player_volume,
            commands::player_speed,
            commands::player_mute,
            commands::lyrics_load,
            commands::lyrics_save,
            commands::player_eq_set,
            commands::player_eq_get,
            commands::player_audio,
            commands::player_set_device,
            commands::player_set_replaygain,
            commands::player_status,
            commands::player_play_list,
            library::library_add_folder,
            library::library_rescan,
            library::library_items,
            library::library_folders,
            library::library_remove_folder,
            library::library_favorite,
            library::library_cover,
            library::playlists,
            library::playlist_create,
            library::playlist_delete,
            library::playlist_set,
            library::playlist_import,
            library::playlist_export,
            library::library_backup,
            library::library_restore,
            commands::player_track,
            commands::player_queue,
            commands::player_jump,
            commands::player_remove,
            commands::player_drop,
            commands::player_tracks,
            commands::player_select_track,
            commands::player_sub_delay,
            commands::player_add_subtitle,
        ])
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            {
                use tauri::Manager;
                let dir = app.path().app_data_dir()?;
                app.manage(library::Library::open(&dir)?);
                app.state::<commands::Player>().open(&dir);
                library::watch(app.handle().clone());
            }
            if let Err(e) = commands::media_keys(app.handle()) {
                log::warn!("tombol media tidak aktif: {e}");
            }
            tray::setup(app)?;
            let args = std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect();
            commands::open_files(app.handle(), args, "");
            commands::watch_player(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
mod visualizer;
