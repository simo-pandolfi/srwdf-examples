// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Passive second-order RC low-pass, port of pywdf `examples/passivelpf.py`
//! as corrected in pywdf-ref (E4, see `VALIDATION.md`).
//!
//! ```text
//!   Vs ─── R1 ───┬─── R2 ───┬───
//!   (root)       C1         C2 (output)
//!                ╧          ╧
//! ```
//!
//! WDF tree: `IdealVoltageSource` → `SeriesAdaptor(R1, ParallelAdaptor(C1,
//! SeriesAdaptor(R2, C2)))`. R1 = 10 Ω, R2 = 10 kΩ, C1 = C2 =
//! `1 / (Z·2·π·cutoff)` with Z = 800 Ω, as in pywdf. The output is the
//! voltage across C2.
//!
//! The original pywdf example connected the source to the parallel adaptor
//! instead of the series one, leaving R1 out of the circuit and C1 directly
//! across the ideal source (no effect on the output).

use std::f64::consts::PI;

use srwdf::adaptors::{ParallelAdaptor, SeriesAdaptor};
use srwdf::circuit::Circuit;
use srwdf::elements::{Capacitor, IdealVoltageSource, Resistor};
use srwdf::node::{WdfNode, WdfRoot};

/// Series resistor at the input (Ω).
pub const R1: f64 = 10.0;
/// Series resistor of the second section (Ω).
pub const R2: f64 = 1e4;
/// Reference impedance of the capacitance formula (Ω).
pub const Z: f64 = 800.0;
/// Default cutoff parameter (Hz) of pywdf `PassiveLPF`.
pub const DEFAULT_CUTOFF: f64 = 1000.0;

/// WDF tree of [`PassiveLpf`].
pub type PassiveLpfTree = IdealVoltageSource<
    SeriesAdaptor<Resistor, ParallelAdaptor<Capacitor, SeriesAdaptor<Resistor, Capacitor>>>,
>;

/// Passive RC-RC low-pass with variable cutoff.
///
/// # Example
/// ```
/// use srwdf::circuit::Circuit;
/// use srwdf_examples::PassiveLpf;
///
/// let mut lpf = PassiveLpf::new(44_100.0, 1_000.0);
/// // Unity DC gain: a long step settles at 1.
/// let y = lpf.process_signal(&vec![1.0; 44_100]);
/// assert!((y[44_099] - 1.0).abs() < 1e-9);
///
/// lpf.set_cutoff(2_000.0); // applied at the next sample
/// assert_eq!(lpf.cutoff(), 2_000.0);
/// ```
pub struct PassiveLpf {
    /// WDF tree: `root.next.p1` is R1, `root.next.p2.p1` is C1,
    /// `root.next.p2.p2.p1` is R2, `root.next.p2.p2.p2` is C2.
    pub root: PassiveLpfTree,
    fs: f64,
    cutoff: f64,
}

impl PassiveLpf {
    /// Create the filter at sample rate `fs` (Hz) with parameter `cutoff`
    /// (Hz), which sets both capacitances. pywdf default:
    /// [`DEFAULT_CUTOFF`].
    pub fn new(fs: f64, cutoff: f64) -> Self {
        let c = Self::capacitance_for(cutoff);
        let s1 = SeriesAdaptor::new(Resistor::new(R2), Capacitor::new(c, fs));
        let p1 = ParallelAdaptor::new(Capacitor::new(c, fs), s1);
        let s2 = SeriesAdaptor::new(Resistor::new(R1), p1);
        Self {
            root: IdealVoltageSource::new(s2),
            fs,
            cutoff,
        }
    }

    /// Capacitance for parameter `fc` (Hz): `C = (1 / Z) / (2·π·fc)`, same
    /// expression and evaluation order as pywdf.
    #[inline]
    fn capacitance_for(fc: f64) -> f64 {
        (1.0 / Z) / (2.0 * PI * fc)
    }

    /// Change the cutoff parameter (Hz).
    ///
    /// As in pywdf, nothing happens if the value is unchanged. Otherwise both
    /// capacitances are updated and the root is marked: the change is
    /// applied at the start of the next sample.
    pub fn set_cutoff(&mut self, new_cutoff: f64) {
        if self.cutoff != new_cutoff {
            self.cutoff = new_cutoff;
            let c = Self::capacitance_for(new_cutoff);
            let p1 = &mut self.root.next.p2;
            let changed_c1 = p1.p1.set_capacitance(c);
            let changed_c2 = p1.p2.p2.set_capacitance(c);
            if changed_c1 || changed_c2 {
                self.root.request_refresh();
            }
        }
    }

    /// Current cutoff parameter (Hz).
    #[inline]
    pub fn cutoff(&self) -> f64 {
        self.cutoff
    }

    /// Current capacitance of C1 and C2 (F).
    #[inline]
    pub fn capacitance(&self) -> f64 {
        self.root.next.p2.p1.capacitance()
    }

    /// Current sample rate (Hz).
    #[inline]
    pub fn sample_rate(&self) -> f64 {
        self.fs
    }
}

impl Circuit for PassiveLpf {
    #[inline]
    fn process_sample(&mut self, x: f64) -> f64 {
        self.root.set_voltage(x);
        self.root.cycle();
        // Output: C2 voltage.
        self.root.next.p2.p2.p2.wave_to_voltage()
    }

    fn update_sample_rate(&mut self, fs: f64) -> bool {
        self.fs = fs;
        let p1 = &mut self.root.next.p2;
        let changed_c1 = p1.p1.prepare(fs);
        let changed_c2 = p1.p2.p2.prepare(fs);
        let changed = changed_c1 || changed_c2;
        if changed {
            self.root.request_refresh();
        }
        changed
    }

    fn reset(&mut self) {
        self.root.reset();
    }
}
