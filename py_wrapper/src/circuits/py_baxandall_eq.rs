// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Python wrappers of `srwdf_examples::BaxandallEq` and
//! `srwdf_examples::UnadaptedBaxandallEq` (pywdf `BaxandallEQ` and
//! `UnadaptedBaxandallEQ`, corrected: E9–E11).
//!
//! Method names and semantics follow the pywdf `Circuit` class:
//! `process_signal` and `get_impulse_response` reset the circuit first,
//! `process_sample` does not. `process_block` is the non-resetting
//! counterpart of `process_signal`.

use numpy::{IntoPyArray, PyArray1, PyReadonlyArray1};
use pyo3::prelude::*;

use srwdf::circuit::Circuit;
use srwdf_examples::{BaxandallEq, UnadaptedBaxandallEq};

use super::process_block;

/// Baxandall EQ, R-type adaptor under the source (`srwdf_examples::BaxandallEq`).
#[pyclass(name = "BaxandallEq")]
pub struct PyBaxandallEq {
    inner: BaxandallEq,
}

#[pymethods]
impl PyBaxandallEq {
    /// `fs` in Hz, `bass` and `treble` from 0 (boost) to 1 (cut), as pywdf
    /// `BaxandallEQ(fs, bass, treble)` (no defaults).
    #[new]
    pub fn new(fs: f64, bass: f64, treble: f64) -> Self {
        Self {
            inner: BaxandallEq::new(fs, bass, treble),
        }
    }

    pub fn set_bass(&mut self, new_bass: f64) {
        self.inner.set_bass(new_bass);
    }

    pub fn set_treble(&mut self, new_treble: f64) {
        self.inner.set_treble(new_treble);
    }

    #[getter]
    pub fn bass(&self) -> f64 {
        self.inner.bass()
    }

    #[getter]
    pub fn treble(&self) -> f64 {
        self.inner.treble()
    }

    #[getter]
    pub fn fs(&self) -> f64 {
        self.inner.sample_rate()
    }

    /// `Circuit::set_sample_rate`: re-prepares the capacitors and resets the circuit.
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.inner.set_sample_rate(sample_rate);
    }

    pub fn reset(&mut self) {
        self.inner.reset();
    }

    pub fn process_sample(&mut self, sample: f64) -> f64 {
        self.inner.process_sample(sample)
    }

    /// Reset, then process `x` (pywdf `process_signal`).
    pub fn process_signal<'py>(
        &mut self,
        py: Python<'py>,
        x: PyReadonlyArray1<'py, f64>,
    ) -> Bound<'py, PyArray1<f64>> {
        self.inner.reset();
        process_block(&mut self.inner, x).into_pyarray(py)
    }

    /// Process `x` without resetting: the state carries over between calls.
    pub fn process_block<'py>(
        &mut self,
        py: Python<'py>,
        x: PyReadonlyArray1<'py, f64>,
    ) -> Bound<'py, PyArray1<f64>> {
        process_block(&mut self.inner, x).into_pyarray(py)
    }

    /// Reset, then feed a Kronecker delta of amplitude `amp` and length
    /// `n_samples` (pywdf takes a duration in seconds instead).
    #[pyo3(signature = (n_samples, amp = 1.0))]
    pub fn get_impulse_response<'py>(
        &mut self,
        py: Python<'py>,
        n_samples: usize,
        amp: f64,
    ) -> Bound<'py, PyArray1<f64>> {
        self.inner
            .get_impulse_response(n_samples, amp)
            .into_pyarray(py)
    }
}

/// Baxandall EQ, root R-type adaptor (`srwdf_examples::UnadaptedBaxandallEq`).
#[pyclass(name = "UnadaptedBaxandallEq")]
pub struct PyUnadaptedBaxandallEq {
    inner: UnadaptedBaxandallEq,
}

#[pymethods]
impl PyUnadaptedBaxandallEq {
    /// `fs` in Hz, `bass` and `treble` from 0 (boost) to 1 (cut), as pywdf
    /// `UnadaptedBaxandallEQ(fs, bass, treble)` (no defaults).
    #[new]
    pub fn new(fs: f64, bass: f64, treble: f64) -> Self {
        Self {
            inner: UnadaptedBaxandallEq::new(fs, bass, treble),
        }
    }

    pub fn set_bass(&mut self, new_bass: f64) {
        self.inner.set_bass(new_bass);
    }

    pub fn set_treble(&mut self, new_treble: f64) {
        self.inner.set_treble(new_treble);
    }

    #[getter]
    pub fn bass(&self) -> f64 {
        self.inner.bass()
    }

    #[getter]
    pub fn treble(&self) -> f64 {
        self.inner.treble()
    }

    #[getter]
    pub fn fs(&self) -> f64 {
        self.inner.sample_rate()
    }

    /// `Circuit::set_sample_rate`: re-prepares the capacitors and resets the circuit.
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.inner.set_sample_rate(sample_rate);
    }

    pub fn reset(&mut self) {
        self.inner.reset();
    }

    pub fn process_sample(&mut self, sample: f64) -> f64 {
        self.inner.process_sample(sample)
    }

    /// Reset, then process `x` (pywdf `process_signal`).
    pub fn process_signal<'py>(
        &mut self,
        py: Python<'py>,
        x: PyReadonlyArray1<'py, f64>,
    ) -> Bound<'py, PyArray1<f64>> {
        self.inner.reset();
        process_block(&mut self.inner, x).into_pyarray(py)
    }

    /// Process `x` without resetting: the state carries over between calls.
    pub fn process_block<'py>(
        &mut self,
        py: Python<'py>,
        x: PyReadonlyArray1<'py, f64>,
    ) -> Bound<'py, PyArray1<f64>> {
        process_block(&mut self.inner, x).into_pyarray(py)
    }

    /// Reset, then feed a Kronecker delta of amplitude `amp` and length
    /// `n_samples` (pywdf takes a duration in seconds instead).
    #[pyo3(signature = (n_samples, amp = 1.0))]
    pub fn get_impulse_response<'py>(
        &mut self,
        py: Python<'py>,
        n_samples: usize,
        amp: f64,
    ) -> Bound<'py, PyArray1<f64>> {
        self.inner
            .get_impulse_response(n_samples, amp)
            .into_pyarray(py)
    }
}
