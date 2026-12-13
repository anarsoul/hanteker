# Hanteker GUI

GUI for Hantek 2xx2 handheld oscilloscopes (2C42, 2C72, 2D42, 2D72), for
Linux, Mac and Windows. Built with [egui](https://github.com/emilk/egui).

    cargo run --release -p hanteker_gui

`--connect` connects to the device at the start, `--run` connects and
captures. With `--virtual` it is the virtual device that is connected to,
as with the `Virtual` button next to `Connect`: a 2D72 made in the program,
for trying it without a device. It has a sine on channel 1 and what its
generator puts out on channel 2, and `Signals` at the end of the controls
gives each channel a sine, a square, the generator or nothing, with a
frequency, an amplitude and an offset, in volts at a probe that is what
the channel is set to. Its captures come as late as those of the device
do, its multimeter shows a steady value in every mode, and `Auto` finds
its signals. `--mcp`, `--no-mcp` and `--mcp-port` are of the MCP server,
further down. `--version` tells the version of the program, which is in the
title of the window too.

![The scope: a PDM stream with the traces of past captures retained, measurements and cursors](screenshots/time.png)

On connect the device is switched to the scope, and the controls take over
its settings. What is
changed on the device itself afterwards they take over when the window gets
the focus or the pointer. The device does not tell, it has to be asked, and
it ignores the first key pressed on it after every question: asking all the
time would make its keys useless.

`Run` captures with the scope, or reads the multimeter if the device is
switched to that: its reading is shown with minimum, maximum and average,
which `Reset` starts anew.
While it runs the device is locked, its keys and its screen are off. It then
has nothing to do but to answer, and sends captures about a hundred times as
fast. `Stop` unlocks it, and leaves the scope running or stopped as it was
before; so does an error that stops it. `Single` takes one capture and
leaves the scope stopped with it, and so does `Run` if the trigger mode is
`Single`. While it runs, `Single` stops it with the next capture. While a
single capture is waited for, `Stop` ends that.

The device has four or five captures in a second, whatever is done here: so
long it takes to start again after each. With the firmware patch of
[`firmware`](../firmware/README.md) it can be told to be quicker about it,
and there is a `Capture rate` among the horizontal controls then: `Stock`
as without the patch, `Fast` for about 25 captures in a second and `Fastest`
for about 35. After every capture that is read the device sets its inputs
anew, with a pulse on their relays: the stock firmware takes 100 ms a
channel for that, `Fast` 10 ms of pulse and 10 ms of waiting, `Fastest` 5
and 5, and both leave out a channel that is off. The shorter timings were
tried on one device, a 2C72. If the
traces are not where they are with `Stock`, or the device clicks while it
captures, go back to `Stock`. The device is told so only while `Run` is on.
`Fast` is what is chosen until something else is: a device with the patch
captures so from the first `Run`.

![The multimeter: a reading with minimum, maximum and average](screenshots/multimeter.png)

With no device, after `Disconnect` or when it is gone, the last capture
stays on the screen, its traces dim: it is not of anything that still
comes in.

The device is unlocked when the program ends, also if it is ended with a
signal, by Ctrl-C or by its terminal being closed. If it gets killed in a way
it can do nothing about, the device stays locked: connecting once more
unlocks it.

An error that ends the program, a window that can not be made or a fault
in the program itself, is written to `error.log`: in `~/.local/state/hanteker`
on Linux, `~/Library/Logs/hanteker` on macOS and `%LOCALAPPDATA%\hanteker`
on Windows, where it is shown in a message box too, there being no console
to print it to. It is what to attach to a bug report.

Warnings go to the standard error, and more with `RUST_LOG` set, as
`RUST_LOG=debug`. `--log FILE` writes the log to a file instead, made anew
at every start: for Windows, where the program has no console.
A file has more than the warnings, as with `RUST_LOG=info`, and among it
the GPU adapter that draws the window: its name, backend, type and driver.

`--fallback-adapter` draws without the GPU, with a software adapter:
llvmpipe on Linux, WARP on Windows. The program takes one by itself where
the GPU fails as the window is made.

On Windows the window is drawn with Direct3D 12 where the GPU has it, then
with OpenGL, and with Vulkan last; a discrete GPU comes before an
integrated one. The environment variable `WGPU_BACKEND`, as `dx12`, `gl` or
`vulkan`, has it be that one. The installer for Windows puts a shortcut
of each of the two options into the Start menu: `Hanteker (OpenGL
renderer)` starts the program with `--renderer glow`, `Hanteker (software
renderer)` with `--fallback-adapter`.

wgpu, which draws the window, needs Vulkan, Metal, Direct3D 12, OpenGL 3.3
or OpenGL ES 3.0. A GPU of no more than OpenGL ES 2.0 or OpenGL 2.1, as a
Mali-400 with the lima driver, draws it with `--renderer glow`; the log
tells then the renderer, version and vendor of OpenGL. `--fallback-adapter`
is of wgpu and not with glow: with Mesa, `LIBGL_ALWAYS_SOFTWARE=1` draws
without the GPU there.

There are keys for what is used most, as long as nothing is being typed in;
`Ctrl` is `Cmd` on a Mac:

| Key | |
| --- | --- |
| `Space` | Run or Stop |
| `S` | Single |
| `A` | Auto |
| `←` `→` | Slower or faster time base |
| `↑` `↓` | Smaller or larger scale of the channel the trigger is of |
| `1` `2` | Channel on or off |
| `T` | Trigger level at half of the signal |
| `M` | The measurements, shown or not |
| `H` | The histogram, shown or not |
| `Ctrl+S` | Save as CSV |
| `Ctrl+P` | Save as PNG |
| `?` `F1` | The keys and what the mouse does, in a window |

The size of the window, the cursors, the capture rate, `Retain` with
`Graded`, `Histogram` with `Log`, what `Measure` has chosen and whether it
is shown, the window, the scale, the top, the markers and the cursors of
the spectrum, the folder of the last file saved and whether the MCP server
is on are remembered for the next start, in
`hanteker/gui.conf` where the settings of programs are kept: `~/.config` on
Linux.

`Presets`, at the right of the toolbar, keeps the settings under a name and
sets them again: those of the scope, which are the device's, and how the
capture is shown, the view, the math trace, `Smooth`, the cursors, `Retain`,
the measurements, the histogram and, of the spectrum, the window, the scale,
the top, the markers and the cursors: not which trace it is of, nor
`Average`. `Save as…` asks for the name; one of that name is replaced.
`Delete` takes one away, with no device too. A preset is a file of
lines, a name and a value each, `NAME.conf` in `hanteker/presets` next to
`gui.conf`: it can be copied, given away and changed by hand, and one that
has only some of the lines sets only those. The settings being the
device's, presets are to be had while it is connected and is the scope.

At the slow time bases a capture takes long: the device fills all of its
memory first, two and a half screens of it, and gives nothing before it is
done. That is 15 seconds at 500 ms per division and half a minute at one
second. The screen tells how far the capture is.

`Auto` lets the device find settings that show the signal, as its own Auto
key does. It takes the device about a quarter of a minute, in which it
answers nothing. It is there while `Run` is not.

The markers on the edges of the screen can be dragged: channel positions on
the left, the trigger level on the right, the trigger point on top. A double
click centres them. While the pointer is on one, or drags it, what it is at
is told next to it: the position of a channel in divisions and in volts,
the level of the trigger in the volts of its channel.

`Level` of the trigger is in the volts of the channel the trigger is of,
and can be typed in, as `1.5` or `500 mV`. The device has it as a place on
the screen: it reaches as far as the screen does at the scale and the
position of that channel, and moves along with them. `50 %`, or the key
`T`, puts it halfway between the least and the most of that channel on the
screen.

Where a trace is beyond the top or the bottom of the screen there is an
arrow of its colour at that edge: the trace is cut there, and its samples
end a division further.

The wheel of the mouse over the screen is the time base, up for a faster
one, as `←` and `→` are; over the marker of a channel it is the scale of
that channel, up for a smaller one, the trace as much larger. With `Shift`
it is the scale of the channel the trigger is of anywhere on the screen, as
`↑` and `↓` are. A touchpad does the same with two fingers.

The status bar tells what is under the pointer on the screen: the time from
the trigger point and what each trace would be at there, in volts; with
`XY` the volts of both channels, with `Spectrum` the frequency and the
level.

Below 500 ns per division the device samples no faster, every 4 ns: there
are fewer samples on the screen the faster the time base, down to fifteen at
5 ns. Each is marked with a dot once they are far enough apart. With `Smooth`
on the curve between them is the one sin(x)/x interpolation gives, which is
what the signal was if it had nothing at 125 MHz and above; with it off they
are joined by straight lines. The measurements are taken from the samples
either way, but for `Rise` and `Fall`, which are of the curve.

`Retain` keeps the traces of the captures before on the screen, under the
one of the last: for a second, for five, or with `∞` until `Clear` is
pressed. They fade as they get old, and where they pass often they are
brighter than where they pass once. That shows an eye, how much an edge moves
from one capture to the next, and what happens once in many captures. They
are of one set of settings: a change of a scale, a position, the time base
or the trigger starts anew, as do `Smooth` and `Math`. While the scope is
stopped they stay as they are. It is for the `Time` view; the measurements
and what `CSV` saves are of the last capture alone.

With `Graded` the retained traces are in colours for how often they pass a
place of the screen, not in those of their channels: violet where one did,
over blue, green and yellow to red where most do. The last capture is one
of them and is not drawn apart. Brightness alone can not tell what is rare
from what is merely not the most frequent; the colours do, and the screen
shows how the signal is spread. In a stream of bits the widths of pulse
that are the usual ones stand out from the rare long ones, and an edge that
moves shows where it mostly is. The scale is logarithmic, each step of
colour as many times more, so that what happened once is still seen next
to what happens every time. The legend in the header of the screen tells
how many traces the red end stands for: 16 at least, so that a few captures
are not called often. Traces that fade count for less as they do.

![The PDM stream of the first picture with Graded: the levels and the edges that are always there warm, the rare ones violet](screenshots/graded.png)

`Histogram` shows how often each trace is at each level, as bars in a strip
right of the screen, at the levels of the screen: the levels a signal has,
how wide each is with its noise, and between which the trigger is to be. It
is gathered over the captures until `Clear`, or until the settings change,
and of what is between the time cursors if they are on. A row below tells
of how many captures it is, and the mean and the spread of each trace, as
volts. With `Log` the bars are by the logarithm of how often, five decades
of it, so that a level taken once in a thousand samples shows next to the
usual ones. The samples have 25 levels to the division, and each has a bar
of its own. It is for the `Time` view, as `Retain` is: the key `H` goes
there.

The device does not filter before it samples, and for a slow time base it
takes every so-manieth sample and leaves the others out. What a signal has
above half of the sample rate is in the capture all the same, as something
slower: a stream of bits far faster than the samples is a band from its low
level to its high one, and its spectrum is flat and looks like a signal.

The header of the screen tells the sample rate. Wherever half of it is
below what the input lets through, 70 MHz, 40 MHz on a 2x42, or 20 MHz with
the `Limit` of `Bandwidth`, a signal can be aliased: with 70 MHz that is so from
1 µs per division on, with the limit from 5 µs. That alone is not worth a
warning. The header says `Aliasing likely` instead of the rate if the
samples of the capture have little to do with each other, which a signal at
or above half of the sample rate makes them. Pointing at either tells the
numbers.
A faster time base helps, or a low-pass filter before the probe.

Where it goes can be worked out. Sampled at a rate Fs, a frequency shows as
its distance to the nearest multiple of Fs: just above Fs/2 it comes back
down from the right edge of the spectrum, mirrored, and from Fs on it comes
up from the left again.

The PDM stream of the pictures is of 4 Mbit/s. It is no square wave: its
bits are of any pattern, and the fastest they can change, 1010, is 2 MHz.
That is where the noise of such a stream is shaped to, away from the signal
it carries, far below. Each bit lasts all of its 250 ns, and bits like that
have nothing at the multiples of the 4 MHz of the clock: the noise comes
again between each two of them, around 6, 10, 14 MHz and on, weaker each
time, with a dip at every multiple.

At 2 µs per division, the picture of the spectrum further down, the device
samples at 50 MSa/s and half of that is above the 20 MHz of the bandwidth
limit, which is on: nothing can be aliased, and all is where it belongs. The
noise has its peak around 2 MHz and comes again around 6, 10, 14, 18 and
22 MHz, and between them are the dips, at 4, 8, 12, 16 and 20 MHz.

At 5 µs it samples at 20 MSa/s, and the spectrum ends at 10 MHz. What is
between 10 and 20 MHz lies mirrored over what is below 10 MHz: the noise
around 18 and 22 MHz lands around 2 MHz, that around 14 MHz around 6 MHz,
and the dips at 12 and 16 MHz land on those at 8 and 4 MHz, which stay
dips. The picture looks as the stream does, and that is why no warning is
given. In the two dips there is a thin line each, what little of the clock
is in the stream: seen here, where a point of the spectrum is of fewer Hz
and has less of the noise.

![The spectrum at 5 µs per division: aliased, but without a warning](screenshots/spectrum-5us.png)

At 10 µs it samples at 10 MSa/s, and the spectrum ends at 5 MHz. The noise
around 6 and 14 MHz is 4 MHz from 10 and from 20 MHz and lands on the dip
at 4 MHz, which is gone; that around 18 and 22 MHz lands around 2 MHz
again, and the lines of the clock at 8 and 12 MHz, both 2 MHz from 10 MHz,
show there too, where the stream has no line: the peak that is marked. All
of the noise from 5 to 20 MHz is laid over the 5 MHz that are shown,
mirrored, straight and mirrored again: what is shown is the sum of four
bands, and which of it is of the first can not be told.

![The spectrum at 10 µs per division: Aliasing likely](screenshots/spectrum-10us.png)

Below the screen are measurements taken from the captured samples, a table
with a row for each trace and a column for each measurement: voltages, and
frequency, period and duty cycle if the screen holds a whole period. Where
the window is too narrow for all the columns the table goes on below.
`Measure`, in the row below the table, chooses which of them it has. The
box before it, and the key `M`, fold the table away and leave its room to
the screen.
A period is from one rising pass of the middle between the least and the
most of the signal to the next; what is told is the mean of those on the
screen, and the frequency is of that.
`RMS` is of all of the signal, what heats a resistor as much as the signal
does, `AC RMS` of what it changes by, its mean
taken off, as a multimeter set to AC has it; both are of the whole periods
on the screen if there are any.
`+Width` and `-Width` are how long the signal is above and below the
middle between its least and its most in a period.
`Rise` and `Fall` are how long an edge takes from 10 % to 90 % of the way
between the base and the top, the levels the signal is at most often, and
back: the mean of the edges on the screen, of the curve where `Smooth`
draws one. An edge of less than two samples is told as less than them: at
the fastest time bases that is 8 ns, and an edge the device shows in 5 ns
is its own, 70 MHz of bandwidth being that.
They change three times a second, to be read: each is the mean of the
captures shown since the last change. A change of the settings shows the
new values at once; after one of the time base, a scale or a probe there are
none until a capture comes that was taken with it, and the capture shown
can not be saved before. The voltages of a channel are red where its signal
goes beyond what the device captures at its scale and position: they are
off then, and `Vpp` is told as more than what is left of it. So are those
of the math trace, which is made of both.

`Time cursors` and `Voltage cursors` put two cursors each on the screen, to
drag where needed. Times are read from the trigger point, voltages in the
scale of each channel.

`Time`, `XY` and `Spectrum` in the toolbar choose what the screen shows of
a capture. `Time` is volts over time. `XY` is channel 2 over channel 1.
`Spectrum` is the levels of the frequencies in the capture of one trace,
the one chosen with `Of`, up to half the sample rate, in dB of one volt RMS: it is made of all 1200
samples of the capture, and the highest peak is marked
and told in the corner of the graph, the latter as the measurements are:
three times a second, as a mean. `Average` shows the mean of the spectra of
the last 4, 16 or 64 captures in place of that of the last one: noise evens
out, and so do the harmonics that are in one capture and not in the next,
as those a square wave gets when its edges fall between two samples. The
mean starts anew when it is of something else.

`Window` is what the samples are weighted with before. A frequency that
does not fit the capture a whole number of times spreads all over the
spectrum: `Hann` keeps it close to where it is, and is the one for most
signals; a sine between two frequencies of the spectrum shows up to 1.4 dB
too low with it. `Rectangular` is no window, with the narrowest peak and the most
spread: for what fits the capture exactly, or is all within it, as a
burst. There are no others: they are for what a capture of eight bits and
1200 samples does not show.

`Scale` is how many dB a division is: 5, 10 or 20. Less would show nothing,
a capture being of eight bits: from its largest sine down to one step of
them is 48 dB. `Top` is the level at the top of the graph. With `Auto` the
largest sine the screen takes is just below it; without, it is the level
typed in, or dragged: the levels on the left of the graph can be dragged up
and down, and a double click there is `Auto` again.

On the spectrum the rows of the cursors are of `Markers` and `Level
cursors`. The two markers are on the highest peak and on twice its
frequency, where its second harmonic is, and stay with them while `To peak`
is pressed. Released, it leaves them where they are; dragging a marker
releases it, and pressing it puts them back. Each reads the frequency and the level
of the highest point within a few points of where it is, so that it holds
onto a peak it is near, and the row tells how far apart they are, in Hz and
in dB. The cursors of levels are read in dB as well. All of it changes
three times a second, as the peak does.

![The spectrum of the PDM stream at 2 µs per division, Average at 16 captures, its peak marked and told](screenshots/spectrum.png)

`Math`, after the channels, adds a trace computed from both of them, in
volts: their sum, their difference, either way, or their product. It is drawn around the
centre of the screen, at the larger of the two scales, or at the product of
the scales if it is one. It needs both channels on.

`CSV` saves the samples on the screen: the time from the trigger point in
seconds, then the volts of each channel, then the math trace if it is on.
`PNG` saves a picture of the
screen as it is when the button is pressed.

`Device`, the last of the controls of the scope, tells the version of the
program, the model that is connected and whether its firmware has the
patch. `Copy info` copies that, with the system, for a bug report.

The models without a generator, the 2C42 and 2C72, put a square out
instead, 1 kHz when they are switched on. For them `Device` has a
`Test signal` that sets its frequency and how much of the period it is
high, and the `Generator` tab is off.

The `Generator` tab is for the models that have one, the 2D42 and 2D72. Its
controls take over what the generator is set to, changes go to the device as
they are made, within what the device lets choose with its own keys. The
amplitude is that of the peak: 1 V goes from -1 V to 1 V. The
picture shows what the settings make, drawn the way the device computes it:
it is not a measurement. Whether the output is on the device does not tell,
so that is only known once it is turned on or off here.

![The Generator tab, without a device](screenshots/generator.png)

## MCP server

With `MCP server` under `Device` turned on, or with `--mcp`, other programs
of this computer can do what is done at the window: an agent, such as
Claude Code, most of all. It is off unless turned on, listens on
127.0.0.1 alone, at `http://127.0.0.1:2072/mcp` or the port of
`--mcp-port`, has no password and refuses what a page in a browser sends.
`Copy URL` copies where it is. For Claude Code:

    claude mcp add --transport http hanteker http://127.0.0.1:2072/mcp

What a tool does is seen in the window as if it had been done there, and
it is answered when the window is drawn: a window that is hidden or
minimized answers nothing.

| Tool | What it does |
| --- | --- |
| `get_state` | The device, its function, whether it captures, the settings by name, the last error |
| `connect`, `disconnect` | To the device, or with `virtual` to the virtual one |
| `set` | The function, settings of the scope as a preset names them, the mode of the multimeter, the generator or the test signal, the signals of the virtual device |
| `acquire` | `run`, `stop`, `single`, or `auto` as the Auto key of the device |
| `wait_for_capture` | Answers once a capture made with the settings as they are has come |
| `get_measurements` | Vpp, mean, RMS, frequency and the others of the capture shown |
| `get_samples` | The samples as CSV, every so-manieth of them |
| `get_spectrum` | The highest peaks of the spectrum of a channel |
| `preset` | Lists, loads, saves and deletes presets |
| `screenshot` | A picture of the window or of the screen |

The settings have the names and the values they have in the file of a
preset: `ch1_scale` is `mv200`, `time_scale` is `us100`, positions and the
trigger level are in divisions from the centre. The generator is set once
the function is `generator`, which is to be set in a call of its own: it
answers when the device has told what its generator is set to. The test
signal of the models without a generator is set in any function.

## Icon

The window has the icon of the program on Windows, on macOS and under X11.
A window on Wayland has none of its own: it gets the one of the desktop
entry of the program. To have that, and the program in the menu, with
`hanteker_gui` somewhere in the `PATH`:

    install -Dm644 hanteker_gui/assets/hanteker.desktop ~/.local/share/applications/hanteker.desktop
    install -Dm644 hanteker_gui/assets/icon.svg ~/.local/share/icons/hicolor/scalable/apps/hanteker.svg

`assets/icon.svg` is the drawing; `icon.png`, `icon.ico` and `icon.icns` are
made from it.
