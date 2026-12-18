// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! The circuits of srwdf-examples against models independent of pywdf:
//! nodal analysis or an analytic transfer function, discretised with the
//! bilinear map `s = 2·fs·(z − 1)/(z + 1)` (the discretisation of the WDF
//! capacitors and inductors, so the two must agree to rounding).
//!
//! The frequency response of a circuit is the DFT of its impulse response at
//! a few frequencies; the response is long enough to have decayed below f64
//! resolution, so the errors are rounding only. Run with `--nocapture` to see
//! the measured errors (they are reported in `VALIDATION.md`).
//!
//! The nodal models have one node per component junction. They lose accuracy
//! when a resistance is many orders of magnitude below the others (controls
//! at 0 or 1, clamped to 1e-20 of the potentiometer): the Baxandall is tested
//! at interior settings only.

#![deny(unused_must_use)]

mod common;

use std::f64::consts::PI;

use common::{Cx, GND, Nodal, VIN, bilinear_s, dft, z_at, z_transform};
use srwdf::circuit::Circuit;
use srwdf_examples::baxandall_eq::{self as bx, BaxandallEq, UnadaptedBaxandallEq};
use srwdf_examples::lc_oscillator::{self as lc, LcOscillator};
use srwdf_examples::passive_lpf::{self as pl, PassiveLpf};
use srwdf_examples::tr808_hat_resonator::{self as tr808, Tr808HatResonator};

/// Tolerance on the response of the linear circuits (absolute, the
/// responses are of order 1). The measured errors are below 3e-13: rounding
/// of the WDF and of the DFT sums.
const TOL: f64 = 1e-12;

/// `s` on the unit circle at `f` Hz, through the bilinear map.
fn s_at(f: f64, fs: f64) -> Cx {
    bilinear_s(z_at(f, fs, 1.0), fs)
}

/// Real admittance of a resistor.
fn g(r: f64) -> Cx {
    Cx::real(1.0 / r)
}

/// Admittance of a capacitor at `s`.
fn yc(s: Cx, c: f64) -> Cx {
    s * Cx::real(c)
}

/// Impedance of a capacitor at `s`.
fn zc(s: Cx, c: f64) -> Cx {
    Cx::ONE / (s * Cx::real(c))
}

/// Largest error between the DFT of `ir` and `model` over `freqs`.
fn max_freq_err(ir: &[f64], fs: f64, freqs: &[f64], model: impl Fn(Cx) -> Cx) -> f64 {
    freqs
        .iter()
        .map(|&f| (dft(ir, f, fs) - model(s_at(f, fs))).abs())
        .fold(0.0, f64::max)
}

/// Gain (dB) of the response `ir` at `f` Hz.
fn gain_db(ir: &[f64], f: f64, fs: f64) -> f64 {
    dft(ir, f, fs).db()
}

/// Assert `value` rounds to `documented`, given with `decimals` decimals.
fn assert_documented(label: &str, value: f64, documented: f64, decimals: i32) {
    let half = 0.5 * 10f64.powi(-decimals);
    println!("{label}: {value:.6} (documented {documented})");
    assert!(
        (value - documented).abs() <= half,
        "{label}: {value} does not round to {documented}"
    );
}

// ── Passive low-pass (E4) ────────────────────────────────────────────────────

/// `PassiveLpf` (source → R1 → C1 ∥ (R2 → C2), output across C2) against
/// the nodal analysis; nodes: 0 between R1 and R2, 1 between R2 and C2.
#[test]
fn passive_lpf_matches_nodal() {
    let fs = 44_100.0;
    let freqs = [20.0, 100.0, 1e3, 5e3, 1e4, 2e4];
    let model = |s: Cx, c: f64| {
        let mut n = Nodal::new(2);
        n.branch(VIN, 0, g(pl::R1))
            .branch(0, GND, yc(s, c))
            .branch(0, 1, g(pl::R2))
            .branch(1, GND, yc(s, c));
        n.solve()[1]
    };
    let mut worst = 0.0_f64;
    for cutoff in [100.0, 1e3, 5e3, 9e3, 2e4] {
        let mut lpf = PassiveLpf::new(fs, cutoff);
        let c = lpf.capacitance();
        let ir = lpf.get_impulse_response(44_100, 1.0);
        let err = max_freq_err(&ir, fs, &freqs, |s| model(s, c));
        println!("passive_lpf cutoff {cutoff}: max err {err:.3e}");
        worst = worst.max(err);
        if cutoff == 1e3 {
            // The `cutoff` parameter only sets the capacitances: at 1 kHz
            // the gain is about −22 dB.
            assert_documented(
                "passive_lpf cutoff 1 kHz, gain at 1 kHz (dB)",
                gain_db(&ir, 1e3, fs),
                -21.99,
                2,
            );
        }
    }
    assert!(worst < TOL, "passive_lpf: {worst:e}");
}

