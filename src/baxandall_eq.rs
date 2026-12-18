// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Passive Baxandall bass/treble equaliser, port of pywdf
//! `examples/baxandalleq.py` with the corrections of pywdf-ref E9–E11 (see
//! `VALIDATION.md`), which align it with the C++ model of J. Chowdhury from
//! which the pywdf example was ported.
//!
//! ```text
//! Vin ── Ca ── in ─┬─ Resa ─ (Pb+ ∥ Cb) ── m ── (Pb− ∥ Cc) ─ Resb ── GND
//!                  │                       │
//!                  │                      Resc
//!                  │                       │
//!                  └─ Cd ─ (Pt+ ∥ Resd) ── out ── (Pt− ∥ Rese) ─ Ce ── GND
//!                                          │
//!                                          Rl ── GND
//! ```
//!
//! The network between `in`, `m`, `out` and ground is a bridge (four nodes,
//! six branches), so it needs an R-type adaptor. Its ports, in this order:
//!
//! | Port | Branch | Elements |
//! |---|---|---|
//! | 0 | in–out | `SeriesAdaptor(Cd, ParallelAdaptor(Pt+, Resd))` |
//! | 1 | out–GND | `ParallelAdaptor(Rl, SeriesAdaptor(Ce, ParallelAdaptor(Pt−, Rese)))` |
//! | 2 | m–out | Resc |
//! | 3 | m–GND | `SeriesAdaptor(Resb, ParallelAdaptor(Pb−, Cc))` |
//! | 4 | in–m | `SeriesAdaptor(Resa, ParallelAdaptor(Pb+, Cb))` |
//! | 5 | GND–in | source and Ca |
//!
//! [`BaxandallEq`] is pywdf `BaxandallEQ`: port 5 is the up-port of an
//! `RTypeAdaptor`, under `SeriesAdaptor(R-type, Ca)` and an ideal source.
//! [`UnadaptedBaxandallEq`] is pywdf `UnadaptedBaxandallEQ`: a root R-type
//! adaptor with `SeriesAdaptor(source 1 nΩ, Ca)` as port 5. The two give the
//! same output to rounding. The output is the voltage across Rl.
//!
//! Controls: `bass` and `treble` from 0 to 1 set the two halves of the 100 kΩ
//! potentiometers (`Pb+ = Pb·bass`, `Pb− = Pb·(1 − bass)`, the same for
//! treble), clamped to `[1e-20, 0.99999999999999]` as in pywdf. For both
//! controls 0 is the maximum boost and 1 the maximum cut.
//!
//! Corrections from the original pywdf example: `set_treble` set `Pt+` twice
//! and never `Pt−` (E9); `Ca` was 1e6 F instead of 1 µF (E10); `Cc` was
//! 22 nF instead of 220 nF (E11). The scattering matrices are generated from
//! the pywdf code by `py_wrapper/tools/gen_scatter.py`.

use srwdf::adaptors::rtype::{RTypeAdaptor, RootRTypeAdaptor, Scatter};
use srwdf::adaptors::{ParallelAdaptor, SeriesAdaptor};
use srwdf::circuit::Circuit;
use srwdf::elements::{Capacitor, IdealVoltageSource, ResistiveVoltageSource, Resistor};
use srwdf::node::{WdfNode, WdfRoot};

use crate::scatter::{baxandall_eq, unadapted_baxandall_eq};

/// Treble potentiometer (Ω).
pub const PT: f64 = 100.0e3;
/// Bass potentiometer (Ω).
pub const PB: f64 = 100.0e3;
/// Input coupling capacitor Ca (F) (E10: 1e6 F in the original pywdf).
pub const CA: f64 = 1e-6;
/// Bass capacitor Cb (F).
pub const CB: f64 = 22e-9;
/// Bass capacitor Cc (F) (E11: 22 nF in the original pywdf).
pub const CC: f64 = 220e-9;
/// Treble capacitor Cd (F).
pub const CD: f64 = 6.4e-9;
/// Treble capacitor Ce (F).
pub const CE: f64 = 64e-9;
/// Load resistor Rl (Ω).
pub const RL: f64 = 1e6;
/// Source resistance of [`UnadaptedBaxandallEq`] (Ω): pywdf
/// `ResistiveVoltageSource` default.
pub const SOURCE_RESISTANCE: f64 = 1e-9;
/// Smallest control value: 0 and below are replaced by it (pywdf).
const CONTROL_MIN: f64 = 1e-20;
/// Largest control value: 1 and above are replaced by it (pywdf).
const CONTROL_MAX: f64 = 0.99999999999999;

