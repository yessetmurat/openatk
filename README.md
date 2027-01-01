# openatk

A light native replacement for ATK HUB for daily use, for the ATK F1 EXTREME mouse over its 2.4 GHz dongle or the cable.

![The openatk window](docs/screenshot.png)

It changes DPI and polling rate, remaps buttons (including keyboard keys), switches profiles, shows the battery level, and lives in the menu bar or the tray, with submenus for DPI, polling rate and profile. It also sets lift-off, debounce, motion sync, ripple control, angle, linear correction, sleep timer and far distance, and can launch at login. No browser, account, cloud or network access.

Editing applies to the active profile only: switch to a profile to change it.

Status: macOS, Windows and Linux. The Linux client was never run with the mouse, see [Linux](#linux). Launch at login is not yet verified across a real logout.

openatk is not affiliated with ATK. Firmware updates stay in ATK HUB: openatk never sends upgrade commands.

## Devices

| Device | Supported | Tested |
|---|:---:|:---:|
| ATK F1 EXTREME (2.4 GHz dongle and cable) | ✅ | ✅ |
| Other ATK and VXE mice | ❌ | ❌ |

Other models share the protocol, but openatk refuses to change their settings until they are added and tested.

## Layout

- `core`: Rust protocol library and device service.
- `ffi`: uniffi layer over `core`.
- `macos`: SwiftUI client with a window and a menu bar icon.
- `desktop`: GPUI client with a window and a tray icon, directly over `core`, for Windows and Linux.

## Building

### macOS

You need a Rust toolchain and Xcode 26 or later.

The Swift bindings and the framework are generated and ignored by git, so on a fresh checkout run this before the tests:

```sh
macos/scripts/build_rust.sh
swift test --package-path macos
```

Build the app:

```sh
macos/scripts/build_app.sh
```

The result is `macos/build/openatk.app`.

#### Signing

macOS binds the Input Monitoring grant to the app signature. An ad-hoc signature (the default) changes at every build, so the grant is lost each time. To keep it, sign with a stable identity:

```sh
OPENATK_SIGN_IDENTITY="<signing identity>" macos/scripts/build_app.sh
```

If the grant is stale after a change of signature:

```sh
tccutil reset ListenEvent app.openatk
```

#### Release

`macos/scripts/package_release.sh` builds `macos/build/openatk-<version>.zip`, signed for distribution. Set `OPENATK_RELEASE_IDENTITY` to a Developer ID Application identity. To notarize too, save a profile once with `xcrun notarytool store-credentials <profile>` and set `OPENATK_NOTARY_PROFILE` to it.

A pushed tag `v<x.y.z>` runs `.github/workflows/release.yml`: it builds, signs, notarizes, attaches the zip to a GitHub release and writes the cask in the Homebrew tap. It also adds the Windows program and the Linux packages to the release. The workflow file lists the secrets and variables it needs.

### Windows

You need Rust 1.100 or later and the Visual Studio Build Tools with the Windows SDK.

```sh
cargo test -p openatk-desktop
cargo build -p openatk-desktop --release
```

The result is `target/release/openatk.exe`, one file that needs no installation. It is not signed, so SmartScreen warns at its first start. The workspace leaves the client out of plain `cargo build`, so name it with `-p`.

While you choose a keyboard key for a button, the app takes every key press from the system, so that combinations with the Windows key can be set too. It stops when the key is chosen, on Esc, or when its window is left.

### Linux

You need Rust 1.100 or later and, on Debian or Ubuntu, these packages:

```sh
sudo apt install build-essential pkg-config libfontconfig-dev libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev dbus-daemon
```

Only the tests use `dbus-daemon`.

```sh
cargo test -p openatk-desktop
cargo build -p openatk-desktop --release
```

The result is `target/release/openatk`, one program for Wayland and X11. It may open the mouse only with the udev rule below. The packages bring the rule. Without them, copy it and replug the mouse:

```sh
sudo cp desktop/packaging/linux/70-openatk.rules /etc/udev/rules.d/
sudo udevadm control --reload
```

`desktop/scripts/test_linux_capture.sh` tests the key capture without a desktop. It needs `xvfb`, `xauth` and `sway`.

To make the packages from the release program, install [nfpm](https://nfpm.goreleaser.com) and [cargo-about](https://github.com/EmbarkStudios/cargo-about), which collects the licences of the crates in the program. Then name a maintainer, whom the packages publish:

```sh
cargo about generate --locked --fail --manifest-path desktop/Cargo.toml \
  --target x86_64-unknown-linux-gnu \
  --output-file "target/THIRD-PARTY LICENSES.txt" desktop/about.hbs
OPENATK_MAINTAINER="Name <address>" desktop/packaging/linux/package.sh <x.y.z>
```

#### Installing

Each release has three files for x86_64. They need glibc 2.36 or later: Debian 12, Ubuntu 24.04, a current Fedora, or newer.

Debian, Ubuntu and Linux Mint 22 or later:

```sh
sudo apt install ./openatk-<version>-linux-x64.deb
```

Fedora. The package is not signed, so `dnf` warns:

```sh
sudo dnf install ./openatk-<version>-linux-x64.rpm
```

Other distributions. This installs to `/usr/local`:

```sh
tar xf openatk-<version>-linux-x64.tar.gz
sudo openatk-<version>-linux-x64/install.sh
```

The archive brings no libraries. It needs `libfreetype.so.6`, `libxcb.so.1`, `libxkbcommon.so.0`, `libxkbcommon-x11.so.0`, `libEGL.so.1`, `libvulkan.so.1`, `libwayland-client.so.0` and `libwayland-egl.so.1`, and should have Mesa's Vulkan drivers.

To remove openatk, first turn off "Launch at login" in its settings: the entry in your own folder stays otherwise. Then use `sudo apt remove openatk`, `sudo dnf remove openatk`, or `install.sh --uninstall` from the archive.

#### Tray

GNOME has no tray without an extension. On a desktop without a tray, openatk runs only while its window is open, and launch at login cannot be turned on.

#### Key capture

While you choose a keyboard key for a button, the app takes the keyboard, so that combinations with the Super key can be set too. On Wayland it asks the desktop to hand over the desktop's own combinations. GNOME may ask you for permission. Where the desktop does not support this, its own combinations cannot be captured.

#### What was tested

The program was built and its tests ran on Debian 12 in an arm64 virtual machine. The packages were installed in Debian 12, Ubuntu 24.04 and Fedora containers; they were arm64 builds too. The x86_64 packages are built by CI. The client was never run with the mouse, nor on a full GNOME, KDE or Cinnamon desktop.

On Debian 12 with X11 and no working graphics driver the window stays black, because its Mesa is old.

## Permissions

Windows asks for none. On macOS the app needs Input Monitoring, because the device exposes keyboard collections. `settings_tool` run from a terminal uses the terminal's Input Monitoring grant, not the app's.

On Linux a udev rule gives access to the mouse, `70-openatk.rules`. It lets the user who is logged in at the computer open two USB devices, the mouse on its cable and its dongle. It gives nobody else access, and opens no other device. The app itself never asks for root. After openatk is removed, a mouse that is plugged in keeps its access until it is replugged or the session ends.

### macOS version

Built for macOS 15 and later, but tested only on macOS 27.

## Settings tool

A development tool to back up and inspect the mouse settings:

```sh
cargo run -p openatk-core --example settings_tool -- dump <file>
cargo run -p openatk-core --example settings_tool -- restore <file>
cargo run -p openatk-core --example settings_tool -- watch
cargo run -p openatk-core --example settings_tool -- set-polling <hz>
```

Reads and writes need an awake mouse: when it sleeps, `settings_tool` prints "the mouse is not connected".

Dump the settings before experimenting. `dump` and `restore` cover the active profile only. `dump` refuses to overwrite an existing file. `restore` writes every line of the file that lies inside the writable ranges, so edit a dump with care.

## Safety

openatk reads a setting back after each write and shows an error if it differs. To recover a misconfigured mouse, use `restore` or ATK HUB.

## Fonts

IBM Plex Sans, under the SIL Open Font License. See `macos/Resources/fonts` and `desktop/assets/fonts`.

## Licence

MIT, see `LICENSE`. IBM Plex Sans keeps its own licence. The Windows and Linux packages bring the licences of the crates in the program, in `THIRD-PARTY LICENSES.txt`.
