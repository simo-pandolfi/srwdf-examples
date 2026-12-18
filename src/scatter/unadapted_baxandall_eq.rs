// srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
// Copyright (c) 2026 Simone Pandolfi
// Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
//
// SPDX-License-Identifier: GPL-3.0-only

// GENERATED FILE - do not edit. Regenerate with:
//     python -m tools.gen_scatter unadapted_baxandall_eq          (from py_wrapper/)
// Source: pywdf examples/baxandalleq.py, UnadaptedBaxandallEQ.__init__._impedance_calc
// SHA-256 of the function source (LF line endings): c0d7905b426dbbfe3bbfc9bf04d3c486ba7b4d64b3dab447891fa1260be4c794

//! Baxandall EQ, unadapted: root R-type adaptor, ports (S4, P1, Resc, S3, S2, S1).
//!
//! Root R-type adaptor: all port resistances are inputs; the return value is 0.

#![allow(clippy::all, clippy::pedantic)]

/// Fill the 6×6 scattering matrix `s` from the port resistances `rp`.
pub fn scatter(rp: &[f64; 6], s: &mut [[f64; 6]; 6]) -> f64 {
    let ra = rp[0];
    let rb = rp[1];
    let rc = rp[2];
    let rd = rp[3];
    let re = rp[4];
    let rf = rp[5];
    s[0][0] = (-(((((ra * rb) + ((ra - rb) * rc)) * rd) + ((((ra * rb) + ((ra - rb) * rc)) + ((ra - rb) * rd)) * re)) + (((((ra * rb) + ((ra - rb) * rc)) + ((ra - rc) * rd)) - (((rb + rc) + rd) * re)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[0][1] = ((-2.0) * ((((ra * rc) * rd) + ((ra * rc) * rf)) + (((ra * rc) + (ra * rd)) * re))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[0][2] = (2.0 * ((((ra * rb) * rd) + ((ra * rb) * re)) + (((ra * rb) + (ra * rd)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[0][3] = ((-2.0) * (((ra * rb) * re) - ((ra * rc) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[0][4] = (2.0 * (((ra * rb) * rd) + ((((ra * rb) + (ra * rc)) + (ra * rd)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[0][5] = ((-2.0) * (((ra * rc) * rd) + ((((ra * rb) + (ra * rc)) + (ra * rd)) * re))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[1][0] = ((-2.0) * ((((rb * rc) * rd) + ((rb * rc) * rf)) + (((rb * rc) + (rb * rd)) * re))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[1][1] = (-(((((ra * rb) - ((ra - rb) * rc)) * rd) + ((((ra * rb) - ((ra - rb) * rc)) - ((ra - rb) * rd)) * re)) + (((((ra * rb) - ((ra - rb) * rc)) - ((ra + rc) * rd)) + (((rb - rc) - rd) * re)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[1][2] = ((-2.0) * ((((ra * rb) * rd) + ((ra * rb) * re)) + (((ra * rb) + (rb * re)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[1][3] = (2.0 * (((ra * rb) * re) + ((((ra * rb) + (rb * rc)) + (rb * re)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[1][4] = ((-2.0) * (((ra * rb) * rd) - ((rb * rc) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[1][5] = ((-2.0) * ((((ra * rb) + (rb * rc)) * rd) + (((rb * rc) + (rb * rd)) * re))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[2][0] = (2.0 * ((((rb * rc) * rd) + ((rb * rc) * re)) + (((rb * rc) + (rc * rd)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[2][1] = ((-2.0) * ((((ra * rc) * rd) + ((ra * rc) * re)) + (((ra * rc) + (rc * re)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[2][2] = (((((ra * rb) - ((ra + rb) * rc)) * rd) + ((((ra * rb) - ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) - ((ra + rb) * rc)) + ((ra - rc) * rd)) + (((rb - rc) + rd) * re)) * rf)) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[2][3] = (2.0 * ((((ra + rb) * rc) * re) + (((ra * rc) + (rc * re)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[2][4] = ((-2.0) * ((((ra + rb) * rc) * rd) + (((rb * rc) + (rc * rd)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[2][5] = ((-2.0) * (((ra * rc) * rd) - ((rb * rc) * re))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[3][0] = ((-2.0) * (((rb * rd) * re) - ((rc * rd) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[3][1] = (2.0 * (((ra * rd) * re) + ((((ra + rc) * rd) + (rd * re)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[3][2] = (2.0 * ((((ra + rb) * rd) * re) + (((ra * rd) + (rd * re)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[3][3] = (-(((((ra * rb) + ((ra + rb) * rc)) * rd) - ((((ra * rb) + ((ra + rb) * rc)) - ((ra + rb) * rd)) * re)) - (((((ra * rb) + ((ra + rb) * rc)) - ((ra + rc) * rd)) + (((rb + rc) - rd) * re)) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[3][4] = ((-2.0) * (((rc * rd) * rf) + (((ra * rb) + ((ra + rb) * rc)) * rd))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[3][5] = ((-2.0) * (((rb * rd) * re) + (((ra * rb) + ((ra + rb) * rc)) * rd))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[4][0] = (2.0 * (((rb * rd) * re) + ((((rb + rc) + rd) * re) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[4][1] = ((-2.0) * (((ra * rd) * re) - ((rc * re) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[4][2] = ((-2.0) * ((((ra + rb) * rd) * re) + (((rb + rd) * re) * rf))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[4][3] = ((-2.0) * (((rc * re) * rf) + (((ra * rb) + ((ra + rb) * rc)) * re))) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[4][4] = (((((ra * rb) + ((ra + rb) * rc)) * rd) - ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) - (((rb + rc) + rd) * re)) * rf)) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[4][5] = (((-2.0) * (((ra * rb) + ((ra + rb) * rc)) + (ra * rd))) * re) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[5][0] = (((-2.0) * ((rc * rd) + (((rb + rc) + rd) * re))) * rf) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[5][1] = (((-2.0) * (((ra + rc) * rd) + ((rc + rd) * re))) * rf) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[5][2] = (((-2.0) * ((ra * rd) - (rb * re))) * rf) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[5][3] = (((-2.0) * (((ra * rb) + ((ra + rb) * rc)) + (rb * re))) * rf) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[5][4] = (((-2.0) * (((ra * rb) + ((ra + rb) * rc)) + (ra * rd))) * rf) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    s[5][5] = (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) - (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf)) / (((((ra * rb) + ((ra + rb) * rc)) * rd) + ((((ra * rb) + ((ra + rb) * rc)) + ((ra + rb) * rd)) * re)) + (((((ra * rb) + ((ra + rb) * rc)) + ((ra + rc) * rd)) + (((rb + rc) + rd) * re)) * rf));
    0.0
}