/// Port 0, in–out: `Cd + (Pt+ ∥ Resd)`.
pub type PortA = SeriesAdaptor<Capacitor, ParallelAdaptor<Resistor, Resistor>>;
/// Port 1, out–GND: `Rl ∥ (Ce + (Pt− ∥ Rese))`.
pub type PortB =
    ParallelAdaptor<Resistor, SeriesAdaptor<Capacitor, ParallelAdaptor<Resistor, Resistor>>>;
/// Port 3, m–GND: `Resb + (Pb− ∥ Cc)`; port 4, in–m: `Resa + (Pb+ ∥ Cb)`.
pub type PortDE = SeriesAdaptor<Resistor, ParallelAdaptor<Resistor, Capacitor>>;
/// The five ports shared by both versions (ports 0 to 4).
pub type BaxandallPorts = (PortA, PortB, Resistor, PortDE, PortDE);

/// Scattering matrix of [`BaxandallEq`] (generated from pywdf).
#[derive(Debug, Clone, Copy, Default)]
pub struct BaxandallScatter;

impl Scatter<6> for BaxandallScatter {
    #[inline]
    fn scatter(&mut self, rp: &[f64; 6], s: &mut [[f64; 6]; 6]) -> f64 {
        baxandall_eq::scatter(rp, s)
    }
}

/// Scattering matrix of [`UnadaptedBaxandallEq`] (generated from pywdf).
#[derive(Debug, Clone, Copy, Default)]
pub struct UnadaptedBaxandallScatter;

impl Scatter<6> for UnadaptedBaxandallScatter {
    #[inline]
    fn scatter(&mut self, rp: &[f64; 6], s: &mut [[f64; 6]; 6]) -> f64 {
        unadapted_baxandall_eq::scatter(rp, s)
    }
}

/// WDF tree of [`BaxandallEq`].
pub type BaxandallEqTree = IdealVoltageSource<
    SeriesAdaptor<RTypeAdaptor<BaxandallPorts, BaxandallScatter, 6, 5>, Capacitor>,
>;

/// WDF tree of [`UnadaptedBaxandallEq`].
pub type UnadaptedBaxandallEqTree = RootRTypeAdaptor<
    (
        PortA,
        PortB,
        Resistor,
        PortDE,
        PortDE,
        SeriesAdaptor<ResistiveVoltageSource, Capacitor>,
    ),
    UnadaptedBaxandallScatter,
    6,
>;

/// The five ports with the potentiometers at their midpoint, as the pywdf
/// constructor builds them before applying the controls.
fn build_ports(fs: f64) -> BaxandallPorts {
    let half_pt = PT * 0.5;
    let half_pb = PB * 0.5;
    let s4 = SeriesAdaptor::new(
        Capacitor::new(CD, fs),
        ParallelAdaptor::new(Resistor::new(half_pt), Resistor::new(10e3)),
    );
    let p1 = ParallelAdaptor::new(
        Resistor::new(RL),
        SeriesAdaptor::new(
            Capacitor::new(CE, fs),
            ParallelAdaptor::new(Resistor::new(half_pt), Resistor::new(1e3)),
        ),
    );
    let resc = Resistor::new(10e3);
    let s3 = SeriesAdaptor::new(
        Resistor::new(1e3),
        ParallelAdaptor::new(Resistor::new(half_pb), Capacitor::new(CC, fs)),
    );
    let s2 = SeriesAdaptor::new(
        Resistor::new(10e3),
        ParallelAdaptor::new(Resistor::new(half_pb), Capacitor::new(CB, fs)),
    );
    (s4, p1, resc, s3, s2)
}

/// Control value clamped as in pywdf.
fn clamp_control(v: f64) -> f64 {
    if v <= 0.0 {
        CONTROL_MIN
    } else if v >= 1.0 {
        CONTROL_MAX
    } else {
        v
    }
}

