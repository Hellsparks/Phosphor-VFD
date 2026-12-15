# Host app

The host is a small window and tray icon. Closing the window keeps it running in the tray.

| Page | What it does |
|---|---|
| LINK | Status, pairing QR codes, one-click Tailscale HTTPS, Star Citizen link state |
| TEST | Fire any button, axis, hat or key combo, with an optional 3 s or 5 s delay |
| EDIT | The layout editor (see [[Editor and modules|Editor-and-Modules]]) |
| MODULES | Import, export and switch modules |
| DEVICES | Approve, deny and forget panels |

## Binding controls in the game

Game bind screens wait for the next input. Use the delay so you have time to click:

1. On TEST (or in the editor, **TEST IN 3 S** on a selected control), pick the delay.
2. Click the control, then switch to the game and click its bind field.
3. The input arrives after the countdown and the game binds it.

Lit cells on TEST show what is held right now, so you can see latched toggles.

## Headless

`vfd-headless` runs the same server without a window (useful on a second machine or for testing).
It prints the pairing link and an editor link. `--dry-run` logs outputs instead of making devices.

```fish
vfd-headless --port 7766
env VFD_TELEMETRY=mock vfd-headless --dry-run
```

## Updates

The host checks GitHub for a newer release shortly after it starts and every 6 hours.
**CHECK FOR UPDATES** in the footer checks now.

- **Windows and AppImage**: the popup offers UPDATE AND RESTART. The download is checked against
  the project's signing key before it is installed.
- **makepkg and .deb**: the popup links to the release; update the same way you installed
  (`makepkg -si` again, or the new `.deb`).

LATER hides the popup until the next version.
