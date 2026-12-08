//! The panel of the controls of the scope.

use eframe::egui::{self, RichText};
use hanteker_lib::device::cfg::{
    AwgType, Coupling, Probe, Scale, TimeScale, TriggerMode, TriggerSlope,
};

use hanteker_lib::models::VirtualWaveform;

use crate::analysis::MathOp;
use crate::device::{CaptureRate, WAVEFORMS};
use crate::format::{format_scale, format_volts, parse_volts, pretty_unit};
use crate::screen::{self, CHANNEL_COLORS};
use crate::settings::{H_DIVS, NUM_CHANNELS, UNITS_PER_DIV, V_DIVS, probe_factor};

use super::{
    HantekerApp, Link, VERSION, firmware_told, frequency_control, grid, info, section, stepper,
};

const CAPTURE_RATE_HINT: &str = "After every capture that is read the device sets its inputs \
     anew, with a pulse on their relays. The stock firmware takes 100 ms a channel for that, \
     which is four or five captures in a second. Fast takes 10 ms of pulse and 10 ms of \
     waiting, Fastest 5 and 5, and both leave out a channel that is off. If the traces are \
     not where they are with Stock, or the device clicks while it captures, go back to Stock.";

/// The fastest a signal of the virtual device is: what the inputs of the
/// device it stands for let through.
const SIGNAL_MAX_HZ: u32 = 70_000_000;

fn capture_rate_label(rate: CaptureRate) -> &'static str {
    match rate {
        CaptureRate::Stock => "Stock",
        CaptureRate::Fast => "Fast",
        CaptureRate::Fastest => "Fastest",
    }
}