/// Set the two halves of the bass potentiometer, `Pb+` in port 4 (`s2`) and
/// `Pb−` in port 3 (`s3`), in the pywdf order; `true` if any changed.
fn apply_bass(s3: &mut PortDE, s2: &mut PortDE, bass: f64) -> bool {
    let plus = s2.p2.p1.set_resistance(PB * bass);
    let minus = s3.p2.p1.set_resistance(PB * (1.0 - bass));
    plus || minus
}

/// Set the two halves of the treble potentiometer, `Pt+` in port 0 (`s4`)
/// and `Pt−` in port 1 (`p1`) (E9); `true` if any changed.
fn apply_treble(s4: &mut PortA, p1: &mut PortB, treble: f64) -> bool {
    let plus = s4.p2.p1.set_resistance(PT * treble);
    let minus = p1.p2.p2.p1.set_resistance(PT * (1.0 - treble));
    plus || minus
}

/// Prepare the capacitors Cd, Ce, Cc and Cb of the ports for `fs`; `true` if
/// any changed.
fn prepare_ports(
    s4: &mut PortA,
    p1: &mut PortB,
    s3: &mut PortDE,
    s2: &mut PortDE,
    fs: f64,
) -> bool {
    let changed = [
        s4.p1.prepare(fs),
        p1.p2.p1.prepare(fs),
        s3.p2.p2.prepare(fs),
        s2.p2.p2.prepare(fs),
    ];
    changed.contains(&true)
}

/// Control state shared by both versions: the stored values are the clamped
/// ones, as in pywdf (`None` until the constructor applies them).
#[derive(Debug, Clone, Copy)]
struct Controls {
    bass: Option<f64>,
    treble: Option<f64>,
}

impl Controls {
    /// pywdf `set_bass`: returns the clamped value if it must be applied.
    fn bass(&mut self, new_bass: f64) -> Option<f64> {
        if self.bass == Some(new_bass) {
            return None;
        }
        let v = clamp_control(new_bass);
        self.bass = Some(v);
        Some(v)
    }

    /// pywdf `set_treble`: returns the clamped value if it must be applied.
    fn treble(&mut self, new_treble: f64) -> Option<f64> {
        if self.treble == Some(new_treble) {
            return None;
        }
        let v = clamp_control(new_treble);
        self.treble = Some(v);
        Some(v)
    }
}

/// Baxandall EQ with the R-type adaptor under the source (pywdf `BaxandallEQ`).
///
/// # Example
/// ```
/// use srwdf::circuit::Circuit;
/// use srwdf_examples::BaxandallEq;
///
/// let mut eq = BaxandallEq::new(44_100.0, 0.5, 0.5);
/// let ir = eq.get_impulse_response(44_100, 1.0);
/// assert!(ir.iter().all(|v| v.is_finite()));
///
/// eq.set_bass(0.1); // applied at the next sample
/// assert_eq!(eq.bass(), 0.1);
/// ```
pub struct BaxandallEq {
    /// WDF tree: `root.next.p1` is the R-type adaptor (ports in
    /// `root.next.p1.ports`), `root.next.p2` is Ca.
    pub root: BaxandallEqTree,
    fs: f64,
    controls: Controls,
}

impl BaxandallEq {
    /// Create the equaliser at sample rate `fs` (Hz) with `bass` and `treble`
    /// from 0 (boost) to 1 (cut).
    pub fn new(fs: f64, bass: f64, treble: f64) -> Self {
        let rtype = RTypeAdaptor::new(build_ports(fs), BaxandallScatter);
        let mut eq = Self {
            root: IdealVoltageSource::new(SeriesAdaptor::new(rtype, Capacitor::new(CA, fs))),
            fs,
            controls: Controls {
                bass: None,
                treble: None,
            },
        };
        eq.set_bass(bass);
        eq.set_treble(treble);
        eq
    }

    /// Change the bass control (0 boost, 1 cut); applied at the next sample.
    pub fn set_bass(&mut self, new_bass: f64) {
        if let Some(v) = self.controls.bass(new_bass) {
            let p = &mut self.root.next.p1.ports;
            if apply_bass(&mut p.3, &mut p.4, v) {
                self.root.request_refresh();
            }
        }
    }

