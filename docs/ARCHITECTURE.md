# Architecture

## Exists
- src/app: navigation, links, theme, preferences, change log
- src/components: common UI and player bar (disabled)
- src/pages: Settings, About, Support, Updates
- src/styles: base styles and themes
- src-tauri/src/lib.rs: app setup and plugins (opener, log, single instance)
- src-tauri/src/commands.rs: Tauri commands
- src-tauri/src/tray.rs: system tray
- src-tauri/src/engine: queue and state with tests (not connected to UI or libmpv)

## Planned
- engine: mpv, controller, events
- library scanner, metadata, file watcher
- SQLite with migrations and repository layer