// ── LC oscillator (E5) ───────────────────────────────────────────────────────

/// Transfer function of the closed loop source (1 nΩ) – C1 – L1 to the C1
/// voltage: `H(s) = Zc / (Rs + Zc + s·L)`.
fn lc_model(s: Cx, l: f64) -> Cx {
    let z = zc(s, lc::CAPACITANCE);
    z / (Cx::real(lc::SOURCE_RESISTANCE) + z + s * Cx::real(l))
}

/// `LcOscillator` against `H(s)`. The loop is practically lossless, so its
/// impulse response does not decay: the comparison uses the z-transform on
/// the circle `|z| = ρ = 1 + 40/N`, where the truncation after N samples
/// weighs `ρ^(−N) ≈ e^(−40)`. Error relative to `max(|H|, 1)`, since |H| is
/// large near the resonance; it grows with N (rounding accumulates in an
/// undamped oscillation): 4.6e-13 with N = 24 000.
#[test]
fn lc_oscillator_matches_transfer_function() {
    let fs = 48_000.0;
    let n = 24_000;
    let rho = 1.0 + 40.0 / n as f64;
    let mut worst = 0.0_f64;
    for f0 in [50.0, 440.0, 2_000.0, 8_000.0, 15_000.0] {
        let mut osc = LcOscillator::new(fs, f0, 0.0, true);
        let l = osc.inductance();
        let ir = osc.get_impulse_response(n, 1.0);
        let err = [10.0, 100.0, 0.9 * f0, f0, 1.1 * f0, 5e3, 2e4]
            .iter()
            .map(|&f| {
                let h = lc_model(bilinear_s(z_at(f, fs, rho), fs), l);
                (z_transform(&ir, f, fs, rho) - h).abs() / h.abs().max(1.0)
            })
            .fold(0.0, f64::max);
        println!("lc_oscillator f0 {f0}: max relative err {err:.3e}");
        worst = worst.max(err);
    }
    assert!(worst < TOL, "lc_oscillator: {worst:e}");
}

/// The oscillation frequency is the angle of the bilinear image of the
/// analog poles, `f = (fs/π)·atan(π·f0/fs)` for a lossless loop (here with
/// the 1 nΩ source resistance included): the bilinear map lowers it (440 Hz
/// at 48 kHz becomes 439.878 Hz). The frequency of the step response is
/// estimated from `u[n+1] + u[n−1] = 2·cos θ·u[n]` (least squares, `u = y −
/// 1`), which holds exactly for an undamped sinusoid. Tolerance 1e-9
/// relative: `acos` amplifies the rounding of `cos θ` near θ = 0 (measured
/// 2.2e-10 at 50 Hz).
#[test]
fn lc_oscillator_frequency_is_warped() {
    let fs = 48_000.0;
    let n = 2 * 48_000;
    for f0 in [50.0, 440.0, 442.0, 2_000.0, 8_000.0] {
        let mut osc = LcOscillator::new(fs, f0, 0.0, true);
        let l = osc.inductance();
        let y = osc.process_signal(&vec![1.0; n]);
        let u: Vec<f64> = y.iter().map(|v| v - 1.0).collect();
        let (num, den) = u.windows(3).fold((0.0, 0.0), |(num, den), w| {
            (num + w[1] * (w[0] + w[2]), den + 2.0 * w[1] * w[1])
        });
        let f_est = (num / den).acos() * fs / (2.0 * PI);
        // Analog poles of s²·L·C + s·Rs·C + 1, mapped by z = (2fs + s)/(2fs − s).
        let (a, b) = (l * lc::CAPACITANCE, lc::SOURCE_RESISTANCE * lc::CAPACITANCE);
        let pole = Cx::new(-b / (2.0 * a), (4.0 * a - b * b).sqrt() / (2.0 * a));
        let k = Cx::real(2.0 * fs);
        let zp = (k + pole) / (k - pole);
        let f_model = zp.im.atan2(zp.re) * fs / (2.0 * PI);
        let rel = ((f_est - f_model) / f_model).abs();
        println!(
            "lc_oscillator f0 {f0}: oscillation {f_est:.9} Hz, model {f_model:.9} Hz, relative err {rel:.2e}"
        );
        assert!(rel < 1e-9, "f0 {f0}: {f_est} vs {f_model}");
        if f0 == 440.0 {
            assert_documented("lc_oscillator 440 Hz at 48 kHz (Hz)", f_model, 439.878, 3);
        }
    }
}

