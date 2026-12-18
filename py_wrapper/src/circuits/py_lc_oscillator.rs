// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Python wrapper of `srwdf_examples::LcOscillator` (pywdf `LCOscillator`, corrected: E5).
//!
//! Method names and semantics follow the pywdf `Circuit` class:
//! `process_signal` and `get_impulse_response` reset the circuit first,
//! `process_sample` does not. `process_block` is the non-resetting
//! counterpart of `process_signal`.

use numpy::{IntoPyArray, PyArray1, PyReadonlyArray1};
use pyo3::prelude::*;

use srwdf::circuit::Circuit;
use srwdf_examples::LcOscillator;
use srwdf_examples::lc_oscillator::{DEFAULT_CLOSED, DEFAULT_DECIBELS, DEFAULT_FREQUENCY};

use super::process_block;

/// Series LC oscillator closed by a switch (`srwdf_examples::LcOscillator`).
#[pyclass(name = "LcOscillator")]
pub struct PyLcOscillator {
    inner: LcOscillator,
}

#[pymethods]
impl PyLcOscillator {
    /// `sample_rate` in Hz, `frequency` in Hz, `decibels` in dB, as pywdf
    /// `LCOscillator(sample_rate, frequency=442, decibels=-18, closed=True)`.
    #[new]
    #[pyo3(signature = (
        sample_rate,
        frequency = DEFAULT_FREQUENCY,
        decibels = DEFAULT_DECIBELS,
        closed = DEFAULT_CLOSED
    ))]
    pub fn new(sample_rate: f64, frequency: f64, decibels: f64, closed: bool) -> Self {
        Self {
            inner: LcOscillator::new(sample_rate, frequency, decibels, closed),
        }
    }

    pub fn set_params(&mut self, frequency: f64, switch_closed: bool, decibels: f64) {
        self.inner.set_params(frequency, switch_closed, decibels);
    }

    #[getter]
    pub fn frequency(&self) -> f64 {
        self.inner.frequency()
    }

    #[getter]
    pub fn decibels(&self) -> f64 {
        self.inner.decibels()
    }

    #[getter]
    pub fn closed(&self) -> bool {
        self.inner.is_closed()
    }

    #[getter(L)]
    pub fn inductance(&self) -> f64 {
        self.inner.inductance()
    }

    #[getter]
    pub fn fs(&self) -> f64 {
        self.inner.sample_rate()
    }

    /// `Circuit::set_sample_rate`: re-prepares C1 and L1 and resets the circuit.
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
