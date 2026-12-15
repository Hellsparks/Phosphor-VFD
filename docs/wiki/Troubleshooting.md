# Troubleshooting

**`modprobe: FATAL: Module uinput not found`**
The kernel was updated but not rebooted yet, so `/lib/modules` has no folder for the running
kernel. Reboot and try again.

**LINK page says "Joystick output unavailable" (Linux)**
The udev rule is missing or you have not logged out since installing it.
`ls -l /dev/uinput` should end in `+` and `getfacl /dev/uinput` should list your user.
See [[Install on Linux|Install-Linux]].

**LINK page says "Joystick output unavailable" (Windows)**
Install vJoy 2.2.2.0 and enable device 1 in *Configure vJoy*, then restart Phosphor.

**The phone cannot connect**
Same network? Port 7766 open on the PC's firewall? Try the Tailscale link instead.

**"AWAITING APPROVAL" on the phone**
Approve it in the host window (DEVICES). `vfd-headless` does not ask.

**Panel shows "REJECTED"**
The device was denied or forgotten. Scan the QR again and approve it.

**The game does not react**
Bind the control in the game first (TEST page, use the delay). Star Citizen keeps joystick
binds per device; if you re-installed, check that the game still lists "Phosphor VFD".

**SC lamps stay dark / LINK says GAME NOT REPORTING**
The game's telemetry is off. See [[Star Citizen feedback|Star-Citizen-Feedback]]. It may also
have been removed or changed by a patch.
