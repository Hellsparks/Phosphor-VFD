# Phosphor VFD

Touch cockpit panels for Star Citizen and other flight and space sims. Your phone or tablet
becomes a VFD-style button deck; your gaming PC sees a **virtual joystick** (56 buttons,
8 axes, 2 hats) plus a keyboard, so you bind it in the game like any other stick. With Star
Citizen's telemetry on, switches, lamps and gauges show what the ship is really doing.

![Panel](docs/images/panel-ship-status.png)

**[Try the live demo](https://hellsparks.github.io/Phosphor-VFD/)** in your browser: the panel, the editor and every skin, with fake ship data.

- **Linux and Windows.** uinput on Linux (works with Wine/Proton), vJoy on Windows.
- **Pair by QR code**, approve new devices in the host window, optional HTTPS through Tailscale.
- **Layout editor** in the host and in any browser: drag, resize, bind, test with a countdown.
- **Game feedback**: gear, lights, IFCS modes, fuel, shields and more from Star Citizen.
- **Nine skins** inspired by ship makers, built on a layered CSS token framework.
- **Updates itself** (AppImage and Windows) when a new release is published.

## Install

| System | Get it |
|---|---|
| Arch / CachyOS | `cd packaging/arch; and makepkg -si` |
| Debian / Ubuntu | `.deb` from [Releases](https://github.com/Hellsparks/Phosphor-VFD/releases) |
| Any Linux | `.AppImage` from [Releases](https://github.com/Hellsparks/Phosphor-VFD/releases), plus the udev rule |
| Windows | vJoy 2.2.2.0, then the `-setup.exe` from [Releases](https://github.com/Hellsparks/Phosphor-VFD/releases) |

Step by step: [Install on Linux](https://github.com/Hellsparks/Phosphor-VFD/wiki/Install-Linux),
[Install on Windows](https://github.com/Hellsparks/Phosphor-VFD/wiki/Install-Windows).

## Use

1. Start Phosphor VFD and scan the QR code on the LINK page with your tablet.
2. Approve the device when the host asks.
3. Bind controls in the game: on the TEST page pick a 3 s delay, click, then click the game's bind field.

Everything else is in the **[wiki](https://github.com/Hellsparks/Phosphor-VFD/wiki)**: pairing
and HTTPS, the editor, every control and output, Star Citizen feedback, themes,
troubleshooting and building from source. The wiki source is in [`docs/wiki`](docs/wiki).

Which panel button fires which Star Citizen action: [Button and axis map](https://github.com/Hellsparks/Phosphor-VFD/wiki/Button-Map).
What changed: [CHANGELOG](CHANGELOG.md).

## Skins

![Skins](docs/images/skins.png)

Make your own: [Themes](https://github.com/Hellsparks/Phosphor-VFD/wiki/Themes). There is an
AI skill for themes, controls and modules in [`skills/phosphor-panels`](skills/phosphor-panels/SKILL.md),
and an [MCP server](https://github.com/Hellsparks/Phosphor-VFD/wiki/AI-Assistant-MCP) that lets an AI
assistant build panels from a screenshot, push them live and write a Star Citizen control profile.

## Build

```fish
cd panel; and npm ci; and npm run build; and cd ..
cargo run -p phosphor-vfd
```

Details: [Building from source](https://github.com/Hellsparks/Phosphor-VFD/wiki/Building-from-Source).

## License

GPL-3.0-or-later. Phosphor VFD is a fan project, not affiliated with or endorsed by Cloud
Imperium Games. Skins are original designs inspired by in-game manufacturers; no game art or
logos are used.