impl HantekerApp {
    pub(super) fn controls(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            for idx in 0..NUM_CHANNELS {
                self.channel_controls(ui, idx);
            }
            self.math_controls(ui);
            self.horizontal_controls(ui);
            self.trigger_controls(ui);
            if self.virtual_connected() {
                self.signal_controls(ui);
            }
            self.device_controls(ui);
        });
    }

    /// The trace computed from both channels.
    fn math_controls(&mut self, ui: &mut egui::Ui) {
        // What it is set to is kept for when both are on.
        let both = self.settings.enabled_channels().len() == NUM_CHANNELS;
        let math = &mut self.math;
        section(ui, "Math", Some(screen::MATH_COLOR), |ui| {
            ui.add_enabled_ui(both, |ui| {
                grid(ui, "math", |ui| {
                    ui.label("Trace");
                    egui::ComboBox::from_id_salt("math")
                        .selected_text(math.label())
                        .show_ui(ui, |ui| {
                            for op in MathOp::ALL {
                                ui.selectable_value(math, op, op.label());
                            }
                        })
                        .response
                        .on_hover_text(
                            "A trace computed from both channels, in volts. It is drawn \
                             around the centre of the screen.",
                        );
                    ui.end_row();
                });
            })
            .response
            .on_disabled_hover_text("The math trace is of both channels: enable them.");
            if !both && *math != MathOp::Off {
                ui.weak("Not shown: it needs both channels.");
            }
        });
    }

    /// What the channels of the virtual device get.
    fn signal_controls(&mut self, ui: &mut egui::Ui) {
        let signals = &mut self.signals;
        section(ui, "Signals", None, |ui| {
            for (idx, signal) in signals.iter_mut().enumerate() {
                grid(ui, ("signal", idx), |ui| {
                    ui.colored_label(CHANNEL_COLORS[idx], format!("CH{}", idx + 1));
                    let name = |waveform| {
                        WAVEFORMS
                            .iter()
                            .find(|(it, _)| *it == waveform)
                            .map_or("", |(_, name)| name)
                    };
                    egui::ComboBox::from_id_salt(("waveform", idx))
                        .selected_text(name(signal.waveform))
                        .show_ui(ui, |ui| {
                            for (waveform, name) in WAVEFORMS {
                                ui.selectable_value(&mut signal.waveform, waveform, name);
                            }
                        })
                        .response
                        .on_hover_text(
                            "What the virtual device has on this channel, in volts at the \
                             tip of a probe that is what the channel is set to. Generator \
                             is what its generator puts out, as the Generator tab has it.",
                        );
                    ui.end_row();
                    if !matches!(
                        signal.waveform,
                        VirtualWaveform::Sine | VirtualWaveform::Square
                    ) {
                        return;
                    }

                    ui.label("Frequency");
                    // Set through the MCP server it may be a part of a
                    // hertz: that stays until it is changed here.
                    let shown = signal.frequency.round().clamp(1.0, SIGNAL_MAX_HZ as f64) as u32;
                    let mut hz = shown;
                    frequency_control(ui, &mut hz, SIGNAL_MAX_HZ);
                    if hz != shown {
                        signal.frequency = hz as f64;
                    }
                    ui.end_row();

                    ui.label("Amplitude")
                        .on_hover_text("From the lowest to the highest.");
                    ui.add(
                        egui::DragValue::new(&mut signal.amplitude)
                            .range(0.0..=1000.0)
                            .speed(0.01)
                            .suffix(" V"),
                    );
                    ui.end_row();

                    ui.label("Offset");
                    ui.add(
                        egui::DragValue::new(&mut signal.offset)
                            .range(-1000.0..=1000.0)
                            .speed(0.01)
                            .suffix(" V"),
                    );
                    ui.end_row();
                });
            }
        });
    }

    /// The square a device without a generator puts out, and what the
    /// program and the device are, for a bug report.
    fn device_controls(&mut self, ui: &mut egui::Ui) {
        let device = match &self.link {
            Link::Connected(name) => Some((name.as_str(), self.patch)),
            _ => None,
        };
        let has_test_signal = device.is_some() && self.has_generator == Some(false);
        // Until the device has told its frequency there is nothing to change.
        let known = self.test_signal_applied.is_some();
        let max = AwgType::Square.max_frequency();
        let signal = &mut self.test_signal;
        section(ui, "Device", None, |ui| {
            ui.label(format!("Hanteker {VERSION}"));
            if let Some((name, patch)) = device {
                ui.label(format!("{name}, {}", firmware_told(patch)));
            }
            if has_test_signal {
                ui.add_enabled_ui(known, |ui| {
                    grid(ui, "test_signal", |ui| {
                        let hint = "The square the device puts out in place of a generator: \
                             its frequency, and how much of the period it is high.";
                        ui.label("Test signal").on_hover_text(hint);
                        frequency_control(ui, &mut signal.frequency_hz, max);
                        ui.end_row();

                        ui.label("High").on_hover_text(hint);
                        ui.add(egui::Slider::new(&mut signal.duty, 0..=100).suffix(" %"));
                        ui.end_row();
                    });
                });
            }
            let (mcp, remote) = (&mut self.mcp, &self.remote);
            let forced = remote.forced();
            let mut on = forced.unwrap_or(*mcp);
            ui.horizontal(|ui| {
                let changed = ui
                    .add_enabled(forced.is_none(), egui::Checkbox::new(&mut on, "MCP server"))
                    .on_hover_text(
                        "Lets other programs of this computer, an agent most of all, do \
                         what is done at this window: connect, set, capture, measure. Off \
                         unless turned on.",
                    )
                    .on_disabled_hover_text("Set with --mcp or --no-mcp for this run.")
                    .changed();
                if changed {
                    *mcp = on;
                }
                if let Some(url) = remote.url()
                    && ui
                        .small_button("Copy URL")
                        .on_hover_text(format!("{url}\nWhat a client is given to connect."))
                        .clicked()
                {
                    ui.ctx().copy_text(url);
                }
            });
            if let Some(error) = remote.error() {
                ui.colored_label(ui.visuals().warn_fg_color, error);
            }
            if ui
                .button("Copy info")
                .on_hover_text(
                    "Copies the version of the program, the system and the device, for a bug \
                     report.",
                )
                .clicked()
            {
                ui.ctx().copy_text(info(device));
            }
        });
        signal.frequency_hz = signal.frequency_hz.clamp(1, max);
        signal.duty = signal.duty.min(100);
    }

    pub(super) fn channel_controls(&mut self, ui: &mut egui::Ui, idx: usize) {
        let color = CHANNEL_COLORS[idx];
        let channel = &mut self.settings.channels[idx];
        // The scale is told with the probe in it, as on the device.
        let probe = channel.probe.clone();
        section(ui, &format!("Channel {}", idx + 1), Some(color), |ui| {
            ui.checkbox(&mut channel.enabled, "Enabled");
            // One that is off leaves its room to the rest.
            if !channel.enabled {
                return;
            }
            ui.scope(|ui| {
                grid(ui, ("channel", idx), |ui| {
                    ui.label("Scale");
                    stepper(
                        ui,
                        ("scale", idx),
                        &mut channel.scale,
                        Scale::my_iter(),
                        |v| format!("{}/div", format_scale(v, &probe)),
                    );
                    ui.end_row();

                    ui.label("Position");
                    ui.add(
                        egui::Slider::new(&mut channel.offset_div, -V_DIVS / 2.0..=V_DIVS / 2.0)
                            .step_by(0.04)
                            .fixed_decimals(2)
                            .suffix(" div"),
                    );
                    ui.end_row();

                    ui.label("Coupling");
                    ui.horizontal(|ui| {
                        for option in Coupling::my_iter() {
                            let text = option.to_string();
                            ui.selectable_value(&mut channel.coupling, option, text);
                        }
                    });
                    ui.end_row();

                    ui.label("Probe");
                    ui.horizontal(|ui| {
                        for option in Probe::my_iter() {
                            let text = option.to_string().to_lowercase();
                            ui.selectable_value(&mut channel.probe, option, text);
                        }
                    });
                    ui.end_row();

                    ui.label("Bandwidth");
                    ui.checkbox(&mut channel.bw_limit, "Limit");
                    ui.end_row();
                });
            });
        });
    }

    pub(super) fn horizontal_controls(&mut self, ui: &mut egui::Ui) {
        // Only a patched firmware lets it be chosen.
        let can_set_rate = self.connected() && self.patch.is_some_and(|patch| patch.restart_timing);
        let capture_rate = &mut self.capture_rate;
        let settings = &mut self.settings;
        section(ui, "Horizontal", None, |ui| {
            grid(ui, "horizontal", |ui| {
                ui.label("Time base");
                stepper(
                    ui,
                    "time_scale",
                    &mut settings.time_scale,
                    TimeScale::my_iter(),
                    |v| format!("{}/div", pretty_unit(v)),
                );
                ui.end_row();

                ui.label("Position");
                ui.add(
                    egui::Slider::new(&mut settings.time_offset_div, -H_DIVS / 2.0..=H_DIVS / 2.0)
                        .step_by(0.04)
                        .fixed_decimals(2)
                        .suffix(" div"),
                );
                ui.end_row();

                if can_set_rate {
                    ui.label("Capture rate").on_hover_text(CAPTURE_RATE_HINT);
                    egui::ComboBox::from_id_salt("capture_rate")
                        .width(110.0)
                        .selected_text(capture_rate_label(*capture_rate))
                        .show_ui(ui, |ui| {
                            for rate in CaptureRate::ALL {
                                ui.selectable_value(capture_rate, rate, capture_rate_label(rate));
                            }
                        })
                        .response
                        .on_hover_text(CAPTURE_RATE_HINT);
                    ui.end_row();
                }
            });
        });
    }

    pub(super) fn trigger_controls(&mut self, ui: &mut egui::Ui) {
        let can_half = self.can_trigger_at_half();
        let mut half = false;
        let settings = &mut self.settings;
        // The level is in divisions of the screen: in volts it is by the
        // scale and the position of the channel the trigger is of.
        let source = &settings.channels[settings.trigger_source - 1];
        let per_div = source.scale.raw_value() * probe_factor(&source.probe);
        let zero = source.offset_div;
        section(ui, "Trigger", None, |ui| {
            grid(ui, "trigger", |ui| {
                ui.label("Source");
                ui.horizontal(|ui| {
                    for ch in 1..=NUM_CHANNELS {
                        let text = RichText::new(format!("CH{}", ch)).color(CHANNEL_COLORS[ch - 1]);
                        ui.selectable_value(&mut settings.trigger_source, ch, text);
                    }
                });
                ui.end_row();

                ui.label("Mode");
                ui.horizontal(|ui| {
                    for option in TriggerMode::my_iter() {
                        let text = option.to_string();
                        ui.selectable_value(&mut settings.trigger_mode, option, text);
                    }
                });
                ui.end_row();

                ui.label("Slope");
                ui.horizontal(|ui| {
                    for option in TriggerSlope::my_iter() {
                        let text = option.to_string();
                        ui.selectable_value(&mut settings.trigger_slope, option, text);
                    }
                });
                ui.end_row();

                ui.label("Level");
                ui.horizontal(|ui| {
                    ui.spacing_mut().slider_width = 70.0;
                    ui.add(
                        egui::Slider::new(
                            &mut settings.trigger_level_div,
                            -V_DIVS / 2.0..=V_DIVS / 2.0,
                        )
                        .step_by(1.0 / UNITS_PER_DIV as f64)
                        .custom_formatter(|div, _| format_volts((div as f32 - zero) * per_div))
                        .custom_parser(|text| {
                            parse_volts(text).map(|volts| zero as f64 + volts / per_div as f64)
                        }),
                    )
                    .on_hover_text(
                        "In the volts of the channel the trigger is of, as far as the screen \
                         reaches at its scale and position: the device has it as a place on \
                         the screen, and it moves along with the channel. Type it in, or \
                         drag the marker at the right of the screen.",
                    );
                    half = ui
                        .add_enabled(can_half, egui::Button::new("50 %"))
                        .on_hover_text(
                            "Halfway between the least and the most of the signal on the \
                             screen. T",
                        )
                        .clicked();
                });
                ui.end_row();
            });
        });
        if half {
            self.trigger_at_half();
        }
    }
}
