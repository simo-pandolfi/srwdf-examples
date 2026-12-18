// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! TR-808 hi-hat resonator example, port of pywdf
//! `examples/tr_808_hatresonator.py`.
//!
//! The circuit is [`srwdf_examples::Tr808HatResonator`]. As in the pywdf
//! program, the resonator runs at 44.1 kHz with cutoff 1 kHz and resonance
//! 0.4, driven by a 1 kHz sine of amplitude 1 for 2 s. The program prints the
//! output peak and the frequency of the impulse-response peak; with the
//! `analysis` feature it also writes the AC transient analysis of the pywdf
//! program as `tr808_hat_resonator_ac_transient.svg` in the current folder.
//! The resonance sweep that is commented out in the pywdf program is not
//! ported.
//!
//! Run with:
//! ```bash
//! cargo run --example tr808_hat_resonator
//! cargo run --example tr808_hat_resonator --features analysis   # also writes the plot
//! ```

#![deny(unused_must_use)]

use srwdf::circuit::Circuit;
use srwdf_examples::Tr808HatResonator;

/// Parameters of pywdf `AC_transient_analysis()` (defaults).
const FREQ: f64 = 1000.0;
const AMPLITUDE: f64 = 1.0;
#[cfg(feature = "analysis")]
const T_MS: f64 = 5.0;

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fs = 44_100.0;

    // pywdf: TR_808_HatResonator(44100, 1000, .4).
    let mut hr = Tr808HatResonator::new(fs, 1000.0, 0.4);

    // Frequency of the largest bin of the impulse-response spectrum (DFT at
    // 1 Hz steps from 1 Hz to 5 kHz).
    let ir = hr.get_impulse_response(fs as usize, 1.0);
    let w = 2.0 * std::f64::consts::PI / fs;
    let peak_hz = (1..=5000)
        .map(|f| {
            let (re, im) = ir.iter().enumerate().fold((0.0, 0.0), |(re, im), (n, &v)| {
                let ph = w * f as f64 * n as f64;
                (re + v * ph.cos(), im - v * ph.sin())
            });
            (f, re * re + im * im)
        })
        .fold(
            (0, 0.0),
            |best, cur| if cur.1 > best.1 { cur } else { best },
        )
        .0;
    println!("impulse response: spectral peak at {peak_hz} Hz");

    // The signal of AC_transient_analysis: 2 s of sine.
    let x: Vec<f64> = (0..(2.0 * fs) as usize)
        .map(|n| AMPLITUDE * (2.0 * std::f64::consts::PI * FREQ * n as f64 / fs).sin())
        .collect();
    let y = hr.process_signal(&x);
    let peak = y.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    println!("{FREQ} Hz sine of amplitude {AMPLITUDE}: output peak {peak:.6}");

    #[cfg(feature = "analysis")]
    {
        hr.ac_transient_analysis(
            fs,
            FREQ,
            AMPLITUDE,
            T_MS,
            "tr808_hat_resonator_ac_transient.svg",
        )?;
        println!("Plot written: tr808_hat_resonator_ac_transient.svg");
    }

    Ok(())
}
