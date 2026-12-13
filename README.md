# Hanteker

Tools for the Hantek 2xx2 handheld oscilloscopes (2C42, 2C72, 2D42, 2D72)
on Linux, macOS and Windows. They control the oscilloscope, the multimeter
and the signal generator over USB.

The workspace has three crates:

- `hanteker_gui`: the oscilloscope program. See its
  [README](hanteker_gui/README.md) for what it does.
- `hanteker_cli`: a command-line tool that sets, reads and captures.
- `hanteker_lib`: the library that both are built on.

## Installation

[Releases](https://github.com/hkoosha/hanteker/releases) have prebuilt
binaries:

| File | Platform |
| --- | --- |
| `hanteker-<version>-linux-x86_64.tar.gz` | Linux x86_64, glibc 2.35 or newer (Ubuntu 22.04, Debian 12 and later) |
| `hanteker-<version>-linux-arm64.tar.gz` | Linux ARM64, glibc 2.35 or newer. On a GPU limited to OpenGL ES 2.0, start the GUI with `--renderer glow` |
| `hanteker-<version>-windows-x86_64.msi` | Windows x86_64, installer for the GUI |
| `hanteker_gui-<version>-windows-x86_64.exe`, `hanteker_cli-<version>-windows-x86_64.exe` | Windows x86_64, portable executables that run from any folder |
| `hanteker-<version>-macos-arm64.zip` | macOS 11 or newer on Apple silicon: `Hanteker.app` and `hanteker_cli` |
| `hanteker-<version>-macos-x86_64.zip` | macOS 11 or newer on Intel: `Hanteker.app` and `hanteker_cli` |

See [CHANGELOG.md](CHANGELOG.md) for what changed.

### Windows

The `.msi` installs the GUI for all users in `Program Files\Hanteker` and
adds a `Hanteker` folder to the Start menu with three shortcuts:
`Hanteker`, `Hanteker (OpenGL renderer)` and `Hanteker (software
renderer)`. Use the first one; the other two are for a GPU or driver that
does not draw the window correctly, see the
[GUI's README](hanteker_gui/README.md). Uninstall the program from `Apps`
in the Windows settings. The installer does not include the CLI: it is a
separate `.exe`. Neither the installer nor the programs are signed, so
Windows SmartScreen may warn about them.

### macOS

`Hanteker.app` is not signed with an Apple developer certificate, so
remove the quarantine flag from a downloaded copy:

    xattr -dr com.apple.quarantine Hanteker.app

To pass command-line options such as `--version`, run the executable
inside the bundle: `Hanteker.app/Contents/MacOS/hanteker_gui --version`.

## Building from source

You need Rust 1.96 or newer.

    cargo run --release -p hanteker_gui
    cargo run --release -p hanteker_cli -- --help

## USB access

The scope identifies itself as USB device `0483:2d42`.

### Linux

By default only root can open the device. To allow your user, add a udev
rule, for example in `/etc/udev/rules.d/50-hantek.rules`:

    SUBSYSTEM=="usb", ATTR{idVendor}=="0483", ATTR{idProduct}=="2d42", TAG+="uaccess"

### Windows

The device needs the WinUSB driver before these tools can open it. Install
it with [Zadig](https://zadig.akeo.ie):

1. Plug in the scope and close Hantek's own program.
2. In Zadig, choose Options → List All Devices, and select the device with
   USB ID `0483 2D42`.
3. Choose WinUSB as the driver and press Replace Driver (or Install Driver).
4. Unplug the scope and plug it in again.

After this, Hantek's own program will most likely no longer find the scope.
To restore the original driver, uninstall the device in Device Manager with
"Delete the driver software for this device" ticked, then plug the scope
in again.

## Tested hardware

Tested with a Hantek 2C72 on Linux, macOS and Windows. A user tested a 2D42
on macOS, with the patched firmware and the generator. The other models
identify as the same USB device and should work as well.

## Disclaimer

I take no responsibility if this program breaks your oscilloscope. Use it
at your own risk.

## Original work

This is a Rust port of the C application at
https://github.com/lucaoli/Hantek. The older GUI, built with druid, is at
https://github.com/hkoosha/hanteker_gui.

For developers and their agents: [AGENTS.md](AGENTS.md).
