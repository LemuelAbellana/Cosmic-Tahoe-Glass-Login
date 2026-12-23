# cosmic-tahoe-glass-login

A macOS-inspired login screen and lock screen for the [COSMIC desktop](https://github.com/pop-os/cosmic-epoch) on Pop!_OS 26.04.

![Login screen](docs/login.jpg)

![Lock screen](docs/lock.jpg)

It is a small patch on top of System76's own [cosmic-greeter](https://github.com/pop-os/cosmic-greeter). Only the look changes. The code that checks your password is untouched.

| Original | With this patch |
|---|---|
| ![Original COSMIC lock screen](docs/before.jpg) | ![Lock screen with this patch](docs/after.jpg) |

## What changes

- Large centered clock and date
- Round profile picture and a rounded, see-through password box
- Glass-style buttons for Suspend, Restart and Shut Down
- Accessibility, on-screen keyboard, keyboard layout, user and session menus in the top bar
- Your own wallpaper across the whole screen, with no panel in the middle

## Before you install

> [!WARNING]
> **This is an early, experimental project and may have bugs. Use it at your own risk.**
> It replaces the screen you log in with, so a bug could stop you from logging in normally. It comes with no warranty, as the [license](LICENSE) explains.

- Back up your important files.
- Read [If something goes wrong](#if-something-goes-wrong) and keep it open on your phone.
- Check that you can open a text login with `Ctrl`+`Alt`+`F3` and sign in there. You will need it if the login screen fails.
- Do not install it on a work computer, or on any computer you cannot afford to be locked out of.

It was made for the `cosmic-greeter` version named in [`UPSTREAM`](UPSTREAM). The installer stops if yours is different.

## Install

You need [Rust through rustup](https://rustup.rs) and these packages:

```sh
sudo apt install git git-lfs pkg-config libclang-dev libdav1d-dev libinput-dev libpam0g-dev libwayland-dev libxkbcommon-dev
```

Then, from this folder:

```sh
./build.sh
./install.sh
```

`build.sh` only downloads and compiles. `install.sh` asks for your password and adds one file, `/usr/local/bin/cosmic-greeter`. The original in `/usr/bin` stays where it is.

Log out to see the new login screen. The lock screen changes after you log back in.

## Undo

```sh
./uninstall.sh
```

## If something goes wrong

If the login screen does not work:

1. Press `Ctrl`+`Alt`+`F3` to open a text login, and sign in there.
2. Run `sudo rm /usr/local/bin/cosmic-greeter`
3. Run `sudo reboot`

The original login screen comes back.

## After a system update

System updates do not remove this version, but it can fall behind the rest of COSMIC. After an update to `cosmic-greeter`, run `./uninstall.sh` until this project supports the new version.

## Known limits

- Tested on one Pop!_OS 26.04 computer.
- On screens less than about 700 pixels high, the labels under the power buttons are cut off.
- Text is always white, so it is harder to read on light wallpapers.
- When you open a top-bar menu, its tooltip covers part of the first item until you move the mouse.

## Credits and license

Based on [cosmic-greeter](https://github.com/pop-os/cosmic-greeter) by System76 and contributors. Licensed under [GPL-3.0](LICENSE), the same as the original. The changes are in [`patches/tahoe.patch`](patches/tahoe.patch).

The screenshots show a made-up user. Their wallpapers are NASA photos that come with COSMIC.

This is an independent project. It is not affiliated with or endorsed by System76 or Apple.
