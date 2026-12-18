// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

//! Circuits on [srwdf](https://github.com/simo-pandolfi/srwdf) ported from
//! the pywdf examples that derive from the WaveDigitalFilters examples of
//! Jatin Chowdhury (GPL-3.0).
//!
//! They are kept apart from srwdf, which is MIT OR Apache-2.0, because of
//! their licence: this crate is GPL-3.0-only. They serve as examples of use
//! and as test cases: every circuit is compared with the same pywdf example
//! (`py_wrapper/`) and with a model independent of pywdf
//! (`tests/circuits_analytic.rs`); see `VALIDATION.md`.
//!
//! | Module | pywdf example | WaveDigitalFilters |
//! |---|---|---|
//! | [`passive_lpf`] | `examples/passivelpf.py` (`PassiveLPF`, corrected: E4) | `PassiveLPF` (structure) |
//! | [`lc_oscillator`] | `examples/lc_oscillator.py` (`LCOscillator`, corrected: E5) | `LCOscillator` |
//! | [`tr808_hat_resonator`] | `examples/tr_808_hatresonator.py` (`TR_808_HatResonator`) | `TR_808/HatResonator` |
//! | [`baxandall_eq`] | `examples/baxandalleq.py` (`BaxandallEQ`, `UnadaptedBaxandallEQ`, corrected: E9–E11) | `BaxandallEQ` |
//!
//! Apart from the documented corrections they keep the choices of the pywdf
//! examples: the TR-808 resonator reproduces the pywdf scattering matrix,
//! which does not correspond to a physical circuit, and the LC oscillator
//! opens its switch in series with the inductor.

pub mod baxandall_eq;
pub mod lc_oscillator;
pub mod passive_lpf;
mod scatter;
pub mod tr808_hat_resonator;

pub use baxandall_eq::{BaxandallEq, UnadaptedBaxandallEq};
pub use lc_oscillator::LcOscillator;
pub use passive_lpf::PassiveLpf;
pub use tr808_hat_resonator::Tr808HatResonator;
