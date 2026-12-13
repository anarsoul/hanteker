use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{ArgAction, Args, CommandFactory, Parser, Subcommand};
use clap_complete::Shell;

use hanteker_lib::device::cfg::{
    AwgType, Coupling, DeviceFunction, Probe, Scale, TimeScale, TriggerMode, TriggerSlope,
};

/// A channel number: 1 or 2.
fn channel_number() -> impl TypedValueParser<Value = usize> {
    PossibleValuesParser::new(["1", "2"]).map(|number| number.parse::<usize>().unwrap())
}

/// Command-line tool for the Hantek 2xx2 handheld oscilloscopes
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) sub_commands: Commands,

    /// Timeout for USB transfers, in milliseconds. `capture` also waits this
    /// long for the device to have a capture
    #[arg(long, default_value_t = 1000)]
    pub(crate) timeout: u64,

    /// Show more log messages: -v for debug, -vv for trace
    #[arg(short, long, action = ArgAction::Count)]
    pub(crate) verbose: u8,

    /// Show fewer log messages: -s for warnings and errors only, -ss for
    /// errors only. Overrides --verbose
    #[arg(short, long, action = ArgAction::Count)]
    pub(crate) silent: u8,

    /// Do not warn about settings that the device screen does not show
    #[arg(long)]
    pub(crate) no_quirks: bool,
}

#[derive(Subcommand, Debug)]
pub(crate) enum Commands {
    /// Start or stop the scope, or switch the device function
    Device(DeviceCli),

    /// Set the time base and the trigger
    Scope(ScopeCli),

    /// Set up a scope channel
    Channel(ChannelCli),

    /// Capture samples and write them to standard output
    Capture(CaptureCli),

    /// Set up and control the signal generator (AWG)
    Awg(AwgCli),

    /// Print the USB information of the device
    Print(PrintCli),

    /// Write a shell completion script to standard output
    Shell(ShellCli),
}

#[derive(Args, Debug)]
pub(crate) struct DeviceCli {
    /// Start the scope (Run)
    #[arg(long)]
    pub(crate) start: bool,

    /// Stop the scope (Stop)
    #[arg(long)]
    pub(crate) stop: bool,

    /// Switch the device to this function
    #[arg(short, long, value_enum)]
    pub(crate) mode: Option<DeviceFunction>,
}

#[derive(Args, Debug)]
pub(crate) struct ScopeCli {
    /// Switch the device to the scope function first
    #[arg(short, long)]
    pub(crate) force_mode: bool,

    /// Time base per division: ns5 is 5 ns/div, s1 is 1 s/div
    #[arg(long, value_enum)]
    pub(crate) time_scale: Option<TimeScale>,

    /// Trigger point position, in seconds right of the screen center.
    /// Converted at the time base in effect after --time-scale
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) time_offset: Option<f32>,

    /// Trigger source channel
    #[arg(long, value_name = "CHANNEL", value_parser = channel_number())]
    pub(crate) trigger_source: Option<usize>,

    /// Trigger slope
    #[arg(long, value_enum)]
    pub(crate) trigger_slope: Option<TriggerSlope>,

    /// Trigger mode
    #[arg(long, value_enum)]
    pub(crate) trigger_mode: Option<TriggerMode>,

    /// Trigger level in volts, as the device screen shows it. Converted at
    /// the source channel's V/div, probe setting and offset, after
    /// --trigger-source. Must be on screen
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) trigger_level: Option<f32>,
}

#[derive(Args, Debug)]
pub(crate) struct ChannelCli {
    /// Switch the device to the scope function first
    #[arg(short, long)]
    pub(crate) force_mode: bool,

    /// Channel to set up
    #[arg(short, long, value_parser = channel_number())]
    pub(crate) channel: usize,

    /// Turn the channel on
    #[arg(long, group = "channel-status")]
    pub(crate) enable: bool,

    /// Turn the channel off
    #[arg(long, group = "channel-status")]
    pub(crate) disable: bool,

    /// Input coupling
    #[arg(long, value_enum)]
    pub(crate) coupling: Option<Coupling>,

    /// Probe attenuation
    #[arg(long, value_enum)]
    pub(crate) probe: Option<Probe>,

