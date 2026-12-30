# Build

## Development (GitHub Codespaces, Ubuntu 24.04)
Requires Rust (rustup) and: libwebkit2gtk-4.1-dev librsvg2-dev libayatana-appindicator3-dev libxdo-dev libssl-dev build-essential

    npm install
    npm run dev

The browser preview is not the Windows app.

## Windows installer
GitHub: Actions > Build Windows > Run workflow. Download the artifact `lybmedia-installer`.
The installer is unsigned, so SmartScreen may warn (More info > Run anyway).

libmpv: loaded at runtime. The Windows workflow downloads libmpv-2.dll and bundles it in the installer.