// ── Baxandall EQ (E9–E11) ────────────────────────────────────────────────────

/// Component values of a Baxandall network.
struct Bax {
    pt_plus: f64,
    pt_minus: f64,
    pb_plus: f64,
    pb_minus: f64,
    ca: f64,
    cc: f64,
    /// Source resistance; 0 for the ideal source.
    rs: f64,
}

impl Bax {
    /// The srwdf-examples circuit (corrected, E9–E11) at `bass` and `treble`.
    fn corrected(bass: f64, treble: f64, rs: f64) -> Self {
        Bax {
            pt_plus: bx::PT * treble,
            pt_minus: bx::PT * (1.0 - treble),
            pb_plus: bx::PB * bass,
            pb_minus: bx::PB * (1.0 - bass),
            ca: bx::CA,
            cc: bx::CC,
            rs,
        }
    }

    /// Voltage across Rl for Vin = 1, by nodal analysis, one node per
    /// junction: in 0, between Resa and Pb+ 1, m 2, between Pb− and Resb 3,
    /// out 4, between Cd and Pt+ 5, between Pt− and Ce 6, between the source
    /// resistance and Ca 7 (only with `rs > 0`).
    fn nodal(&self, s: Cx) -> Cx {
        let mut n = Nodal::new(if self.rs > 0.0 { 8 } else { 7 });
        if self.rs > 0.0 {
            n.branch(VIN, 7, g(self.rs)).branch(7, 0, yc(s, self.ca));
        } else {
            n.branch(VIN, 0, yc(s, self.ca));
        }
        n.branch(0, 1, g(10e3))
            .branch(1, 2, g(self.pb_plus))
            .branch(1, 2, yc(s, bx::CB))
            .branch(2, 3, g(self.pb_minus))
            .branch(2, 3, yc(s, self.cc))
            .branch(3, GND, g(1e3))
            .branch(2, 4, g(10e3))
            .branch(0, 5, yc(s, bx::CD))
            .branch(5, 4, g(self.pt_plus))
            .branch(5, 4, g(10e3))
            .branch(4, 6, g(self.pt_minus))
            .branch(4, 6, g(1e3))
            .branch(6, GND, yc(s, bx::CE))
            .branch(4, GND, g(bx::RL));
        n.solve()[4]
    }
}

/// Both versions against the nodal analysis, 7 interior settings, 8
/// frequencies, 4 s impulse responses (the 1 µF coupling capacitor gives a
/// time constant of about 0.1 s).
#[test]
fn baxandall_matches_nodal() {
    let fs = 44_100.0;
    let n = 4 * 44_100;
    let freqs = [5.0, 20.0, 50.0, 200.0, 1e3, 5e3, 15e3, 2e4];
    let settings = [
        (0.5, 0.5),
        (0.01, 0.5),
        (0.99, 0.5),
        (0.5, 0.01),
        (0.5, 0.99),
        (0.2, 0.8),
        (0.8, 0.2),
    ];
    for &(bass, treble) in &settings {
        let ir = BaxandallEq::new(fs, bass, treble).get_impulse_response(n, 1.0);
        let err = max_freq_err(&ir, fs, &freqs, |s| {
            Bax::corrected(bass, treble, 0.0).nodal(s)
        });
        let ir_root = UnadaptedBaxandallEq::new(fs, bass, treble).get_impulse_response(n, 1.0);
        let err_root = max_freq_err(&ir_root, fs, &freqs, |s| {
            Bax::corrected(bass, treble, bx::SOURCE_RESISTANCE).nodal(s)
        });
        println!("baxandall bass {bass} treble {treble}: adapted {err:.3e}, root {err_root:.3e}");
        assert!(
            err < TOL && err_root < TOL,
            "bass {bass} treble {treble}: {err:e}, {err_root:e}"
        );
    }
}

