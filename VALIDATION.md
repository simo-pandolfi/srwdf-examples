# Validation

This document records how the circuits of srwdf-examples are validated, the
corrections made to the pywdf examples, and the outcome of every comparison.
The WDF library itself is validated in
[srwdf's VALIDATION.md](https://github.com/simo-pandolfi/srwdf/blob/v0.1.0/VALIDATION.md).

## References

| Reference | Version | Use |
|---|---|---|
| pywdf (original) | commit `3a1dac9` (2025-11-10), tag `orig-3a1dac9` in `simo-pandolfi/pywdf-ref` | Measuring the effect of the corrections |
| pywdf (corrected) | `simo-pandolfi/pywdf-ref`, branch `fixes` at `33ec360`: library E2 `7911766`, E1 `412bb44`, E3 `7cdf940`; examples E4 `58ed46e`, E5 `a8b318d` and `394d651`, E9–E11 `18fde19` | Numerical reference |
| srwdf | tag `v0.1.0` | WDF library |

The scattering matrices of the R-type circuits (`src/scatter/`) are generated
by `py_wrapper/tools/gen_scatter.py` from the impedance functions of the
pywdf examples, with the operations in the same order; every generated file
states its origin in its header. The comparison scripts use only the
reference pywdf and srwdf-examples through `py_wrapper` (no Python
re-implementation of the DSP). The circuits are also tested against models
independent of pywdf (nodal analysis or analytic transfer functions, with the
bilinear transform) in `tests/circuits_analytic.rs`, and
`tests/no_alloc.rs` checks that their sample loop does not allocate.

## Corrections to the pywdf examples

E1–E3 are corrections of the pywdf library, made in srwdf and described in
its `VALIDATION.md`: E1 (root R-type adaptor: the scattering used the waves
of the previous sample) concerns `Tr808HatResonator` and
`UnadaptedBaxandallEq`, E2 (R-type adaptor under a parent: the wave sent up
was the one of the previous sample) concerns `BaxandallEq`. The pywdf column
describes the original `3a1dac9`.

| # | Example | pywdf (`3a1dac9`) | srwdf-examples |
|---|---|---|---|
| E4 | `passivelpf` | The ideal source is connected to the parallel adaptor `P1` instead of the series adaptor `S2`: R1 is out of the circuit and C1 sits directly across the source (no effect on the output) | `PassiveLpf`: source connected to `S2`, as pywdf-ref `58ed46e` |
| E5 | `lc_oscillator` | The constructor ignores `closed` (the switch starts closed) and sets L = 1000 H until the frequency changes; `set_params` does not record the switch state, so the switch cannot be closed again after opening | `LcOscillator`: as pywdf-ref `a8b318d` (L from the frequency, `closed` applied) and `394d651` (switch state kept in sync) |
| E9 | `baxandalleq`, `set_treble` | Sets `Pt_plus` twice and never `Pt_minus`: `Pt_minus` stays at 50 kΩ, the treble control is reversed and its cut almost vanishes | `BaxandallEq`, `UnadaptedBaxandallEq`: `Pt_plus = Pt·t`, `Pt_minus = Pt·(1 − t)`, as the C++ model of WaveDigitalFilters (`BaxandallEQ`) |
| E10 | `baxandalleq`, `Ca` | `Ca = Capacitor(1e6)`: 1 MF, practically a short | `Ca = 1 µF`, as the C++ model |
| E11 | `baxandalleq`, `Cc` | `Cc = 22 nF` | `Cc = 220 nF`, as the C++ model (all the other pairs of the network have a 10:1 ratio) |

`Tr808HatResonator` keeps the pywdf scattering matrix; the network that it
describes (below) is not a physical circuit. `LcOscillator` keeps the switch
in series with the inductor: when it opens, the current of the inductor is
forced to zero in one sample.

### Effect of the corrections

E4 and E5, measured with `compare_passive_lpf` and `compare_lc_oscillator`
against pywdf-ref `d886b82` (before the example corrections): `passive_lpf`
differs by up to 3.1e-1 (impulse response 2.3e-2 at peak 1.1e-2);
`lc_oscillator` differs by 2.5e-1 with the constructor defaults (peak 0.25),
by 2.0 when the switch is opened and closed again, and not at all once the
frequency has been changed with the switch closed.

E9–E11 on the corrected circuit, from `tests/circuits_analytic.rs`: treble at
20 kHz with bass 0.5, t = 0.01 / 0.99: −6.07 / −25.38 dB (both controls:
0 = boost). E10: the 1 µF coupling capacitor is a high-pass of a few hertz:
−5.16 / −0.84 / −0.38 dB at 1 / 5 / 20 Hz with bass 0.5, −2.04 / −1.60 dB at
5 / 20 Hz with bass 0.01. E11: with bass = treble = 0.5, −16.01 / −22.63 dB
at 50 / 200 Hz. The figures of the original circuit are reproduced by
pywdf-ref `tools/rtype_corrections_check.py`.

R-type examples, max abs difference between pywdf `3a1dac9` and
srwdf-examples, 1 s each (impulse response, white noise seed 0, 1 kHz sine).
To separate E1/E2 from the example corrections, the examples are also run
with the `3a1dac9` library and the corrected example files (a temporary
copy, not a commit). Measured with `py_wrapper/tools/corrections_effect.py`
(2026-12-19, Linux):

| Example | Corrections | `3a1dac9` | `3a1dac9` library + corrected example (E1/E2 only) |
|---|---|---|---|
| `tr808_hat_resonator` | E1 | impulse 9.9e-1, noise 9.2e-1, sine 1.17; up to 15 over the 21 comparisons | (no example correction) |
| `baxandall_eq`, adapted | E2, E9–E11 | impulse 2.0e-2, noise 2.9e-2, sine 6.8e-2 | impulse 1.1e-2, noise 9.7e-3, sine 4.7e-3 |
| `baxandall_eq`, root | E1, E9–E11 | impulse 1.09e-1, noise 1.21e-1, sine 8.1e-2; up to 5.0e-1 over the comparisons | impulse 1.06e-1, noise 1.04e-1, sine 1.4e-2; up to 7.7e-1 over the comparisons |

## Results

### Circuits against pywdf

Measured with `python -m tools.compare_<example>` (`py_wrapper/`) against
pywdf-ref `33ec360` (`fixes`), 2026-12-19 (Linux). Tolerance on the maximum
absolute error: 1e-9.

| Example | Status | Max abs error | RMS error | Notes |
|---|---|---|---|---|
| `passive_lpf` (`PassiveLPF`, E4) | passed | 0 | 0 | fs 44.1 kHz, cutoff 1 kHz; impulse response, white noise and 1 kHz sine (1 s each), impulse response at 9 cutoffs (1–9 kHz) on one instance, cutoff change mid-signal (13 comparisons) |
| `lc_oscillator` (`LCOscillator`, E5) | passed | 0 | 0 | fs 48 kHz; step 1 s with defaults and with 440 Hz / 0 dB, impulse response and white noise 1 s, `closed=False`, step at 6 frequencies on one instance, switch open/close and gain change mid-signal (12 comparisons) |
| `tr808_hat_resonator` (`TR_808_HatResonator`) | passed | 0 | 0 | fs 44.1 kHz, cutoff 1 kHz, resonance 0.4; impulse response, white noise and 1 kHz sine (1 s each), pywdf `main` (1 kHz sine, 2 s), impulse response at 9 resonances and 6 cutoffs on one instance, cutoff and resonance changed mid-signal, sample rate 48 kHz (21 comparisons) |
| `baxandall_eq` (`BaxandallEQ`, `UnadaptedBaxandallEQ`, E9–E11) | passed | 0 | 0 | both classes; fs 44.1 kHz; impulse response, white noise and 1 kHz sine (1 s each) at bass = treble = 0.5, impulse response at 7 bass and 7 treble values (0 and 1 included, clamped as in pywdf), bass and treble changed mid-signal, sample rate 48 kHz (38 comparisons) |

All bit-identical. `gen_scatter.py --check` confirms that the matrices in
`src/scatter/` match the pywdf code of `33ec360`.

### Circuits against analytic models (`tests/circuits_analytic.rs`)

Models independent of pywdf, discretised with the bilinear transform (the
discretisation of the WDF reactive elements, so they must agree to
rounding). Frequency responses are the DFT of the impulse response at the
listed frequencies, or the z-transform on `|z| = 1 + 40/N` for undamped
responses. Errors are absolute on responses of order 1 unless stated;
tolerance 1e-12. Measured 2026-12-19 (Linux, release build); run with
`cargo test -- --nocapture` to print them.

| Circuit | Model | Points | Max error |
|---|---|---|---|
| `passive_lpf` (E4) | nodal analysis | 5 cutoffs × 6 frequencies; gain at 1 kHz with cutoff 1 kHz −21.99 dB | 6.6e-14 |
| `lc_oscillator` (E5) | `H(s) = Zc/(Rs + Zc + sL)`, z-transform with N = 24 000 | 5 resonance frequencies × 7 frequencies | 4.6e-13 relative to max(\|H\|, 1) |
| `lc_oscillator` (E5) | oscillation frequency = angle of the bilinear image of the poles, `(fs/π)·atan(π·f0/fs)` (440 Hz at 48 kHz → 439.878 Hz) | 5 frequencies, step response 2 s | 2.2e-10 relative (tolerance 1e-9: `acos` near 0) |
| `baxandall_eq` (E9–E11) | nodal analysis, adapted and root versions (source 1 nΩ) | 7 settings × 8 frequencies, 4 s | 1.4e-13 |
| `baxandall_eq` | gains of the corrected circuit | at 20 kHz, bass 0.5: −6.07 / −19.65 / −25.38 dB for treble 0.01 / 0.5 / 0.99; with bass = treble = 0.5, −16.01 / −22.63 dB at 50 / 200 Hz | rounding of the printed digits |
| `tr808_hat_resonator` | MNA of the netlist recovered from the pywdf scattering matrix (op-amp gain 100, input 1 GΩ, output −0.1 Ω), z-transform with N = 2 s | 4 (fs, cutoff, resonance) × 8 frequencies | 2.3e-13 |

The nodal models have one node per component junction and lose accuracy
when a resistance is far below the others (controls at 0 or 1): the
Baxandall is tested at interior settings.

The netlist of `tr808_hat_resonator` is not in the pywdf example: it was
recovered from the scattering matrix (port voltage and current constraints,
then a search over node assignments and op-amp models, matching to 8.9e-16).
It is not a physical circuit: the op-amp output resistance is negative and
the input source is in series with the inverting input; the example output,
the sum of the R196 and C59 port voltages, is `2·V(A) − V(C)` of that
network, not a node voltage. The test checks the WDF engine against the same
network, not the example against the TR-808.
