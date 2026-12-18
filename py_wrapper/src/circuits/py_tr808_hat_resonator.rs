// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Python wrapper of `srwdf_examples::Tr808HatResonator` (pywdf `TR_808_HatResonator`).
//!
//! Method names and semantics follow the pywdf `Circuit` class:
//! `process_signal` and `get_impulse_response` reset the circuit first,
//! `process_sample` does not. `process_block` is the non-resetting
//! counterpart of `process_signal`.

use numpy::{IntoPyArray, PyArray1, PyReadonlyArray1};
use pyo3::prelude::*;

use srwdf::circuit::Circuit;
use srwdf_examples::Tr808HatResonator;

use super::process_block;

/// TR-808 hi-hat resonator (`srwdf_examples::Tr808HatResonator`).
#[pyclass(name = "Tr808HatResonator")]
pub struct PyTr808HatResonator {
    inner: Tr808HatResonator,
}

#[pymethods]
impl PyTr808HatResonator {
    /// `fs` and `cutoff` in Hz, `resonance` from 0 to 1, as pywdf
    /// `TR_808_HatResonator(fs, cutoff, resonance)` (no defaults).
    #[new]
    pub fn new(fs: f64, cutoff: f64, resonance: f64) -> Self {
        Self {
            inner: Tr808HatResonator::new(fs, cutoff, resonance),
        }
    }

    pub fn set_cutoff(&mut self, new_cutoff: f64) {
        self.inner.set_cutoff(new_cutoff);
    }

    pub fn set_resonance(&mut self, new_res: f64) {
        self.inner.set_resonance(new_res);
    }

    #[getter]
    pub fn cutoff(&self) -> f64 {
        self.inner.cutoff()
    }

    #[getter]
    pub fn resonance(&self) -> f64 {
        self.inner.resonance()
    }

    #[getter]
    pub fn fs(&self) -> f64 {
        self.inner.sample_rate()
    }

    /// `Circuit::set_sample_rate`: re-prepares C4, C58, C59 and resets the circuit.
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
