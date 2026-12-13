# Changelog

What changed from one release of Hanteker to the next. The format is that
of [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the
versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- A patch for the firmware of the device, in `firmware/`: a capture comes
  whole for one request, and the device can be told to be quicker about
  starting again after one, `Capture rate` in the GUI: 25 captures a second
  and more, where the stock firmware has four or five. `FIRMWARE.md` tells
  how firmware is backed up and written.
- The models without a generator, the 2C42 and 2C72: the name of the model
  that is connected, and the square they put out instead, `Test signal`.
- GUI: the traces of past captures retained, for a time or for good, in the
  colours of their channels or `Graded` by how often a place was passed.
- GUI: the sample rate, and a warning where a capture may be or looks
  aliased.
- GUI: the measurements are a table with a row for each trace, of the
  mean of the captures since it was last shown. `Measure` chooses its
  columns, among them the new `AC RMS`, `+Width`, `-Width`, `Rise` and
  `Fall`; it folds away, and tells where a signal is clipped.
- GUI: the spectrum as the mean of 4, 16 or 64 captures, with a window,
  `Hann` or `Rectangular`, a scale of 5, 10 or 20 dB to the division, the
  level at its top found or dragged, markers that hold onto the peak they
  are near, and cursors of levels.
- GUI: `Histogram`, how often each trace is at each level, in a strip right
  of the screen. The key `H`.
- GUI: `Presets` in the toolbar: the settings of the scope and how the
  capture is shown, kept under a name, files in `hanteker/presets` of the
  configuration folder.
- GUI: the wheel of the mouse turns the time base, and with Shift or over
  the marker of a channel its scale; the keys `↑` and `↓`; `?` or `F1` for
  a window that tells the keys and what the mouse does.
- GUI: the trigger level in volts, typed in too, and `50 %`, the key `T`,
  which puts it in the middle of the signal.
- GUI: arrows where a trace is beyond the screen, and what is under the
  pointer, and what a marker is at, in the status bar and beside it.
- GUI: `Single` while it runs.
- GUI: `--connect`, `--run`, `--version`, `--log`, and `Copy info` for a
  bug report. An error that ends the program is written to `error.log` and
  on Windows shown.
- GUI: `--fallback-adapter`, drawing without the GPU, which is also done
  by itself where the GPU fails.
- GUI: `--renderer glow`, drawing with OpenGL in place of wgpu, for a GPU
  of no more than OpenGL ES 2.0 or OpenGL 2.1, as a Mali-400 with lima.
- A build for Linux on ARM64, `linux-arm64`, among those of a release.
- An installer for Windows, `hanteker-<version>-windows-x86_64.msi`, beside
  the `.exe`s: the GUI in `Program Files` and a folder in the Start menu
  with three shortcuts: the GUI, the GUI with `--renderer glow` and the
  GUI with `--fallback-adapter`.
- GUI: an icon.
- A virtual device, `Hantek2xx2::open_virtual` in the library and
  `--virtual` or the `Virtual` button in the GUI: a 2D72 made in the
  program, with signals made in it, for trying and testing without a
  device.
- GUI: an MCP server, off unless turned on in `Settings` or with `--mcp`:
  another program of the same computer, an agent most of all, connects,
  sets, captures and reads measurements, samples, the spectrum and
  pictures through it.
- Releases: the programs built for Linux, Windows and macOS, the GUI for
  macOS as `Hanteker.app`.

### Changed

- The library talks USB with [nusb](https://crates.io/crates/nusb), not
  rusb: no libusb is needed to build or to run. Nothing of the USB library
  is in its API, and `Hantek2xx2::open` claims the device.
- The library keeps no copy of the settings: they are read from the device.
  Its errors tell what failed, where it panicked before.
- `hantek2d42` in the library is `hantek2xx2`.
- Rust 1.96 or newer.
- GUI: the views are in the toolbar, the exports at its right, `Math` is a
  section of the controls. The scale is shown with the probe in it.
- GUI: far less work for each capture: the window is drawn once for one,
  not twice, the retained traces and the spectrum take a fraction of what
  they did.
- GUI: what is told when a control is pointed at is a line or a few, of
  what it is and what to choose: the rest is in README.
- GUI: on Windows the window is drawn with Direct3D 12 where the GPU has
  it, then with OpenGL, and with Vulkan last, which came first before:
  with the Vulkan driver of older Intel graphics, as the UHD 620, a
  program that draws so started and showed no window. The environment
  variable `WGPU_BACKEND` chooses one of them, as before.
- All user-facing text is in plain technical English: the GUI's hover
  texts, keys and mouse help, status bar hints and messages, the MCP tool
  descriptions and errors, `--help` of the GUI and the CLI, the library's
  error messages, the READMEs and `FIRMWARE.md`. Error messages say what
  went wrong and, where it helps, what to do next.
- CLI: every command, option and value has help text.
- GUI: renamed controls. The square-wave duty cycle of the generator and
  the test signal is `Duty` (was `High`), the spectrum's trace selector is
  `Source` (was `Of`), and the horizontal cursors are `Level cursors` in
  the time view as in the spectrum (were `Voltage cursors`).
- GUI: `CSV` and `PNG` are items of the `Export` menu in the toolbar, no
  longer buttons of their own.
- GUI: the device, the test signal, the MCP server and `Copy info` are in
  a `Settings` window, opened with `⚙` in the toolbar, no longer a
  `Device` section of the control panel.

### Fixed

- The Windows programs start where the Visual C++ redistributable is not
  installed: they failed there with `VCRUNTIME140.dll` missing. The C
  runtime is linked into the `.exe`.
- GUI: the window no larger than the screen. Windows shows none that is
  larger, as 1280x830 on 1920x1080 at a scale of 150 %: the program ran
  and nothing was seen of it.
- GUI: in a narrow window, the toolbar and the rows below the screen
  continue on a second line; their buttons went off the edge of the window.
- GUI: a value at the bound of two ranges is shown in one of them: a
  measurement of about 1 V jumped between `1000 mV` and `1.00 V`, and of
  about 100 kHz between `100.00 kHz` and `100.0 kHz`.
- A capture that was asked for with no bytes, or not read to its end, had
  the stock firmware write samples over its own settings: neither is done
  any more.
- GUI: the device is left unlocked when the program ends, however it ends,
  and the window stays responsive while the device does not answer.
- GUI: measurements of a capture in the units it was taken at.
- CLI: options that did nothing or panicked.
- CLI: `--trigger-level` and `awg -o` take a negative value without `=`.
- An amplitude of the generator below zero is refused.