    /// Change the treble control (0 boost, 1 cut); applied at the next sample.
    pub fn set_treble(&mut self, new_treble: f64) {
        if let Some(v) = self.controls.treble(new_treble) {
            let p = &mut self.root.next.p1.ports;
            if apply_treble(&mut p.0, &mut p.1, v) {
                self.root.request_refresh();
            }
        }
    }

    /// Current bass control (clamped value, as pywdf stores it).
    #[inline]
    pub fn bass(&self) -> f64 {
        self.controls.bass.unwrap_or(f64::NAN)
    }

    /// Current treble control (clamped value, as pywdf stores it).
    #[inline]
    pub fn treble(&self) -> f64 {
        self.controls.treble.unwrap_or(f64::NAN)
    }

    /// Current sample rate (Hz).
    #[inline]
    pub fn sample_rate(&self) -> f64 {
        self.fs
    }
}

impl Circuit for BaxandallEq {
    #[inline]
    fn process_sample(&mut self, x: f64) -> f64 {
        self.root.set_voltage(x);
        self.root.cycle();
        // Output: voltage across Rl.
        self.root.next.p1.ports.1.p1.wave_to_voltage()
    }

    fn update_sample_rate(&mut self, fs: f64) -> bool {
        self.fs = fs;
        let ca = self.root.next.p2.prepare(fs);
        let p = &mut self.root.next.p1.ports;
        let ports = prepare_ports(&mut p.0, &mut p.1, &mut p.3, &mut p.4, fs);
        let changed = ca || ports;
        if changed {
            self.root.request_refresh();
        }
        changed
    }

    fn reset(&mut self) {
        self.root.reset();
    }
}

/// Baxandall EQ with the R-type adaptor at the root and a resistive source
/// (pywdf `UnadaptedBaxandallEQ`).
///
/// # Example
/// ```
/// use srwdf::circuit::Circuit;
/// use srwdf_examples::{BaxandallEq, UnadaptedBaxandallEq};
///
/// let mut adapted = BaxandallEq::new(44_100.0, 0.3, 0.7);
/// let mut root = UnadaptedBaxandallEq::new(44_100.0, 0.3, 0.7);
/// let a = adapted.get_impulse_response(4_410, 1.0);
/// let b = root.get_impulse_response(4_410, 1.0);
/// let err = a.iter().zip(&b).fold(0.0_f64, |m, (x, y)| m.max((x - y).abs()));
/// assert!(err < 1e-12);
/// ```
pub struct UnadaptedBaxandallEq {
    /// WDF tree: `root.ports.5.p1` is the source, `root.ports.5.p2` is Ca.
    pub root: UnadaptedBaxandallEqTree,
    fs: f64,
    controls: Controls,
}

impl UnadaptedBaxandallEq {
    /// Create the equaliser at sample rate `fs` (Hz) with `bass` and `treble`
    /// from 0 (boost) to 1 (cut).
    pub fn new(fs: f64, bass: f64, treble: f64) -> Self {
        let (s4, p1, resc, s3, s2) = build_ports(fs);
        let s1 = SeriesAdaptor::new(
            ResistiveVoltageSource::new(SOURCE_RESISTANCE),
            Capacitor::new(CA, fs),
        );
        let mut eq = Self {
            root: RootRTypeAdaptor::new((s4, p1, resc, s3, s2, s1), UnadaptedBaxandallScatter),
            fs,
            controls: Controls {
                bass: None,
                treble: None,
            },
        };
        // pywdf applies the controls before building the root; here they are
        // applied after, and the root refresh gives the same final matrix.
        eq.set_bass(bass);
        eq.set_treble(treble);
        eq
    }

    /// Change the bass control (0 boost, 1 cut); applied at the next sample.
    pub fn set_bass(&mut self, new_bass: f64) {
        if let Some(v) = self.controls.bass(new_bass) {
            let p = &mut self.root.ports;
            if apply_bass(&mut p.3, &mut p.4, v) {
                self.root.request_refresh();
            }
        }
    }

    /// Change the treble control (0 boost, 1 cut); applied at the next sample.
    pub fn set_treble(&mut self, new_treble: f64) {
        if let Some(v) = self.controls.treble(new_treble) {
            let p = &mut self.root.ports;
            if apply_treble(&mut p.0, &mut p.1, v) {
                self.root.request_refresh();
            }
        }
    }

    /// Current bass control (clamped value, as pywdf stores it).
    #[inline]
    pub fn bass(&self) -> f64 {
        self.controls.bass.unwrap_or(f64::NAN)
    }

