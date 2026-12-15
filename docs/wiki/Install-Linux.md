# Install on Linux

The virtual joystick is made through `/dev/uinput`. Your desktop session needs access to it,
which a small udev rule gives (it uses systemd's `uaccess` tag, see
[70-uaccess.rules](https://github.com/systemd/systemd/blob/main/rules.d/70-uaccess.rules.in)).

## Arch, CachyOS, EndeavourOS (recommended)

```fish
git clone https://github.com/Hellsparks/Phosphor-VFD.git
cd Phosphor-VFD/packaging/arch; and makepkg -si
```

This builds `main` and installs `phosphor-vfd`, `vfd-headless`, a menu entry, the udev rule and
the uinput autoload. Log out and back in once.

## Debian, Ubuntu, Mint

Download the `.deb` from [Releases](https://github.com/Hellsparks/Phosphor-VFD/releases) and
install it. It ships the udev rule. Log out and back in once.

## AppImage (any distro)

Download the `.AppImage` from [Releases](https://github.com/Hellsparks/Phosphor-VFD/releases).
An AppImage cannot install system files, so add the rule once yourself (fish shown, works in bash too):

```fish
curl -LO https://raw.githubusercontent.com/Hellsparks/Phosphor-VFD/main/packaging/linux/70-phosphor-vfd.rules
curl -LO https://raw.githubusercontent.com/Hellsparks/Phosphor-VFD/main/packaging/linux/phosphor-vfd-uinput.conf
sudo cp 70-phosphor-vfd.rules /etc/udev/rules.d/
sudo cp phosphor-vfd-uinput.conf /etc/modules-load.d/
sudo modprobe uinput
sudo udevadm control --reload-rules; and sudo udevadm trigger
chmod +x Phosphor*.AppImage
```

Log out and back in. `ls -l /dev/uinput` should end in `+` (an ACL for your user).

## Check it

Start Phosphor VFD from the menu. The LINK page should show **JOYSTICK: Phosphor VFD**.
In a joystick tester (`jstest-gtk`) the TEST page lights the buttons you press.

Running Star Citizen through Wine/Proton? The game sees the joystick like any other one.
If it does not, see [[Troubleshooting]].
