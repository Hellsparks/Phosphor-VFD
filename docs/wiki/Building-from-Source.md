# Building from source

Needs Rust 1.85+ and Node 20+. On CachyOS/Arch: `sudo pacman -S --needed webkit2gtk-4.1 libayatana-appindicator`.

```fish
cd panel; and npm ci; and npm run build; and cd ..
cargo test --workspace --exclude phosphor-vfd
cargo run -p phosphor-vfd                                  # tray app
cargo run -p vfd-server --bin vfd-headless -- --dry-run    # no window, logs only
```

Windows must use the MSVC toolchain (`x86_64-pc-windows-msvc`); the `vjoy` crate does not
build on the GNU target.

## Layout

```
crates/vfd-core       module format, bindings, key table, WebSocket protocol
crates/vfd-output     OutputSink: uinput (Linux), vJoy + SendInput (Windows)
crates/vfd-server     axum server, binding engine, embedded panel, vfd-headless
crates/vfd-telemetry  Star Citizen telemetry client (read-only)
panel/                touch panel and editor (Vite + TypeScript, no framework)
host/                 Tauri 2 tray app
modules/              bundled modules
packaging/            PKGBUILD, udev rule, desktop file
docs/wiki/            this wiki (published by .github/workflows/wiki.yml)
skills/               AI skill for making themes and controls
```

## Add a control kind

One factory in `panel/src/controls/<kind>.ts`, one CSS file next to it imported in
`styles/index.css`, one line in `controls/index.ts`, the kind in `ControlKind` (both
`vfd-core/src/module.rs` and `panel/src/types.ts`) and the engine in `vfd-server/src/engine.rs`.
Add samples to `panel/src/styleguide.ts`. See `skills/phosphor-panels/SKILL.md`.

## Demo site

`npm run build:demo` in `panel/` builds the panel with a fake host in the page (`src/demo.ts`)
into `panel/dist-demo`. `.github/workflows/demo.yml` publishes it to GitHub Pages on every push
to `main` that touches the panel or modules.

## Joystick spike

```fish
cargo run -p vfd-output --example spike
```

Presses buttons 1–8, sweeps Z / Rx / Slider, circles hat 1 and taps F13. Check it in
`jstest-gtk` or `joy.cpl`.

## Releases

Pushing a tag like `v2.0.0` runs `.github/workflows/release.yml`: an AppImage and `.deb` on
Ubuntu 22.04 and an NSIS installer on Windows, into a draft GitHub release.

### Signing updates

The updater only installs files signed with the project's key. The release workflow reads it
from the repo secrets `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`; the
public half is `plugins.updater.pubkey` in `host/tauri.conf.json`. Losing the private key means
installed copies can no longer update themselves (they need one manual reinstall).

Shipping an update: bump the version in `Cargo.toml`, `host/tauri.conf.json` and
`panel/package.json`, push a tag `vX.Y.Z`, wait for the release workflow, then publish the
draft release. Installed copies read `latest.json` from the newest published release.