    /// Current treble control (clamped value, as pywdf stores it).
    #[inline]
    pub fn treble(&self) -> f64 {
        self.controls.treble.unwrap_or(f64::NAN)
    }

    /// Current sample rate (Hz).
    #[inline]
    pub fn sample_rate(&self) -> f64 {
        self.fs
    }
}

impl Circuit for UnadaptedBaxandallEq {
    #[inline]
    fn process_sample(&mut self, x: f64) -> f64 {
        self.root.ports.5.p1.set_voltage(x);
        self.root.cycle();
        // Output: voltage across Rl.
        self.root.ports.1.p1.wave_to_voltage()
    }

    fn update_sample_rate(&mut self, fs: f64) -> bool {
        self.fs = fs;
        let p = &mut self.root.ports;
        let ca = p.5.p2.prepare(fs);
        let ports = prepare_ports(&mut p.0, &mut p.1, &mut p.3, &mut p.4, fs);
        let changed = ca || ports;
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

    const FS: f64 = 44_100.0;

    fn max_abs_diff(a: &[f64], b: &[f64]) -> f64 {
        a.iter().zip(b).fold(0.0, |m, (x, y)| m.max((x - y).abs()))
    }

    /// Magnitude (dB) of the response at `f` (Hz), from the impulse response.
    fn gain_db(c: &mut impl Circuit, f: f64) -> f64 {
        let ir = c.get_impulse_response(FS as usize, 1.0);
        let w = 2.0 * std::f64::consts::PI * f / FS;
        let (re, im) = ir.iter().enumerate().fold((0.0, 0.0), |(re, im), (n, &v)| {
            (re + v * (w * n as f64).cos(), im - v * (w * n as f64).sin())
        });
        10.0 * (re * re + im * im).log10()
    }

    /// The adapted and the root versions are the same circuit: E1 and E2 make
    /// them agree to rounding, also after control changes (measured over 4 s:
    /// up to 1.5e-13, with bass 0.99 and treble 0.01).
    #[test]
    fn adapted_matches_root() {
        let mut a = BaxandallEq::new(FS, 0.5, 0.5);
        let mut r = UnadaptedBaxandallEq::new(FS, 0.5, 0.5);
        for (bass, treble) in [(0.5, 0.5), (0.01, 0.99), (0.99, 0.01), (0.0, 1.0)] {
            a.set_bass(bass);
            a.set_treble(treble);
            r.set_bass(bass);
            r.set_treble(treble);
            let d = max_abs_diff(
                &a.get_impulse_response(8_820, 1.0),
                &r.get_impulse_response(8_820, 1.0),
            );
            assert!(d < 1e-12, "bass {bass}, treble {treble}: {d:e}");
        }
    }

    /// 0 is boost and 1 is cut for both controls (E9 made treble consistent).
    #[test]
    fn zero_boosts_one_cuts() {
        let at =
            |bass: f64, treble: f64, f: f64| gain_db(&mut BaxandallEq::new(FS, bass, treble), f);
        assert!(at(0.01, 0.5, 50.0) > at(0.5, 0.5, 50.0) + 6.0);
        assert!(at(0.99, 0.5, 50.0) < at(0.5, 0.5, 50.0) - 6.0);
        assert!(at(0.5, 0.01, 15_000.0) > at(0.5, 0.5, 15_000.0) + 6.0);
        assert!(at(0.5, 0.99, 15_000.0) < at(0.5, 0.5, 15_000.0) - 3.0);
    }

    /// Setters reach the same state as the constructor; control values are
    /// clamped as in pywdf.
    #[test]
    fn setters_match_constructor_and_clamp() {
        let mut eq = BaxandallEq::new(FS, 0.5, 0.5);
        eq.set_bass(0.2);
        eq.set_treble(0.8);
        let mut direct = BaxandallEq::new(FS, 0.2, 0.8);
        assert_eq!(
            eq.get_impulse_response(4_410, 1.0),
            direct.get_impulse_response(4_410, 1.0)
        );
        eq.set_bass(0.0);
        eq.set_treble(1.0);
        assert_eq!(eq.bass(), 1e-20);
        assert_eq!(eq.treble(), 0.99999999999999);
    }
}