/// Gains of the corrected circuit cited in `VALIDATION.md` (E9, E11), from
/// the srwdf-examples response.
#[test]
fn baxandall_documented_gains() {
    let fs = 44_100.0;
    let ir = |bass: f64, treble: f64| {
        BaxandallEq::new(fs, bass, treble).get_impulse_response(4 * 44_100, 1.0)
    };
    let center = ir(0.5, 0.5);
    // E9: treble at 20 kHz, bass 0.5, both controls 0 = boost.
    let t_boost = gain_db(&ir(0.5, 0.01), 2e4, fs);
    let t_cut = gain_db(&ir(0.5, 0.99), 2e4, fs);
    let t_center = gain_db(&center, 2e4, fs);
    assert_documented("baxandall treble 0.01 at 20 kHz (dB)", t_boost, -6.07, 2);
    assert_documented("baxandall treble 0.99 at 20 kHz (dB)", t_cut, -25.38, 2);
    assert_documented("baxandall center at 20 kHz (dB)", t_center, -19.65, 2);
    assert_documented(
        "baxandall treble cut at 20 kHz, relative (dB)",
        t_cut - t_center,
        -5.73,
        2,
    );
    // E11: bass = treble = 0.5 at 50 and 200 Hz with Cc = 220 nF.
    assert_documented(
        "baxandall center at 50 Hz (dB)",
        gain_db(&center, 50.0, fs),
        -16.01,
        2,
    );
    assert_documented(
        "baxandall center at 200 Hz (dB)",
        gain_db(&center, 200.0, fs),
        -22.63,
        2,
    );
}

/// E10 on the corrected circuit (nodal model only): the 1 µF coupling
/// capacitor, against the 1e6 F of the original example, is a high-pass of
/// a few hertz: −0.84 / −0.38 dB at 5 / 20 Hz with bass 0.5, −2.04 / −1.60 dB
/// with bass 0.01, and about −5 dB at 1 Hz.
#[test]
fn baxandall_coupling_capacitor_effect() {
    let fs = 44_100.0;
    let effect = |bass: f64, f: f64| {
        let with = Bax::corrected(bass, 0.5, 0.0);
        let without = Bax {
            ca: 1e6,
            ..Bax::corrected(bass, 0.5, 0.0)
        };
        with.nodal(s_at(f, fs)).db() - without.nodal(s_at(f, fs)).db()
    };
    assert_documented(
        "baxandall Ca effect, bass 0.5, 5 Hz (dB)",
        effect(0.5, 5.0),
        -0.84,
        2,
    );
    assert_documented(
        "baxandall Ca effect, bass 0.5, 20 Hz (dB)",
        effect(0.5, 20.0),
        -0.38,
        2,
    );
    assert_documented(
        "baxandall Ca effect, bass 0.01, 5 Hz (dB)",
        effect(0.01, 5.0),
        -2.04,
        2,
    );
    assert_documented(
        "baxandall Ca effect, bass 0.01, 20 Hz (dB)",
        effect(0.01, 20.0),
        -1.60,
        2,
    );
    assert_documented(
        "baxandall Ca effect, bass 0.5, 1 Hz (dB)",
        effect(0.5, 1.0),
        -5.2,
        1,
    );
}

// ── TR-808 hi-hat resonator ──────────────────────────────────────────────────

/// Op-amp model of the scattering matrix of the pywdf example: gain, input
/// and output resistance (Ω).
const TR808_AG: f64 = 100.0;
const TR808_RI: f64 = 1e9;
/// Output resistance that reproduces the pywdf scattering matrix: negative.
const TR808_RO: f64 = -0.1;

