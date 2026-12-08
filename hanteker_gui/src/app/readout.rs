//! The measurements below the screen.

use std::time::Instant;

use eframe::egui::{self, RichText};

use crate::analysis::Math;
use crate::format::{format_math, format_si, format_volts};
use crate::screen::{CHANNEL_COLORS, MATH_CHANNEL};
use crate::{measure, screen};

use super::{HantekerApp, WARN_COLOR};

/// As wide as what `format_volts` makes gets, with a sign and without one,
/// and what `format_math` makes of volts squared.
const WIDEST_VOLTS: &str = "-888 mV";

const WIDEST_VOLTS_POSITIVE: &str = "888 mV";

const WIDEST_MATH: &str = "-88.8888 V²";

/// In place of a measurement there is none of.
const NO_VALUE: &str = "—";

/// A measurement in a row of them, in room enough for `widest`, the name at
/// the left of it and the value at the right: a value that gets longer or
/// shorter from one capture to the next, a sign coming and going, is neither
/// to push the ones after it about nor to move its own last digits.
fn measurement(ui: &mut egui::Ui, name: &str, value: &str, widest: &str) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let color = ui.visuals().text_color();
    let width_of = |text: String| {
        ui.painter()
            .layout_no_wrap(text, font.clone(), color)
            .size()
            .x
    };
    let width = width_of(format!("{name} {widest}")).max(width_of(format!("{name} {value}")));
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    let painter = ui.painter();
    painter.text(
        rect.left_center(),
        egui::Align2::LEFT_CENTER,
        name,
        font.clone(),
        color,
    );
    painter.text(
        rect.right_center(),
        egui::Align2::RIGHT_CENTER,
        value,
        font,
        color,
    );
    response
}

impl HantekerApp {
    /// Adds the measurements of a capture that is new, or of the last one
    /// at settings that are, to what is shown.
    pub(super) fn measure(&mut self, ctx: &egui::Context, math: Option<&Math>) {
        let of = (self.captures, self.settings.clone(), self.math);
        if self.traces_stale() {
            // Not in the units shown, until the next capture.
            self.readout.clear();
            self.readout_of = None;
        } else if self.readout_of.as_ref() != Some(&of) {
            if self
                .readout_of
                .as_ref()
                .is_none_or(|(_, settings, math)| (settings, *math) != (&of.1, of.2))
            {
                self.readout.clear();
            }
            self.readout.add(measure::rows(
                &self.traces,
                |channel| self.volts_of(channel),
                self.settings.time_scale.secs_per_div(),
                math,
            ));
            self.readout_of = Some(of);
        }
        // Drawn again when it is due, whether captures come or not.
        if let Some(due) = self.readout.update(Instant::now()) {
            ctx.request_repaint_after(due);
        }
    }

    /// The measurements as `measure` has them shown.
    pub(super) fn readout(&self, ui: &mut egui::Ui, math: Option<&Math>) {
        if self.traces.is_empty() {
            ui.weak("No data captured yet.");
            return;
        }
        // Each has its place whether there is a value or not: one that
        // comes and goes with the captures is not to move the others, nor
        // to make the row longer and shorter.
        let or_none = |value: Option<String>| value.unwrap_or(NO_VALUE.to_owned());
        if let Some(math) = math
            && let Some(values) = self.readout.row(MATH_CHANNEL)
        {
            let value = |idx: usize| or_none(values[idx].map(|v| format_math(v as f32, math.unit)));
            ui.horizontal(|ui| {
                ui.colored_label(screen::MATH_COLOR, RichText::new("M").strong());
                ui.label(self.math.label());
                ui.separator();
                let widest = if math.unit == "V" {
                    WIDEST_VOLTS
                } else {
                    WIDEST_MATH
                };
                measurement(ui, "Peak to peak", &value(measure::PP), widest);
                ui.separator();
                measurement(ui, "Mean", &value(measure::MEAN), widest);
                ui.separator();
                measurement(ui, "Min", &value(measure::MIN), widest);
                ui.separator();
                measurement(ui, "Max", &value(measure::MAX), widest);
            });
        }
        for trace in &self.traces {
            let Some(values) = self.readout.row(trace.channel) else {
                continue;
            };
            let volts = |idx: usize| or_none(values[idx].map(|v| format_volts(v as f32)));
            ui.horizontal(|ui| {
                ui.colored_label(
                    CHANNEL_COLORS[trace.channel - 1],
                    RichText::new(format!("CH{}", trace.channel)).strong(),
                );
                measurement(ui, "Vpp", &volts(measure::PP), WIDEST_VOLTS_POSITIVE);
                ui.separator();
                measurement(ui, "Mean", &volts(measure::MEAN), WIDEST_VOLTS);
                ui.separator();
                measurement(ui, "Min", &volts(measure::MIN), WIDEST_VOLTS);
                ui.separator();
                measurement(ui, "Max", &volts(measure::MAX), WIDEST_VOLTS);
                ui.separator();
                measurement(ui, "RMS", &volts(measure::RMS), WIDEST_VOLTS_POSITIVE);

                let period = values[measure::PERIOD];
                let no_period = |response: egui::Response| {
                    if period.is_none() {
                        response.on_hover_text(
                            "Needs at least one whole period of the signal on the screen.",
                        );
                    }
                };
                ui.separator();
                // Of the mean period: the mean of frequencies is not the
                // frequency of it.
                let freq = period.map(|period| format_si(1.0 / period, "Hz"));
                no_period(measurement(ui, "Freq", &or_none(freq), "888.888 kHz"));
                ui.separator();
                let time = period.map(|period| format_si(period, "s"));
                no_period(measurement(ui, "Period", &or_none(time), "888.888 ms"));
                ui.separator();
                let duty = values[measure::DUTY].map(|duty| format!("{:.1} %", duty * 100.0));
                no_period(measurement(ui, "Duty", &or_none(duty), "100.0 %"));
                // Last, not to move the others when it comes and goes.
                if trace.clipped {
                    ui.separator();
                    ui.colored_label(WARN_COLOR, "Clipped").on_hover_text(
                        "The signal goes beyond what the device captures at this scale and \
                         position: Vpp, Min, Max, Mean and RMS may be off. A larger scale \
                         shows all of it.",
                    );
                }
            });
        }
    }
}
