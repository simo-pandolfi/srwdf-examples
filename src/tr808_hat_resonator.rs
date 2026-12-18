// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! TR-808 hi-hat resonator, port of pywdf `examples/tr_808_hatresonator.py`.
//!
//! Band-pass resonator built around an op-amp (gain `Ag = 100`, input
//! resistance 1 GΩ, output resistance 0.1 Ω, inside the scattering matrix).
//! WDF tree, as in pywdf: `RootRTypeAdaptor` with five ports, in this order:
//!
//! | Port | Element |
//! |---|---|
//! | 0 | `SeriesAdaptor(Vin, C4)`: resistive source 22 kΩ and C4 = 1 nF |
//! | 1 | R197, feedback resistor `Rfb` = 82 kΩ |
//! | 2 | C58 |
//! | 3 | C59 |
//! | 4 | R196, `R_g = 10000^((1 − resonance)^0.37)` Ω |
//!
//! C58 = C59 = `1 / (2·π·cutoff·√(Rfb·R_g))`. The input is negated on the
//! source, as in pywdf; the output is the sum of the R196 and C59 port
//! voltages. The scattering matrix is generated from the pywdf code by
//! `py_wrapper/tools/gen_scatter.py`; the root uses the standard sample order
//! (E1 in `VALIDATION.md`).
//!
//! The scattering matrix corresponds to the network recovered in
//! `VALIDATION.md` (op-amp output resistance −0.1 Ω, input source in series
//! with the inverting input, output `2·V(A) − V(C)`), which is not a physical
//! circuit: the model is faithful to the pywdf example, not to the TR-808.

use std::f64::consts::PI;

use srwdf::adaptors::SeriesAdaptor;
use srwdf::adaptors::rtype::{RootRTypeAdaptor, Scatter};
use srwdf::circuit::Circuit;
use srwdf::elements::{Capacitor, ResistiveVoltageSource, Resistor};
use srwdf::node::{WdfNode, WdfRoot};

use crate::scatter::tr808_hat_resonator::scatter;

/// Source resistance (Ω).
pub const SOURCE_RESISTANCE: f64 = 22e3;
/// Input capacitor C4 (F).
pub const C4: f64 = 1e-9;
/// Feedback resistor R197 (Ω).
pub const RFB: f64 = 82e3;
/// Initial value of R197 (Ω) in the pywdf constructor, replaced by [`RFB`].
const R197_INITIAL: f64 = 820e3;
/// Initial value of C58 and C59 (F) in the pywdf constructor.
const C_INITIAL: f64 = 0.027e-6;
/// Initial value of R196 (Ω) in the pywdf constructor.
const R196_INITIAL: f64 = 680.0;

/// Scattering matrix of the resonator (generated from pywdf).
#[derive(Debug, Clone, Copy, Default)]
pub struct Tr808Scatter;

impl Scatter<5> for Tr808Scatter {
    #[inline]
    fn scatter(&mut self, rp: &[f64; 5], s: &mut [[f64; 5]; 5]) -> f64 {
        scatter(rp, s)
    }
}

/// WDF tree of [`Tr808HatResonator`].
pub type Tr808HatResonatorTree = RootRTypeAdaptor<
    (
        SeriesAdaptor<ResistiveVoltageSource, Capacitor>,
        Resistor,
        Capacitor,
        Capacitor,
        Resistor,
    ),
    Tr808Scatter,
    5,
>;

/// TR-808 hi-hat resonator with variable cutoff and resonance.
///
/// # Example
/// ```
/// use srwdf::circuit::Circuit;
/// use srwdf_examples::Tr808HatResonator;
///
/// let fs = 48_000.0;
/// let mut hr = Tr808HatResonator::new(fs, 1_000.0, 0.4);
/// let ir = hr.get_impulse_response(fs as usize, 1.0);
/// assert!(ir.iter().all(|v| v.is_finite()));
///
/// hr.set_cutoff(2_000.0); // applied at the next sample
/// assert_eq!(hr.cutoff(), 2_000.0);
/// ```
pub struct Tr808HatResonator {
    /// WDF tree: `root.ports.0.p1` is the source, `root.ports.0.p2` is C4,
    /// `root.ports.1` R197, `root.ports.2` C58, `root.ports.3` C59,
    /// `root.ports.4` R196.
    pub root: Tr808HatResonatorTree,
    fs: f64,
    cutoff: f64,
    resonance: f64,
}

