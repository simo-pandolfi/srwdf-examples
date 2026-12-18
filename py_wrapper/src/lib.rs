// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! `srwdf_examples_py`: Python bindings (PyO3) of the srwdf-examples
//! circuits, used by the comparison scripts in `tools/` to validate them
//! against pywdf.
//!
//! The classes wrap the circuits of `srwdf_examples`; they do not
//! re-implement any part of the WDF tree. All arrays are `float64` numpy
//! arrays, like the srwdf arithmetic.

#![deny(unused_must_use)]

use pyo3::prelude::*;

pub mod circuits;

use circuits::py_baxandall_eq::{PyBaxandallEq, PyUnadaptedBaxandallEq};
use circuits::py_lc_oscillator::PyLcOscillator;
use circuits::py_passive_lpf::PyPassiveLpf;
use circuits::py_tr808_hat_resonator::PyTr808HatResonator;

/// Entry point of the Python module: the function name must match
/// `[lib] name` in Cargo.toml.
#[pymodule]
fn srwdf_examples_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyPassiveLpf>()?;
    m.add_class::<PyLcOscillator>()?;
    m.add_class::<PyTr808HatResonator>()?;
    m.add_class::<PyBaxandallEq>()?;
    m.add_class::<PyUnadaptedBaxandallEq>()?;
    Ok(())
}
