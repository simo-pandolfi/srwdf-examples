# srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
# Copyright (c) 2026 Simone Pandolfi
# Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
#
# SPDX-License-Identifier: GPL-3.0-only

"""Compare srwdf-examples ``Tr808HatResonator`` with pywdf ``examples/tr_808_hatresonator.py``.

Run from the ``py_wrapper`` folder, after ``maturin develop --release``::

    python -m tools.compare_tr808_hat_resonator [--pywdf PATH] [--out DIR]

The circuit has a root R-type adaptor, so the reference must contain the E1
correction (pywdf-ref branch ``fixes``); against the original pywdf the
comparison measures the effect of E1.

Comparisons (fs = 44.1 kHz, cutoff 1 kHz, resonance 0.4, as in the pywdf
``main``):

* impulse response, white noise (fixed seed) and 1 kHz sine, 1 s each;
* the signal of the pywdf ``main`` (``AC_transient_analysis``: 1 kHz sine
  of amplitude 1, 2 s);
* sweeps on one instance, so that every value goes through the update path:
  impulse response at 9 resonances (0.1 to 0.9) and at 6 cutoffs;
* cutoff and resonance changed in the middle of a noise signal, without
  reset;
* sample rate changed to 48 kHz.

The scattering matrix is generated from the pywdf code with the same order
of operations (``tools/gen_scatter.py``), so the outputs are expected to be
bit-identical; tolerance 1e-9 on the maximum absolute error, as for the
other linear circuits.
"""

import sys

import numpy as np
import srwdf_examples_py

from tools import compare_engine as ce

EXAMPLE = "tr808_hat_resonator"
FS = 44100
DURATION_S = 1.0
CUTOFF = 1000.0
RESONANCE = 0.4
RESONANCES = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9]
CUTOFFS = [250.0, 500.0, 2000.0, 4000.0, 8000.0, 1000.0]
TOL = 1e-9


def main():
    args = ce.parse_args(__doc__.splitlines()[0])
    checkout = ce.resolve_pywdf(args.pywdf)
    module = ce.import_pywdf_example(checkout, "tr_808_hatresonator")

    def new_pair(fc=CUTOFF, res=RESONANCE):
        return (
            module.TR_808_HatResonator(FS, fc, res),
            srwdf_examples_py.Tr808HatResonator(float(FS), fc, res),
        )

    n = int(DURATION_S * FS)
    noise = ce.white_noise(n)
    results = []

    ref, cand = new_pair()
    results.append(ce.compare(
        "impulse response (1 s)",
        ref.get_impulse_response(DURATION_S, 1.0), cand.get_impulse_response(n, 1.0), TOL,
    ))
    for name, x in [("white noise (1 s, seed 0)", noise), ("1 kHz sine (1 s)", ce.sine(n, FS))]:
        ref, cand = new_pair()
        results.append(ce.compare(name, ref.process_signal(x), cand.process_signal(x), TOL))

    ref, cand = new_pair()
    x = ce.sine(2 * FS, FS, 1000.0, 1.0)
    results.append(ce.compare(
        "pywdf main: 1 kHz sine (2 s)", ref.process_signal(x), cand.process_signal(x), TOL,
    ))

    ref, cand = new_pair()
    for res in RESONANCES:
        ref.set_resonance(res)
        cand.set_resonance(res)
        results.append(ce.compare(
            f"sweep: resonance {res:g}, impulse response",
            ref.get_impulse_response(DURATION_S, 1.0), cand.get_impulse_response(n, 1.0), TOL,
        ))
    for fc in CUTOFFS:
        ref.set_cutoff(fc)
        cand.set_cutoff(fc)
        results.append(ce.compare(
            f"sweep: cutoff {fc:g} Hz, impulse response",
            ref.get_impulse_response(DURATION_S, 1.0), cand.get_impulse_response(n, 1.0), TOL,
        ))

    ref, cand = new_pair()
    q = n // 3
    events = [lambda c: c.set_cutoff(3000.0), lambda c: c.set_resonance(0.8)]
    y_ref = list(ce.process_pywdf(ref, noise[:q], reset=True))
    y_cand = list(cand.process_signal(noise[:q]))
    for k, event in enumerate(events, start=1):
        event(ref)
        event(cand)
        seg = noise[k * q:(k + 1) * q] if k < len(events) else noise[k * q:]
        y_ref += list(ce.process_pywdf(ref, seg, reset=False))
        y_cand += list(cand.process_block(seg))
    results.append(ce.compare("noise, cutoff and resonance changed mid-signal", y_ref, y_cand, TOL))

    ref, cand = new_pair()
    ref.set_sample_rate(48000)
    cand.set_sample_rate(48000.0)
    results.append(ce.compare(
        "sample rate 48 kHz, noise", ref.process_signal(noise), cand.process_signal(noise), TOL,
    ))

    return ce.write_report(
        EXAMPLE,
        "tr808_hat_resonator: srwdf-examples Tr808HatResonator vs pywdf TR_808_HatResonator",
        results,
        checkout,
        args.out,
        notes=[
            f"fs {FS} Hz, cutoff {CUTOFF:g} Hz, resonance {RESONANCE:g}; impulse/noise/sine, pywdf main, "
            f"sweeps of {len(RESONANCES)} resonances and {len(CUTOFFS)} cutoffs, changes mid-signal, sample rate 48 kHz"
        ],
    )


if __name__ == "__main__":
    sys.exit(main())