/// Netlist recovered from the scattering matrix of the pywdf example (it is
/// not in the example; the matrix comes from R-Solver): nodes A, B, C (op-amp
/// output), D (op-amp inverting input, 1 GΩ to ground, non-inverting input
/// grounded), and the internal node of the op-amp source `Ag·(0 − V(D))`,
/// behind the output resistance. Ports (pywdf orientation):
///
/// | Port | Element | Branch |
/// |---|---|---|
/// | 0 | source 22 kΩ + C4 | from D to B (`v = V(B) − V(D)`) |
/// | 1 | R197 | C–B |
/// | 2 | C58 | A–B |
/// | 3 | C59 | A–C |
/// | 4 | R196 | A–GND |
///
/// This netlist gives the pywdf matrix to 8.9e-16 (and to 3.6e-15 at other
/// cutoffs, resonances and sample rates), but it is not a physical circuit:
/// the output resistance is negative and the input source is in series with
/// the inverting input. Here it only checks the WDF engine against the same
/// network. The series adaptor of port 0 inverts its children, so with the
/// source at `−x` the port is a source `+x` towards B. The output, the sum of
/// the R196 and C59 port voltages, is `2·V(A) − V(C)`.
fn tr808_model(s: Cx, rg: f64, c: f64) -> Cx {
    let (a, b, cc, d, int, j) = (0, 1, 2, 3, 4, 5);
    let mut m = vec![vec![Cx::ZERO; 6]; 6];
    let mut rhs = vec![Cx::ZERO; 6];
    let branch = |m: &mut Vec<Vec<Cx>>, p: usize, q: usize, y: Cx| {
        for (x, z) in [(p, q), (q, p)] {
            if x != GND {
                m[x][x] = m[x][x] + y;
                if z != GND {
                    m[x][z] = m[x][z] - y;
                }
            }
        }
    };
    let z_src = Cx::real(tr808::SOURCE_RESISTANCE) + zc(s, tr808::C4);
    branch(&mut m, d, b, Cx::ONE / z_src);
    rhs[b] = rhs[b] + Cx::ONE / z_src;
    rhs[d] = rhs[d] - Cx::ONE / z_src;
    branch(&mut m, b, cc, g(tr808::RFB));
    branch(&mut m, a, b, yc(s, c));
    branch(&mut m, a, cc, yc(s, c));
    branch(&mut m, a, GND, g(rg));
    branch(&mut m, d, GND, g(TR808_RI));
    branch(&mut m, int, cc, g(TR808_RO));
    // Op-amp source: current j into the internal node, V(int) = −Ag·V(D).
    m[int][j] = Cx::ONE;
    m[j][int] = Cx::ONE;
    m[j][d] = Cx::real(TR808_AG);
    let v = common::solve_complex(m, rhs);
    Cx::real(2.0) * v[a] - v[cc]
}

/// `Tr808HatResonator` against the network of its scattering matrix. The
/// network has a very slow pole (the impulse response is still 2e-7 after
/// 8 s), so the comparison uses the z-transform on `|z| = ρ = 1 + 40/N`, as
/// for the LC oscillator.
#[test]
fn tr808_matches_recovered_netlist() {
    let freqs = [100.0, 300.0, 700.0, 900.0, 1_000.0, 1_100.0, 3_000.0, 1e4];
    for (fs, cutoff, resonance) in [
        (44_100.0, 1_000.0, 0.4),
        (48_000.0, 2_000.0, 0.9),
        (44_100.0, 300.0, 0.1),
        (96_000.0, 8_000.0, 0.6),
    ] {
        let mut hr = Tr808HatResonator::new(fs, cutoff, resonance);
        let rg = hr.root.ports.4.resistance();
        let c = hr.root.ports.2.capacitance();
        let n = 2 * fs as usize;
        let ir = hr.get_impulse_response(n, 1.0);
        let rho = 1.0 + 40.0 / n as f64;
        let err = freqs
            .iter()
            .map(|&f| {
                let h = tr808_model(bilinear_s(z_at(f, fs, rho), fs), rg, c);
                (z_transform(&ir, f, fs, rho) - h).abs()
            })
            .fold(0.0, f64::max);
        println!("tr808 fs {fs} cutoff {cutoff} resonance {resonance}: max err {err:.3e}");
        assert!(
            err < TOL,
            "fs {fs} cutoff {cutoff} resonance {resonance}: {err:e}"
        );
    }
}
