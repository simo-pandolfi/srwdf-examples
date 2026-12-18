// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Baxandall EQ example, port of pywdf `examples/baxandalleq.py`
//! (corrected in pywdf-ref, E9–E11).
//!
//! The circuit is [`srwdf_examples::UnadaptedBaxandallEq`], as in the pywdf
//! program, at 44.1 kHz with bass and treble at 0.5. The program prints the
//! gain at a few frequencies for the two extreme settings of each control
//! (0 is boost, 1 is cut); with the `analysis` feature it also writes the
//! frequency-response plot of the pywdf program as `baxandall_eq_freqz.svg`
//! in the current folder.
//!
//! Run with:
//! ```bash
//! cargo run --example baxandall_eq
//! cargo run --example baxandall_eq --features analysis   # also writes the plot
//! ```

#![deny(unused_must_use)]

use srwdf::circuit::Circuit;
use srwdf_examples::UnadaptedBaxandallEq;

/// FFT size of the frequency-response plot (pywdf default).
#[cfg(feature = "analysis")]
const FFT_SIZE: usize = 1 << 15;

/// Gain (dB) at `f` (Hz), from one second of impulse response.
fn gain_db(eq: &mut UnadaptedBaxandallEq, fs: f64, f: f64) -> f64 {
    let ir = eq.get_impulse_response(fs as usize, 1.0);
    let w = 2.0 * std::f64::consts::PI * f / fs;
    let (re, im) = ir.iter().enumerate().fold((0.0, 0.0), |(re, im), (n, &v)| {
        (re + v * (w * n as f64).cos(), im - v * (w * n as f64).sin())
    });
    10.0 * (re * re + im * im).log10()
}

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fs = 44_100.0;
    let freqs = [50.0, 200.0, 1_000.0, 5_000.0, 15_000.0];

    println!("gain (dB) at {freqs:?} Hz");
    for (bass, treble) in [
        (0.5, 0.5),
        (0.01, 0.5),
        (0.99, 0.5),
        (0.5, 0.01),
        (0.5, 0.99),
    ] {
        let mut eq = UnadaptedBaxandallEq::new(fs, bass, treble);
        let gains: Vec<String> = freqs
            .iter()
            .map(|&f| format!("{:7.2}", gain_db(&mut eq, fs, f)))
            .collect();
        println!("bass {bass:4}, treble {treble:4}: {}", gains.join(" "));
    }

    // pywdf: UnadaptedBaxandallEQ(44100, .5, .5).plot_freqz().
    #[cfg(feature = "analysis")]
    {
        let mut eq = UnadaptedBaxandallEq::new(fs, 0.5, 0.5);
        eq.plot_freqz(fs, FFT_SIZE, "baxandall_eq_freqz.svg")?;
        println!("Plot written: baxandall_eq_freqz.svg");
    }

    Ok(())
}
