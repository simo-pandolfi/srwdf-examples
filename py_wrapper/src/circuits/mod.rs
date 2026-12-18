// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Python classes of the srwdf-examples circuits, one file per circuit.

pub mod py_baxandall_eq;
pub mod py_lc_oscillator;
pub mod py_passive_lpf;
pub mod py_tr808_hat_resonator;

use numpy::PyReadonlyArray1;
use srwdf::circuit::Circuit;

/// Run `circuit.process_sample` over `x` without resetting the circuit.
///
/// Shared by the `process_block` methods: unlike `Circuit::process_signal`,
/// the state carries over between calls, so that a parameter can be changed
/// in the middle of a signal.
pub(crate) fn process_block<C: Circuit>(circuit: &mut C, x: PyReadonlyArray1<'_, f64>) -> Vec<f64> {
    x.as_array()
        .iter()
        .map(|&s| circuit.process_sample(s))
        .collect()
}
