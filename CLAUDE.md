# Rules
- Stack: Tauri 2, Rust, Svelte + TypeScript, Vite, libmpv, SQLite. Do not replace without approval.
- Never present unimplemented features as working. No fake data.
- Inspect before modifying. Small, logical commits.
- Frontend never talks to libmpv directly; the backend is the source of truth.
- No telemetry. Confirm destructive actions. Never auto-delete user files.
- Do not claim Windows behavior or performance without testing or measuring it.
- Do not start Phase 2 without the owner's approval.
- Verify: npm run check, npm run build, cargo test --manifest-path src-tauri/Cargo.toml
