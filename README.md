# Phosphor VFD

> **v2 (Rust + Tauri, virtual joystick) is in progress on this branch.** See [docs/v2.md](docs/v2.md). The text below describes v1.

A self-hosted GameGlass replacement for Star Citizen. Runs a local web server on your gaming PC; your phone, tablet, or second screen loads a touch panel of buttons and sliders that fire keystrokes into the game.

## Features

- **Touch panels** — tap buttons, toggle switches, hold keys, drag sliders
- **Layout editor** — drag-and-drop canvas to build your own panels, export as `.schelm`
- **Module system** — import/export `.schelm` ZIP modules; share panels with friends
- **SC keybind import** — import your `layout_exported.xml` so buttons resolve to your actual keys
- **PWA** — installs to home screen on Android and iOS for fullscreen use
- **Tools tab** — embedded Cornerstone Universal Item Finder
- **Cross-platform** — Linux (evdev/uinput) and Windows (pynput) input backends

## Quick start

**Requirements:** Node 20+, Python 3.11+, npm

```bash
# 1. Install dependencies
npm install
npm run install:input      # creates input/.venv and installs python deps

# 2. Build the frontend
npm run build

# 3. Start the server (serves app + API + fires keystrokes)
npm run dev -w server
```

Open `http://localhost:8443` in a browser, or `http://<your-LAN-IP>:8443` on your phone.

### Linux — uinput access

```bash
sudo usermod -aG input $USER   # log out and back in after this
```

### Firewall

```bash
sudo ufw allow 8443/tcp        # open for LAN access from phone/tablet
```

## Development

```bash
npm run dev          # Vite dev server (:5173) + Express server (:8443) concurrently
```

## Packaging (Tauri)

```bash
cd app && npx tauri build      # produces AppImage (Linux) + .exe/.msi (Windows)
```

## Module format

Panels are `.schelm` files — ZIP archives containing `module.json` (layout + bindings), optional `theme.css`, and `assets/`. See `skills/schelm-layout/SKILL.md` for the authoring spec.

## Project structure

```
app/          Vite + React frontend (controller PWA + layout editor)
server/       Express backend (API, module library, keybind index)
input/        Python input sidecar (keypress.py)
skills/       Companion authoring skill for .schelm modules
```
