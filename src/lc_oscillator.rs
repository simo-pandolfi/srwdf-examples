// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Series LC oscillator closed by a switch, port of pywdf
//! `examples/lc_oscillator.py` as corrected in pywdf-ref (E5, see
//! `VALIDATION.md`).
//!
//! ```text
//!   ┌── Vs (1 nΩ) ── C1 ── L1 ──┐
//!   └────────── SW1 ────────────┘
//!     (root)
//! ```
//!
//! WDF tree: `RootSwitch` → `SeriesAdaptor(ResistiveVoltageSource,
//! SeriesAdaptor(C1, L1))`. C1 = 1 µF, `L1 = 1 / ((2·π·f)²·C1)`, so the loop
//! resonates at `f`; the source resistance is 1 nΩ (pywdf default), so the
//! loop is practically lossless. The output is the voltage across C1 times
//! the gain `10^(dB/20)`: a step input starts a sine oscillation.
//!
//! The original pywdf example ignored the `closed` argument of the
//! constructor, computed L1 from the frequency only when the frequency
//! changed (L1 = 1000 H until then) and did not track the switch state.

use std::f64::consts::PI;

use srwdf::adaptors::SeriesAdaptor;
use srwdf::circuit::Circuit;
use srwdf::elements::{Capacitor, Inductor, ResistiveVoltageSource, RootSwitch};
use srwdf::node::{WdfNode, WdfRoot};

/// Loop capacitance (F).
pub const CAPACITANCE: f64 = 1.0e-6;
/// Source resistance (Ω): pywdf `ResistiveVoltageSource` default.
pub const SOURCE_RESISTANCE: f64 = 1e-9;
/// Default resonance frequency (Hz) of pywdf `LCOscillator`.
pub const DEFAULT_FREQUENCY: f64 = 442.0;
/// Default output gain (dB) of pywdf `LCOscillator`.
pub const DEFAULT_DECIBELS: f64 = -18.0;
/// Default switch state of pywdf `LCOscillator` (closed).
pub const DEFAULT_CLOSED: bool = true;

/// WDF tree of [`LcOscillator`].
pub type LcOscillatorTree =
    RootSwitch<SeriesAdaptor<ResistiveVoltageSource, SeriesAdaptor<Capacitor, Inductor>>>;

/// LC oscillator with variable frequency, output gain and switch.
///
/// # Example
/// ```
/// use srwdf::circuit::Circuit;
/// use srwdf_examples::LcOscillator;
///
/// let fs = 48_000.0;
/// let mut osc = LcOscillator::new(fs, 440.0, 0.0, true);
/// // A unit step makes C1 oscillate between 0 and 2 V.
/// let y = osc.process_signal(&vec![1.0; fs as usize]);
/// let peak = y.iter().cloned().fold(f64::MIN, f64::max);
/// assert!((peak - 2.0).abs() < 1e-3);
/// ```
pub struct LcOscillator {
    /// WDF tree: `root.next.p1` is the source, `root.next.p2.p1` is C1,
    /// `root.next.p2.p2` is L1.
    pub root: LcOscillatorTree,
    fs: f64,
    frequency: f64,
    decibels: f64,
    gain: f64,
    closed: bool,
}

impl LcOscillator {
    /// Create the oscillator at sample rate `fs` (Hz), resonating at
    /// `frequency` (Hz), with output gain `decibels` (dB) and the switch
    /// closed if `closed`. pywdf defaults: [`DEFAULT_FREQUENCY`],
    /// [`DEFAULT_DECIBELS`], [`DEFAULT_CLOSED`].
    pub fn new(fs: f64, frequency: f64, decibels: f64, closed: bool) -> Self {
        let c1 = Capacitor::new(CAPACITANCE, fs);
        let l1 = Inductor::new(Self::inductance_for(frequency), fs);
        let s2 = SeriesAdaptor::new(c1, l1);
        let s1 = SeriesAdaptor::new(ResistiveVoltageSource::new(SOURCE_RESISTANCE), s2);
        Self {
            root: RootSwitch::new(s1, closed),
            fs,
            frequency,
            decibels,
            gain: Self::decibels_to_gain(decibels),
            closed,
        }
    }

    /// Inductance for resonance at `f` (Hz): `L = 1 / ((2·π·f)²·C)`, same
    /// expression and evaluation order as pywdf.
    #[inline]
    fn inductance_for(f: f64) -> f64 {
        let w = 2.0 * PI * f;
        1.0 / ((w * w) * CAPACITANCE)
    }

    /// Gain for `decibels` (dB): `10^(dB/20)`, as pywdf.
    #[inline]
    fn decibels_to_gain(decibels: f64) -> f64 {
        10f64.powf(decibels / 20.0)
    }

    /// Set frequency (Hz), switch state and output gain (dB), as pywdf
    /// `set_params`. Each parameter is updated only if it changed. A new
    /// frequency changes L1 and marks the root (applied at the next sample);
    /// the switch and the gain change no impedance.
    pub fn set_params(&mut self, frequency: f64, switch_closed: bool, decibels: f64) {
        if self.frequency != frequency {
            self.frequency = frequency;
            if self
                .root
                .next
                .p2
                .p2
                .set_inductance(Self::inductance_for(frequency))
            {
                self.root.request_refresh();
            }
        }
        if switch_closed != self.closed {
            self.closed = switch_closed;
            self.root.set_closed(switch_closed);
        }
        if self.decibels != decibels {
            self.decibels = decibels;
            self.gain = Self::decibels_to_gain(decibels);
        }
    }

    /// Current resonance frequency (Hz).
    #[inline]
    pub fn frequency(&self) -> f64 {
        self.frequency
    }

    /// Current output gain (dB).
    #[inline]
    pub fn decibels(&self) -> f64 {
        self.decibels
    }

    /// `true` if the switch is closed.
    #[inline]
    pub fn is_closed(&self) -> bool {
        self.closed
    }

    /// Current inductance of L1 (H).
    #[inline]
    pub fn inductance(&self) -> f64 {
        self.root.next.p2.p2.inductance()
    }

    /// Current sample rate (Hz).
    #[inline]
    pub fn sample_rate(&self) -> f64 {
        self.fs
    }
}

impl Circuit for LcOscillator {
    #[inline]
    fn process_sample(&mut self, x: f64) -> f64 {
        self.root.next.p1.set_voltage(x);
        self.root.cycle();
        // Output: C1 voltage times the gain.
        self.root.next.p2.p1.wave_to_voltage() * self.gain
    }

    fn update_sample_rate(&mut self, fs: f64) -> bool {
        self.fs = fs;
        let s2 = &mut self.root.next.p2;
        let changed_c1 = s2.p1.prepare(fs);
        let changed_l1 = s2.p2.prepare(fs);
        let changed = changed_c1 || changed_l1;
        if changed {
            self.root.request_refresh();
        }
        changed
    }

    fn reset(&mut self) {
        self.root.reset();
    }
}
