# Hanteker

A library for controlling the Hantek 2xx2 handheld oscilloscopes (2C42,
2C72, 2D42, 2D72) over USB: scope settings, captures, the multimeter and
the signal generator.

```rust
use std::time::Duration;

use hanteker_lib::models::hantek2xx2::Hantek2xx2;

let mut hantek = Hantek2xx2::open(Duration::from_millis(1000))?;
println!("{}", hantek.device_info());
println!("{:?}", hantek.read_scope_settings()?);
let samples = hantek.capture(&[1], 1200)?;
hantek.close()?;
```

`open` claims the device, and it stays claimed until `close` is called or
the `Hantek2xx2` is dropped. The USB library used underneath is not part of
the API.

With the `cli` feature, the settings enums can be used as values of clap
arguments.

## User interfaces

Both are in the [same repository](https://github.com/hkoosha/hanteker):

- a CLI, [hanteker\_cli](https://crates.io/crates/hanteker_cli)
- a GUI, `hanteker_gui`

Tested with a Hantek 2C72 on Linux, macOS and Windows.

## Disclaimer

I take no responsibility if this program breaks your oscilloscope. Use it
at your own risk.