impl Tr808HatResonator {
    /// Create the resonator at sample rate `fs` (Hz) with cutoff `cutoff`
    /// (Hz) and resonance `resonance` (0 to 1).
    pub fn new(fs: f64, cutoff: f64, resonance: f64) -> Self {
        let s1 = SeriesAdaptor::new(
            ResistiveVoltageSource::new(SOURCE_RESISTANCE),
            Capacitor::new(C4, fs),
        );
        let ports = (
            s1,
            Resistor::new(R197_INITIAL),
            Capacitor::new(C_INITIAL, fs),
            Capacitor::new(C_INITIAL, fs),
            Resistor::new(R196_INITIAL),
        );
        let mut hr = Self {
            root: RootRTypeAdaptor::new(ports, Tr808Scatter),
            fs,
            cutoff,
            resonance,
        };
        hr.set_components();
        hr
    }

    /// `R_g` for the current resonance and the capacitance for the current
    /// cutoff, with the expressions and evaluation order of pywdf.
    fn component_values(&self) -> (f64, f64) {
        let r_g = 10000f64.powf((1.0 - self.resonance).powf(0.37));
        let c = 1.0 / (2.0 * PI * self.cutoff * (RFB * r_g).sqrt());
        (r_g, c)
    }

    /// pywdf `__set_components`: R197, R196, C58 and C59 from cutoff and
    /// resonance; marks the root if any value changed.
    fn set_components(&mut self) {
        let (r_g, c) = self.component_values();
        let p = &mut self.root.ports;
        let changed = [
            p.1.set_resistance(RFB),
            p.4.set_resistance(r_g),
            p.2.set_capacitance(c),
            p.3.set_capacitance(c),
        ];
        if changed.contains(&true) {
            self.root.request_refresh();
        }
    }

    /// Change the cutoff (Hz); applied at the next sample.
    pub fn set_cutoff(&mut self, cutoff: f64) {
        if self.cutoff != cutoff {
            self.cutoff = cutoff;
            self.set_components();
        }
    }

    /// Change the resonance (0 to 1); applied at the next sample.
    pub fn set_resonance(&mut self, resonance: f64) {
        if self.resonance != resonance {
            self.resonance = resonance;
            self.set_components();
        }
    }

    /// Current cutoff (Hz).
    #[inline]
    pub fn cutoff(&self) -> f64 {
        self.cutoff
    }

    /// Current resonance.
    #[inline]
    pub fn resonance(&self) -> f64 {
        self.resonance
    }

    /// Current sample rate (Hz).
    #[inline]
    pub fn sample_rate(&self) -> f64 {
        self.fs
    }
}

impl Circuit for Tr808HatResonator {
    #[inline]
    fn process_sample(&mut self, x: f64) -> f64 {
        // The input is negated on the source, as in pywdf.
        self.root.ports.0.p1.set_voltage(-x);
        self.root.cycle();
        self.root.ports.4.wave_to_voltage() + self.root.ports.3.wave_to_voltage()
    }

    fn update_sample_rate(&mut self, fs: f64) -> bool {
        self.fs = fs;
        let p = &mut self.root.ports;
        let changed = [p.0.p2.prepare(fs), p.2.prepare(fs), p.3.prepare(fs)];
        let changed = changed.contains(&true);
        if changed {
            self.root.request_refresh();
        }
        changed
    }

    fn reset(&mut self) {
        self.root.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cutoff and resonance changed and restored give back the same output.
    #[test]
    fn parameter_round_trip() {
        let fs = 48_000.0;
        let mut hr = Tr808HatResonator::new(fs, 1_000.0, 0.4);
        let y0 = hr.get_impulse_response(4_800, 1.0);
        hr.set_cutoff(3_000.0);
        hr.set_resonance(0.8);
        assert_ne!(hr.get_impulse_response(4_800, 1.0), y0);
        hr.set_cutoff(1_000.0);
        hr.set_resonance(0.4);
        assert_eq!(hr.get_impulse_response(4_800, 1.0), y0);
    }

    /// Same output as a resonator built with the final parameters.
    #[test]
    fn setters_match_constructor() {
        let fs = 48_000.0;
        let mut hr = Tr808HatResonator::new(fs, 1_000.0, 0.4);
        hr.set_cutoff(2_500.0);
        hr.set_resonance(0.7);
        let mut direct = Tr808HatResonator::new(fs, 2_500.0, 0.7);
        assert_eq!(
            hr.get_impulse_response(4_800, 1.0),
            direct.get_impulse_response(4_800, 1.0)
        );
        assert_eq!(hr.root.s_matrix(), direct.root.s_matrix());
    }

    /// The resonance sets the peak: a higher resonance gives a larger
    /// impulse response.
    #[test]
    fn resonance_raises_the_peak() {
        let peak = |res: f64| {
            let mut hr = Tr808HatResonator::new(48_000.0, 1_000.0, res);
            hr.get_impulse_response(4_800, 1.0)
                .iter()
                .fold(0.0_f64, |m, v| m.max(v.abs()))
        };
        assert!(peak(0.9) > peak(0.5));
        assert!(peak(0.5) > peak(0.2));
    }
}