    /// Vertical scale without the probe factor: mv10 is 10 mV/div with a
    /// 1:1 probe, 100 mV/div with a 10:1 probe
    #[arg(long, value_enum)]
    pub(crate) scale: Option<Scale>,

    /// Position of the channel's zero level, in volts above the screen
    /// center. Converted at the V/div and probe setting in effect after
    /// --scale and --probe. Must be on screen
    #[arg(long, allow_hyphen_values = true)]
    pub(crate) offset: Option<f32>,

    /// Turn the 20 MHz bandwidth limit on
    #[arg(long, group = "bandwidth-limit-status")]
    pub(crate) enable_bandwidth_limit: bool,

    /// Turn the 20 MHz bandwidth limit off
    #[arg(long, group = "bandwidth-limit-status")]
    pub(crate) disable_bandwidth_limit: bool,
}

#[derive(Args, Debug)]
pub(crate) struct CaptureCli {
    /// Switch the device to the scope function first
    #[arg(short, long)]
    pub(crate) force_mode: bool,

    /// Channel to capture. Repeat for both: -c 1 -c 2
    #[arg(short, long, value_parser = channel_number())]
    pub(crate) channel: Vec<usize>,

    /// Samples per channel in each capture: 64 to 6144 with one channel,
    /// 64 to 3072 with two
    #[arg(long, default_value_t = 1000)]
    pub(crate) capture_chunk: usize,

    /// Number of captures to take. Without it, capturing continues until
    /// interrupted
    #[arg(short, long)]
    pub(crate) num_captures: Option<usize>,
}

#[derive(Args, Debug)]
pub(crate) struct PrintCli {}

#[derive(Args, Debug)]
pub(crate) struct ShellCli {
    /// Program name to complete. Default: the name this program was run as
    #[arg(short, long)]
    pub(crate) name_override: Option<String>,

    /// Shell to write the script for
    #[arg(short, long, value_enum)]
    pub(crate) shell: Shell,
}

#[derive(Args, Debug)]
pub(crate) struct AwgCli {
    /// Switch the device to the AWG function first
    #[arg(short, long)]
    pub(crate) force_mode: bool,

    /// Waveform
    #[arg(short, long, value_enum)]
    pub(crate) r#type: Option<AwgType>,

    /// Frequency in Hz, 1 or more. Models without an AWG (2C42, 2C72) use it
    /// for their square-wave output
    #[arg(long)]
    pub(crate) frequency: Option<u32>,

    /// Peak amplitude in volts, 0 to 2.5: 1 gives a signal from -1 V to 1 V
    #[arg(short, long)]
    pub(crate) amplitude: Option<f32>,

    /// DC offset in volts, -2.5 to 2.5
    #[arg(short, long, allow_hyphen_values = true)]
    pub(crate) offset: Option<f32>,

    /// Square-wave duty cycle, 0 to 1. Models without an AWG (2C42, 2C72)
    /// use it for their square-wave output
    #[arg(long)]
    pub(crate) duty_square: Option<f32>,

    /// Fraction of the ramp period spent rising, 0 to 1
    #[arg(long)]
    pub(crate) duty_ramp: Option<f32>,

    /// Fraction of the trapezoid period spent rising, 0 to 1. Requires
    /// --duty-trap-high and --duty-trap-low
    #[arg(long)]
    pub(crate) duty_trap_rise: Option<f32>,

    /// Fraction of the trapezoid period spent high, 0 to 1. Requires
    /// --duty-trap-rise and --duty-trap-low
    #[arg(long)]
    pub(crate) duty_trap_high: Option<f32>,

    /// Fraction of the trapezoid period spent falling (not low), 0 to 1.
    /// Requires --duty-trap-rise and --duty-trap-high. The three together
    /// must not exceed 1; the signal is low for the rest of the period
    #[arg(long)]
    pub(crate) duty_trap_low: Option<f32>,

    /// Turn the AWG output off
    #[arg(long)]
    pub(crate) stop: bool,

    /// Turn the AWG output on
    #[arg(long)]
    pub(crate) start: bool,
}

pub(crate) fn cli_command() -> clap::Command {
    Cli::command()
}

pub(crate) fn cli_parse() -> Cli {
    Cli::parse()
}
