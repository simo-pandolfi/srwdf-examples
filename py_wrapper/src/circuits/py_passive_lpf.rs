// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Python wrapper of `srwdf_examples::PassiveLpf` (pywdf `PassiveLPF`, corrected: E4).
//!
//! Method names and semantics follow the pywdf `Circuit` class:
//! `process_signal` and `get_impulse_response` reset the circuit first,
//! `process_sample` does not. `process_block` is the non-resetting
//! counterpart of `process_signal`.

use numpy::{IntoPyArray, PyArray1, PyReadonlyArray1};
use pyo3::prelude::*;

use srwdf::circuit::Circuit;
use srwdf_examples::PassiveLpf;
use srwdf_examples::passive_lpf::DEFAULT_CUTOFF;

use super::process_block;

/// Passive RC-RC low-pass (`srwdf_examples::PassiveLpf`).
#[pyclass(name = "PassiveLpf")]
pub struct PyPassiveLpf {
    inner: PassiveLpf,
}

#[pymethods]
impl PyPassiveLpf {
    /// `sample_rate` in Hz, `cutoff` in Hz, as pywdf
    /// `PassiveLPF(sample_rate, cutoff=1000)`.
    #[new]
    #[pyo3(signature = (sample_rate, cutoff = DEFAULT_CUTOFF))]
    pub fn new(sample_rate: f64, cutoff: f64) -> Self {
        Self {
            inner: PassiveLpf::new(sample_rate, cutoff),
        }
    }

    pub fn set_cutoff(&mut self, new_cutoff: f64) {
        self.inner.set_cutoff(new_cutoff);
    }

    #[getter]
    pub fn cutoff(&self) -> f64 {
        self.inner.cutoff()
    }

    #[getter(C)]
    pub fn capacitance(&self) -> f64 {
        self.inner.capacitance()
    }

    #[getter]
    pub fn fs(&self) -> f64 {
        self.inner.sample_rate()
    }

    /// `Circuit::set_sample_rate`: re-prepares C1 and C2 and resets the circuit.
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
