// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Passive RC-RC low-pass example, port of pywdf `examples/passivelpf.py`
//! (corrected in pywdf-ref, E4).
//!
//! The circuit is [`srwdf_examples::PassiveLpf`]. For the cutoffs of the
//! pywdf program (1 to 9 kHz) this program prints the gain measured with a
//! steady-state sine at a few frequencies; with the `analysis` feature it
//! also writes the plot of the pywdf program, the frequency responses for
//! those cutoffs, as `passive_lpf_freqz_list.svg` in the current folder.
//!
//! Run with:
//! ```bash
//! cargo run --example passive_lpf
//! cargo run --example passive_lpf --features analysis   # also writes the plot
//! ```

#![deny(unused_must_use)]

use std::f64::consts::PI;

use srwdf::circuit::Circuit;
use srwdf_examples::PassiveLpf;

/// Gain (dB) at frequency `f`: peak of the output over the second half of a
/// 0.5 s sine, after the transient.
fn gain_db(lpf: &mut PassiveLpf, f: f64) -> f64 {
    let fs = lpf.sample_rate();
    let n = (0.5 * fs) as usize;
    let x: Vec<f64> = (0..n)
        .map(|k| (2.0 * PI * f * k as f64 / fs).sin())
        .collect();
    let y = lpf.process_signal(&x);
    let peak = y[n / 2..].iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    20.0 * peak.log10()
}

/// FFT size of the frequency-response plot (pywdf default).
#[cfg(feature = "analysis")]
const FFT_SIZE: usize = 1 << 15;

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fs = 44100.0;
    let mut lpf = PassiveLpf::new(fs, 1000.0);
    let cutoffs: Vec<f64> = (1..10).map(|k| 1000.0 * k as f64).collect();

    // Plot of the pywdf program.
    #[cfg(feature = "analysis")]
    {
        lpf.plot_freqz_list(
            fs,
            FFT_SIZE,
            &cutoffs,
            |c, v| c.set_cutoff(v),
            "cutoff",
            "passive_lpf_freqz_list.svg",
        )?;
        println!("Plot written: passive_lpf_freqz_list.svg");
    }
    let freqs = [100.0, 1_000.0, 5_000.0, 15_000.0];

    print!("cutoff (Hz)  C (nF)  ");
    for f in freqs {
        print!("  {:>8} Hz", f);
    }
    println!();
    for &fc in &cutoffs {
        lpf.set_cutoff(fc);
        print!("{:>11}  {:>6.2}  ", fc, lpf.capacitance() * 1e9);
        for f in freqs {
            print!("  {:>8.2} dB", gain_db(&mut lpf, f));
        }
        println!();
    }

    Ok(())
}
