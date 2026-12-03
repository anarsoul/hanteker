# Backing up and updating the firmware

The Hantek 2xx2 has a DFU bootloader, so its firmware can be read and written
over USB with [dfu-util](https://dfu-util.sourceforge.net/), without opening
the device. Done on a 2C72 with dfu-util 0.11 on Linux.

## What is in the flash

The microcontroller has 512 KB of flash at `0x08000000`:

| Address | What |
| --- | --- |
| `0x08000000` to `0x08005000` | The bootloader. Never write here. |
| `0x08005000` to about `0x08041800` | The application: what a `.dfu` file holds. |
| pages at `0x08059000`, `0x0805d000`, `0x0806f000` | Data of the unit, different on every device: most likely calibration and saved settings. In no `.dfu` file. |

The bootloader is ST's DFU example. It reads, erases and writes whatever
address it is told to, the bootloader itself too: the layout it reports marks
only the first 12 KB as read-only, and only the program on the computer cares
about that. Take the backup first, and keep it: it is the only copy of the
data of the unit.

## Entering and leaving DFU mode

The bootloader looks at one key when the device is powered on, and nothing
else: no command over USB gets the device there.

1. Turn the device off.
2. Hold F1 and turn it on. The screen stays dark.
3. Connect USB. `dfu-util -l` lists `0483:df11` three times; alt 0,
   "Internal Flash", is the one. The SPI and NOR flash of the other two are
   not there, they are left from ST's example.

To leave, have dfu-util tell the bootloader to, and the device starts its
application:

    dfu-util -d 0483:df11 -a 0 -s 0x08005000:leave

Or hold the power key for a few seconds until the device is off, then turn
it on as usual.

No `hanteker_gui` or `hanteker_cli` is needed for any of this, and the device
does not answer them while it is in DFU mode.

## Backing up

    dfu-util -d 0483:df11 -a 0 -s 0x08000000:0x80000 -U backup.bin

This reads all 512 KB, the bootloader and the data of the unit included, and
writes nothing. It takes under a minute. Read it twice into two files and
compare them, `sha256sum` will do: the bootloader has no checksum of its own.

The application alone is `0x08005000` onwards; the backup has it at offset
`0x5000`.

## Writing a firmware

dfu-util does not take Hantek's `.dfu` files as they are: they name product
`0000` where the device is `df11`, and it stops with "File ID 0483:0000 does
not match device" before writing anything. Take the image out of the file
and write that to where the application lives.

Hantek's files hold one image, for `0x08005000`, after a header of 293 bytes
and before a suffix of 16:

    tail -c +294 firmware.dfu | head -c -16 > app.bin

Check that it is what it should be: the bytes 4 to 7 of `app.bin` are the
reset vector and point into the application, `0x0804....`, and
`xxd -s 285 -l 8 firmware.dfu` shows the address `00 50 00 08` followed by
the length of `app.bin`.

    dfu-util -d 0483:df11 -a 0 -s 0x08005000 -D app.bin

dfu-util erases only the pages it writes: the bootloader and the data of the
unit stay. Do not unplug before "File downloaded successfully".

To check, read the flash back and compare it with the image:

    dfu-util -d 0483:df11 -a 0 -s 0x08000000:0x80000 -U after.bin
    cmp -n $(stat -c %s app.bin) -i 20480:0 after.bin app.bin

Then leave DFU mode.

## Going back

The application of a backup is written the same way:

    dd if=backup.bin of=old_app.bin bs=1024 skip=20 count=242
    dfu-util -d 0483:df11 -a 0 -s 0x08005000 -D old_app.bin

That is `0x08005000` to `0x08041800`, where the application of September
2021 ends. For another one, `count` has to cover it and stop before
`0x08059000`: 336 at most. The pages of the data of the unit can be put back
from the backup with their own address in `-s`, should they ever be lost.

If the application does not start at all, the key still works: the bootloader
looks at it before it looks at the application.

## Firmwares seen

- `HantekHTX2021090901.dfu`: Hantek's release of September 2021.
- `2C72_2D72.dfu`: the same with three instructions changed, so that the
  device takes itself for a D model whatever it is: it calls itself 2D72 and
  offers the generator. On a 2C72 that only got as far as the menu: the
  output stayed a square, of which nothing but the frequency could be set.
