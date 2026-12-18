// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! LC oscillator example, port of pywdf `examples/lc_oscillator.py`
//! (corrected in pywdf-ref, E5).
//!
//! The circuit is [`srwdf_examples::LcOscillator`]. As in the pywdf program,
//! a 1 s unit step at 48 kHz starts a 440 Hz oscillation, the DC offset is
//! removed and the pitch is estimated from the zero crossings; the program
//! prints the estimate and the waveform range. With the `analysis` feature it
//! also writes the transfer-function plot of the pywdf program as
//! `lc_oscillator_freqz.svg` in the current folder. The pywdf program also
//! shows the waveform on screen without saving it; that plot is not ported.
//!
//! Run with:
//! ```bash
//! cargo run --example lc_oscillator
//! cargo run --example lc_oscillator --features analysis   # also writes the plot
//! ```

#![deny(unused_must_use)]

use srwdf::circuit::Circuit;
use srwdf_examples::LcOscillator;
use srwdf_examples::lc_oscillator::{DEFAULT_CLOSED, DEFAULT_DECIBELS, DEFAULT_FREQUENCY};

/// FFT size of the frequency-response plot (pywdf default).
#[cfg(feature = "analysis")]
const FFT_SIZE: usize = 1 << 15;

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fs = 48e3;
    let (frequency, decibels, switch_closed) = (440.0, 0.0, true);

    // pywdf: LCOscillator(fs), constructor defaults.
    let mut osc = LcOscillator::new(fs, DEFAULT_FREQUENCY, DEFAULT_DECIBELS, DEFAULT_CLOSED);
    osc.set_params(frequency, switch_closed, decibels);
    println!("L1 = {:.6} H for {} Hz", osc.inductance(), frequency);

    // Transfer-function plot of the pywdf program, after set_params.
    #[cfg(feature = "analysis")]
    {
        osc.plot_freqz(fs, FFT_SIZE, "lc_oscillator_freqz.svg")?;
        println!("Plot written: lc_oscillator_freqz.svg");
    }

    // Sine from a step; remove the DC offset (the output spans [0, 2]).
    let out: Vec<f64> = osc
        .process_signal(&vec![1.0; fs as usize])
        .iter()
        .map(|y| y - 1.0)
        .collect();
    let (lo, hi) = out
        .iter()
        .fold((f64::MAX, f64::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
    println!("waveform range: [{lo:.6}, {hi:.6}]");

    // Pitch from zero crossings, as pywdf: indices where the sign changes.
    let sign = |v: f64| {
        if v > 0.0 {
            1
        } else if v < 0.0 {
            -1
        } else {
            0
        }
    };
    let zc: Vec<usize> = out
        .windows(2)
        .enumerate()
        .filter(|(_, w)| sign(w[1]) != sign(w[0]))
        .map(|(k, _)| k)
        .collect();
    let t = (zc[2] - zc[0]) as f64 / fs;
    println!("T = {t:.6}[s]\nf = {:.3}[Hz]", 1.0 / t);

    Ok(())
}
