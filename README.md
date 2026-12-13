### Hanteker
Tools for the Hantek 2xx2 handheld oscilloscopes (2C42, 2C72, 2D42, 2D72),
for Linux, Mac and Windows: scope, multimeter and generator, over USB.

- `hanteker_gui`: the scope on the desktop. See its
  [README](hanteker_gui/README.md) for what it does.
- `hanteker_cli`: a command line tool to set, read and capture.
- `hanteker_lib`: the library both are made with.

### Getting it

[Releases](https://github.com/hkoosha/hanteker/releases) have the programs
built for each system:

| File | For |
| --- | --- |
| `hanteker-<version>-linux-x86_64.tar.gz` | Linux on x86_64, with glibc 2.35 or newer: Ubuntu 22.04, Debian 12 and later |
| `hanteker-<version>-linux-arm64.tar.gz` | Linux on ARM64, with glibc 2.35 or newer. On a GPU of OpenGL ES 2.0 alone the GUI is started with `--renderer glow` |
| `hanteker-<version>-windows-x86_64.msi` | Windows on x86_64: an installer of the GUI |
| `hanteker_gui-<version>-windows-x86_64.exe`, `hanteker_cli-<version>-windows-x86_64.exe` | Windows on x86_64: the programs alone, to be run from any folder |
| `hanteker-<version>-macos-arm64.zip` | macOS 11 or newer on Apple silicon: `Hanteker.app` and `hanteker_cli` |
| `hanteker-<version>-macos-x86_64.zip` | macOS 11 or newer on Intel: the same |

What changed is in [CHANGELOG.md](CHANGELOG.md).

On Windows the `.msi` installs the GUI for all users, in
`Program Files\Hanteker`, with a folder `Hanteker` in the Start menu of three
shortcuts: `Hanteker`, `Hanteker (OpenGL renderer)` and `Hanteker (software
renderer)`. The first is the one to use; the other two are for a GPU or a
driver the window is not drawn right with, see the
[GUI's README](hanteker_gui/README.md). It is taken away again in `Apps` of
the settings of Windows. The CLI is not in it: it is the `.exe` of its own.
Neither the installer nor the programs are signed, and SmartScreen may warn
of them.

On macOS, `Hanteker.app` is not signed by a developer Apple knows, so a
downloaded one has to be let out of quarantine:

    xattr -dr com.apple.quarantine Hanteker.app

The options, such as `--version`, are of the program in it:
`Hanteker.app/Contents/MacOS/hanteker_gui --version`.

### Building

    cargo run --release -p hanteker_gui
    cargo run --release -p hanteker_cli -- --help

It needs Rust 1.96 or newer.

On Linux the device is for root only unless a udev rule says otherwise, for
one in `/etc/udev/rules.d/50-hantek.rules`:

    SUBSYSTEM=="usb", ATTR{idVendor}=="0483", ATTR{idProduct}=="2d42", TAG+="uaccess"

On Windows the device has to be given the WinUSB driver before these tools
can open it, with [Zadig](https://zadig.akeo.ie):

1. Plug the scope in and close Hantek's own program.
2. In Zadig, Options → List All Devices, and pick the device with USB ID
   `0483 2D42`.
3. Choose WinUSB as the driver and press Replace Driver (or Install Driver).
4. Plug the scope in again.

Hantek's own program will likely not find the scope after that. To give the
device its old driver back, uninstall it in the Device Manager with "delete
the driver software for this device" ticked, and plug it in again.

### Tested
With a Hantek 2C72, on Linux, Mac and Windows, and by a user with a 2D42 on
a Mac, the patched firmware and the generator with it. The other models
answer as the same USB device and should work as well.

### Disclaimer
I take no responsibility if this app breaks your oscilloscope! use at your own risk.

### Original Work
This is port of the C application to Rust, available at: https://github.com/lucaoli/Hantek.
The older GUI, made with druid, is at https://github.com/hkoosha/hanteker_gui.

For those who work on the code, and their agents: [AGENTS.md](AGENTS.md).
