# srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
# Copyright (c) 2026 Simone Pandolfi
# Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
#
# SPDX-License-Identifier: GPL-3.0-only

"""Compare srwdf-examples ``LcOscillator`` with pywdf ``examples/lc_oscillator.py`` (E5).

Run from the ``py_wrapper`` folder, after ``maturin develop --release``::

    python -m tools.compare_lc_oscillator [--pywdf PATH] [--out DIR]

The reference must contain the E5 corrections (pywdf-ref branch ``fixes``,
commit ``394d651`` or later): the original example ignores the ``closed``
argument, starts with L = 1000 H and does not track the switch state.

Comparisons (fs = 48 kHz, as in the pywdf example):

* step response, 1 s, with the constructor defaults (442 Hz, -18 dB, closed)
  and with the parameters of the pywdf ``main`` (440 Hz, 0 dB);
* impulse response and white noise (fixed seed), 1 s each;
* constructor with ``closed=False``: step response, 1 s;
* frequency sweep: step response at 6 frequencies (110 Hz to 3.52 kHz), on
  the same instance, so that every value goes through the impedance update;
* switch opened at 0.25 s and closed again at 0.5 s, and gain change at
  0.75 s, in the middle of a step without reset.

The loop is practically lossless, so rounding differences do not decay;
tolerance 1e-9 on the maximum absolute error, as for the other linear
circuits.
"""

import sys

import numpy as np
import srwdf_examples_py

from tools import compare_engine as ce

EXAMPLE = "lc_oscillator"
FS = 48000
DURATION_S = 1.0
MAIN_PARAMS = (440.0, True, 0.0)
SWEEP = [110.0, 220.0, 440.0, 880.0, 1760.0, 3520.0]
TOL = 1e-9


def main():
    args = ce.parse_args(__doc__.splitlines()[0])
    checkout = ce.resolve_pywdf(args.pywdf)
    lc_oscillator = ce.import_pywdf_example(checkout, "lc_oscillator")

    def new_pair(**kwargs):
        return (
            lc_oscillator.LCOscillator(FS, **kwargs),
            srwdf_examples_py.LcOscillator(float(FS), **kwargs),
        )

    n = int(DURATION_S * FS)
    step = np.ones(n)
    results = []

    # Step response, constructor defaults.
    ref, cand = new_pair()
    results.append(ce.compare(
        "step (1 s), defaults 442 Hz, -18 dB",
        ref.process_signal(step), cand.process_signal(step), TOL,
    ))

    # Step response, parameters of the pywdf main.
    ref, cand = new_pair()
    ref.set_params(*MAIN_PARAMS)
    cand.set_params(*MAIN_PARAMS)
    results.append(ce.compare(
        "step (1 s), 440 Hz, 0 dB (pywdf main)",
        ref.process_signal(step), cand.process_signal(step), TOL,
    ))

    # Impulse response and noise.
    ref, cand = new_pair()
    results.append(ce.compare(
        "impulse response (1 s)",
        ref.get_impulse_response(DURATION_S, 1.0),
        cand.get_impulse_response(n, 1.0),
        TOL,
    ))
    ref, cand = new_pair()
    x = ce.white_noise(n)
    results.append(ce.compare(
        "white noise (1 s, seed 0)", ref.process_signal(x), cand.process_signal(x), TOL,
    ))

    # Switch open from the constructor.
    ref, cand = new_pair(closed=False)
    results.append(ce.compare(
        "step (1 s), constructor closed=False",
        ref.process_signal(step), cand.process_signal(step), TOL,
    ))

    # Frequency sweep on one instance.
    ref, cand = new_pair()
    for f in SWEEP:
        ref.set_params(f, True, 0.0)
        cand.set_params(f, True, 0.0)
        results.append(ce.compare(
            f"sweep: step (1 s), {f:g} Hz",
            ref.process_signal(step), cand.process_signal(step), TOL,
        ))

    # Switch and gain changes in the middle of a step, without reset.
    ref, cand = new_pair()
    ref.set_params(*MAIN_PARAMS)
    cand.set_params(*MAIN_PARAMS)
    q = n // 4
    events = [(440.0, False, 0.0), (440.0, True, 0.0), (440.0, True, -6.0)]
    y_ref = list(ce.process_pywdf(ref, step[:q], reset=True))
    y_cand = list(cand.process_signal(step[:q]))
    for k, params in enumerate(events, start=1):
        ref.set_params(*params)
        cand.set_params(*params)
        seg = step[k * q:(k + 1) * q] if k < 3 else step[k * q:]
        y_ref += list(ce.process_pywdf(ref, seg, reset=False))
        y_cand += list(cand.process_block(seg))
    results.append(ce.compare(
        "step, open at 0.25 s, close at 0.5 s, -6 dB at 0.75 s",
        y_ref, y_cand, TOL,
    ))

    return ce.write_report(
        EXAMPLE,
        "lc_oscillator: srwdf-examples LcOscillator vs pywdf LCOscillator (E5)",
        results,
        checkout,
        args.out,
        notes=[f"fs {FS} Hz, step/impulse/noise, closed=False, sweep of {len(SWEEP)} frequencies, switch and gain changes mid-signal"],
    )


if __name__ == "__main__":
    sys.exit(main())
