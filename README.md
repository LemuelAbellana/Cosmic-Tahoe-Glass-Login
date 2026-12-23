# cosmic-tahoe-glass-login

A macOS-inspired login screen and lock screen for the [COSMIC desktop](https://github.com/pop-os/cosmic-epoch) on Pop!_OS 26.04, made by changing System76's [cosmic-greeter](https://github.com/pop-os/cosmic-greeter).

![Login screen](docs/login.jpg)

![Lock screen](docs/lock.jpg)

| Original | This version |
|---|---|
| ![Original COSMIC lock screen](docs/before.jpg) | ![Lock screen in this version](docs/after.jpg) |

## What is different

- Large centered clock and date
- Round profile picture and a rounded, see-through password box
- Round buttons with labels: Suspend, Restart and Shut Down on the login screen, Suspend on the lock screen
- Keyboard, network and battery items moved to a top bar. The login screen also has its accessibility, user and session menus there
- The wallpaper fills the screen, with no panel in the middle

Passwords are still checked by greetd and PAM, exactly as in the original. A few small bugs found in the original code while reviewing it are fixed here too; see the commit history.

## How it works

The program is written in Rust with [libcosmic](https://github.com/pop-os/libcosmic), System76's UI toolkit, which is built on [iced](https://github.com/iced-rs/iced).

One binary, `cosmic-greeter`, does both jobs. [`src/main.rs`](src/main.rs) looks at which user is running it:

- **Login screen:** [greetd](https://git.sr.ht/~kennylevinsen/greetd), the login service, starts it as the `cosmic-greeter` user. It sends your password to greetd, which checks it.
- **Lock screen:** any other user gets the lock screen. It checks your password through PAM, the standard Linux login system.

The repository holds the full source needed to build that binary. The changes are in these files:

| File | What it holds |
|---|---|
| [`src/tahoe.rs`](src/tahoe.rs) | New file. Shared colors, buttons, password box, profile picture and clock |
| [`src/greeter.rs`](src/greeter.rs) | Login screen layout |
| [`src/locker.rs`](src/locker.rs) | Lock screen layout |

The other files in `src/` have only small supporting edits and fixes. The fallback wallpaper in `res/` is a new image, because the original is stored in Git LFS.

System76's source was added in its own commit, before any changes to it. To see exactly what is different, [compare that commit with `main`](https://github.com/LemuelAbellana/Cosmic-Tahoe-Glass-Login/compare/00d890b4b151c3f5713d008c1cf51670e41960f2...main), or run this in a clone:

```sh
git diff 00d890b main -- src/
```

## Before you install

> [!WARNING]
> **This is an early, experimental project and may have bugs. Use it at your own risk.**
> It replaces the screen you log in with, so a bug could stop you from logging in normally. It comes with no warranty, as the [license](LICENSE) explains.

- Back up your important files.
- Read [If something goes wrong](#if-something-goes-wrong) and keep it open on your phone.
- Check that you can open a text login with `Ctrl`+`Alt`+`F3` and sign in there. You will need it if the login screen fails.
- Do not install it on a work computer, or on any computer you cannot afford to be locked out of.

## Build

You need [Rust through rustup](https://rustup.rs) and these packages:

```sh
sudo apt install git pkg-config libclang-dev libdav1d-dev libinput-dev libpam0g-dev libwayland-dev libxkbcommon-dev just
```

[`rust-toolchain.toml`](rust-toolchain.toml) sets the Rust version. Use `git clone`, not the ZIP download, because the build reads the commit number from git.

```sh
git clone https://github.com/LemuelAbellana/Cosmic-Tahoe-Glass-Login.git
cd Cosmic-Tahoe-Glass-Login
just build-release
```

`just check` runs clippy, and `just --list` shows the other commands.

## Preview the login screen

```sh
just mock
```

This opens the login screen in a window on your COSMIC desktop, without installing anything. It talks to a fake greetd in [`examples/server.rs`](examples/server.rs), where the password is `password`.

**The power buttons in the preview are real.** Suspend works at once. Restart and Shut Down ask first, then go ahead after 60 seconds unless you cancel.

## Install

```sh
sudo just install
```

This adds one file, `/usr/local/bin/cosmic-greeter`. The system looks there before `/usr/bin`, so the new version is used and the original stays where it is.

The login screen gets user data from a separate System76 program, `cosmic-greeter-daemon`, so the two versions should match. This source is based on commit `55719f9`, and the install stops if your `cosmic-greeter` package was built from a different one. To install anyway, at your own risk, run `sudo just FORCE=1 install`.

Log out to see the new login screen. The lock screen changes after you log back in.

## Undo

```sh
sudo just uninstall
```

Or, without the project files, run `sudo rm /usr/local/bin/cosmic-greeter`. Then log out and back in.

## If something goes wrong

If the login screen does not work:

1. Press `Ctrl`+`Alt`+`F3` to open a text login, and sign in there.
2. Run `sudo rm /usr/local/bin/cosmic-greeter`
3. Run `sudo reboot`

The original login screen comes back.

## After a system update

System updates do not remove this version, but it can fall behind the rest of COSMIC. After an update to `cosmic-greeter`, run `sudo rm /usr/local/bin/cosmic-greeter` and go back to the original until this project supports the new version.

## Known limits

- Tested on one Pop!_OS 26.04 computer, so far mostly in a nested test session.
- Text is always white, so it is harder to read on light wallpapers. The accessibility menu's high contrast mode adds a dark background behind it.
- The 12-hour clock does not show AM or PM.

## Credits and license

This is a modified version of [cosmic-greeter](https://github.com/pop-os/cosmic-greeter) by System76 and contributors, based on commit [`55719f9`](https://github.com/pop-os/cosmic-greeter/commit/55719f95d277c1b2b00aee866dd4aa7ef2fb193e). It was modified by [LemuelAbellana](https://github.com/LemuelAbellana) in December 2026. It is licensed under [GPL-3.0](LICENSE), the same as the original.

The project was built with help from Claude Code, an AI coding tool.

The screenshots show a made-up user. Their wallpapers are NASA photos that come with COSMIC.

This is an independent project. It is not affiliated with or endorsed by System76 or Apple.
