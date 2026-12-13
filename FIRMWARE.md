# Backing up and updating the firmware

The Hantek 2xx2 has a DFU bootloader, so its firmware can be read and
written over USB with [dfu-util](https://dfu-util.sourceforge.net/)
without opening the device. The steps below were done on a 2C72 with
dfu-util 0.11 on Linux. `firmware/flash.py` was also used on macOS, there
with a 2D42 as well.

## Flash layout

The microcontroller has 512 KB of flash at `0x08000000`:

| Address | Contents |
| --- | --- |
| `0x08000000` to `0x08005000` | The bootloader. Never write here. |
| `0x08005000` to about `0x08041800` | The application: what a `.dfu` file contains. |
| `0x08041800` to `0x0804b000` | Blank and unused by the application. The patch from `firmware/` occupies its start, up to `0x08042000`. |
| `0x0804b000` to `0x0805e000` | Data saved by the application: its settings at `0x08059000`, reference waveforms and similar. Blank where nothing has been saved yet. Not in any `.dfu` file. |
| `0x0806f000` | Per-unit data, different on every device, most likely calibration. Not in any `.dfu` file. |

The bootloader is ST's DFU example. It reads, erases and writes any
address it is given, including the bootloader itself: the memory layout it
reports marks only the first 12 KB as read-only, and only the program on
the computer enforces that. Take a backup first and keep it: it is the only
copy of the per-unit data.

The bootloader starts whatever application is in flash, as long as the
application's first word looks like a stack pointer in RAM. There is no
checksum of the application. The CRC at the end of a `.dfu` file covers the
file only, and is lost once the image is extracted from it.
[firmware/README.md](firmware/README.md) has more details on the
bootloader and the application.

## Entering and leaving DFU mode

The bootloader checks one key at power-on, and nothing else: no USB
command puts the device into DFU mode.

1. Turn the device off.
2. Hold F1 and turn the device on. The screen stays dark.
3. Connect USB. `dfu-util -l` lists `0483:df11` three times; use alt 0,
   "Internal Flash". The SPI and NOR flash of the other two do not exist:
   they are left over from ST's example.

To leave DFU mode and start the application, have dfu-util tell the
bootloader to do so:

    dfu-util -d 0483:df11 -a 0 -s 0x08005000:leave

Alternatively, hold the power key for a few seconds until the device turns
off, then turn it on as usual.

None of this needs `hanteker_gui` or `hanteker_cli`, and the device does
not respond to them while it is in DFU mode.

## Backing up

    dfu-util -d 0483:df11 -a 0 -s 0x08000000:0x80000 -U backup.bin

This reads all 512 KB, including the bootloader and the per-unit data, and
writes nothing. It takes under a minute. Read it twice into two files and
compare them, for example with `sha256sum`: the bootloader has no checksum
of its own.

The application alone starts at `0x08005000`, which is offset `0x5000` in
the backup.

## Writing a firmware

`firmware/flash.py` does everything in this section, on Linux and macOS,
for a `.dfu` file from Hantek or from `firmware/patch.py`. Put the device in
DFU mode first:

    firmware/flash.py --backup backup.bin firmware.dfu

The script checks the file's CRC and that the image is an application for
`0x08005000` that ends before the application's saved data. It then has
dfu-util write it, reads it back to verify, and leaves DFU mode. With
`--backup` it first reads the whole flash into a file, twice; it writes
nothing if the two reads differ or if the backup file already exists. With
`--stay` it stays in DFU mode. It needs Python 3 and dfu-util.

### By hand

dfu-util does not accept Hantek's `.dfu` files as they are: they name
product `0000` while the device is `df11`, so dfu-util stops with "File ID
0483:0000 does not match device" before writing anything. Extract the
image from the file and write it to the application's address.

Hantek's files contain one image, for `0x08005000`, after a 293-byte
header and before a 16-byte suffix:

    tail -c +294 firmware.dfu | head -c -16 > app.bin

Check the result: bytes 4 to 7 of `app.bin` are the reset vector and point
into the application (`0x0804....`), and
`xxd -s 285 -l 8 firmware.dfu` shows the address `00 50 00 08` followed by
the length of `app.bin`.

    dfu-util -d 0483:df11 -a 0 -s 0x08005000 -D app.bin

dfu-util erases only the pages it writes, so the bootloader and the
per-unit data are kept. Do not unplug the device before dfu-util reports
"File downloaded successfully".

To verify, read the flash back and compare it with the image:

    dfu-util -d 0483:df11 -a 0 -s 0x08000000:0x80000 -U after.bin
    cmp -n $(stat -c %s app.bin) -i 20480:0 after.bin app.bin

Then leave DFU mode.

### On Windows, with DfuSe Demo

ST's DfuSe Demo, the program Hantek's own update instructions use, accepts
the `.dfu` files as they are, including `firmware/build/hanteker.dfu`. Put
the device in DFU mode, choose the file under "Upgrade or Verify Action"
and press Upgrade. Nothing needs to be extracted, and the program checks
the file's CRC.

The bootloader is a different USB device from the scope, `0483:df11`, and
uses ST's driver. The WinUSB driver installed for `0483:2d42` for these
tools does not interfere with it.

## Restoring a backup

The application from a backup is written the same way:

    dd if=backup.bin of=old_app.bin bs=1024 skip=20 count=242
    dfu-util -d 0483:df11 -a 0 -s 0x08005000 -D old_app.bin

This covers `0x08005000` to `0x08041800`, where the September 2021
application ends. For another application, `count` must cover all of it
and stop before `0x0804b000`: 280 at most. A backup of a patched device is
such a case: use 244, up to `0x08042000`, or the patch is left out and the
application calls code that is not there. Should the saved settings or the
per-unit data ever be lost, they can be restored from the backup the same
way, with their own address in `-s`.

If the application does not start at all, the F1 key still works: the
bootloader checks it before it looks at the application.

## Known firmware files

- `HantekHTX2021090901.dfu`: Hantek's release of September 2021.
- `2C72_2D72.dfu`: the same with three instructions changed, so that the
  device takes itself for a D model whatever it is: it calls itself 2D72
  and offers the generator. On a 2C72 this only got as far as the menu:
  the output stayed a square wave, and only its frequency could be set.
- `firmware/build/hanteker.bin`: the September 2021 release with this
  repository's patch. The patch sends a capture in one transfer, allows a
  shorter restart after each capture, and makes reading the whole sample
  memory work. It reports version `2026120301`. It is built by
  `firmware/patch.py`, see [firmware/README.md](firmware/README.md). It
  runs on a 2C72, and on a user's 2D42.
