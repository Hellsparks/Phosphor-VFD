# Pairing and HTTPS

## Pair a device

The LINK page shows QR codes. Scan one with the phone or tablet camera. The link holds an
access key (`?k=...`). The first time a new device connects, the host window pops up and asks
you to **approve** it. Approved devices are remembered; manage them on the DEVICES page.
Forgetting a device disconnects it at once.

Lost the link? Open the LINK page again, or run `vfd-headless`, which prints it.

## Plain LAN or HTTPS?

Plain `http://` on your home network works for pressing buttons. Two things need HTTPS:
installing the panel to the home screen (fullscreen, no browser bars) and keeping the screen
awake.

## HTTPS with Tailscale

If you use [Tailscale](https://tailscale.com):

1. Turn on [HTTPS certificates](https://tailscale.com/kb/1153/enabling-https) for your tailnet
   in the Tailscale admin console.
2. Press **ENABLE HTTPS** on the LINK page. It runs
   [`tailscale serve --bg 7766`](https://tailscale.com/kb/1312/serve) once.
3. Scan the Tailscale QR code. Add to Home Screen.

This also works away from home, over your tailnet.

## Ports

The host listens on TCP **7766**. Open it on your firewall for the LAN if needed, e.g. on
KDE with firewalld: `sudo firewall-cmd --add-port=7766/tcp --permanent; and sudo firewall-cmd --reload`.

## Where things are stored

`~/.config/phosphor-vfd` on Linux, `%APPDATA%\phosphor-vfd` on Windows: the access key,
`devices.json`, the module library and the cached Star Citizen schema. The app and
`vfd-headless` share it.
