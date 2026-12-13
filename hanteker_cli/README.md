# Hanteker CLI

A command-line tool for the Hantek 2xx2 handheld oscilloscopes (2C42,
2C72, 2D42, 2D72) on Linux, macOS and Windows. Each call applies the given
settings or performs one action, then exits.

    hanteker_cli print
    hanteker_cli device --mode scope
    hanteker_cli channel -c 1 --enable --scale v1 --coupling dc
    hanteker_cli scope --time-scale ms1 --trigger-source 1 --trigger-mode auto
    hanteker_cli capture -c 1 -n 1 > capture.bin
    hanteker_cli awg --type sin --frequency 1000 --amplitude 1 --start

## Commands

- `channel --offset` is in volts: the distance from the centre of the
  screen up to the channel's zero level.
- `scope --time-offset` is in seconds: the distance from the centre of the
  screen right to the trigger point.

Both offsets are converted at the scale the device has after the call's
other settings are applied. An offset that falls outside the screen is
rejected.

- `capture` writes the samples to standard output as the device sends
  them, one byte per sample.
- `awg` controls the signal generator of the 2D42 and 2D72. The amplitude
  is the peak value: 1 V means a signal from -1 V to 1 V.
- `shell` writes a completion script for a shell.

`--help` describes all options, and `<command> --help` those of each
command.

There is also a GUI, `hanteker_gui`, in the
[same repository](https://github.com/hkoosha/hanteker).

Tested with a Hantek 2C72 on Linux, macOS and Windows.

## Disclaimer

I take no responsibility if this program breaks your oscilloscope. Use it
at your own risk.
