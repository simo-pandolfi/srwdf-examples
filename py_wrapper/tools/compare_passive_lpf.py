# srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
# Copyright (c) 2026 Simone Pandolfi
# Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
#
# SPDX-License-Identifier: GPL-3.0-only

"""Compare srwdf-examples ``PassiveLpf`` with pywdf ``examples/passivelpf.py`` (E4).

Run from the ``py_wrapper`` folder, after ``maturin develop --release``::

    python -m tools.compare_passive_lpf [--pywdf PATH] [--out DIR]

The reference must contain the E4 correction (pywdf-ref branch ``fixes``,
commit ``58ed46e`` or later): the original example connects the source to
the wrong adaptor and simulates a different circuit.

Comparisons (fs = 44.1 kHz, cutoff 1 kHz, as in the pywdf example):

* impulse response, 1 s (pywdf ``get_impulse_response`` default);
* white noise (fixed seed) and a 1 kHz sine, 1 s each, through
  ``process_signal``;
* cutoff sweep: impulse response at the cutoffs of the pywdf ``main``
  (1 to 9 kHz), on the same instance, so that every value goes through the
  impedance update;
* cutoff change in the middle of a noise signal, without reset.

Linear circuit: tolerance 1e-9 on the maximum absolute error.
"""

import sys

import srwdf_examples_py

from tools import compare_engine as ce

EXAMPLE = "passive_lpf"
FS = 44100
CUTOFF = 1000.0
DURATION_S = 1.0
SWEEP = [float(fc) for fc in range(1000, 10000, 1000)]
MID_CHANGE = 4000.0
TOL = 1e-9


def main():
    args = ce.parse_args(__doc__.splitlines()[0])
    checkout = ce.resolve_pywdf(args.pywdf)
    passivelpf = ce.import_pywdf_example(checkout, "passivelpf")

    def new_pair():
        return (
            passivelpf.PassiveLPF(FS, CUTOFF),
            srwdf_examples_py.PassiveLpf(float(FS), CUTOFF),
        )

    n = int(DURATION_S * FS)
    results = []

    # Impulse response.
    ref, cand = new_pair()
    results.append(ce.compare(
        "impulse response (1 s)",
        ref.get_impulse_response(DURATION_S, 1.0),
        cand.get_impulse_response(n, 1.0),
        TOL,
    ))

    # Test signals.
    for name, x in [
        ("white noise (1 s, seed 0)", ce.white_noise(n)),
        ("sine 1 kHz (1 s)", ce.sine(n, FS, 1000.0)),
    ]:
        ref, cand = new_pair()
        results.append(ce.compare(name, ref.process_signal(x), cand.process_signal(x), TOL))

    # Cutoff sweep on one instance.
    ref, cand = new_pair()
    for fc in SWEEP:
        ref.set_cutoff(fc)
        cand.set_cutoff(fc)
        results.append(ce.compare(
            f"sweep: impulse response, cutoff {fc:g} Hz",
            ref.get_impulse_response(DURATION_S, 1.0),
            cand.get_impulse_response(n, 1.0),
            TOL,
        ))

    # Cutoff change in the middle of a signal, without reset.
    ref, cand = new_pair()
    x = ce.white_noise(n)
    half = n // 2
    y_ref = list(ce.process_pywdf(ref, x[:half], reset=True))
    y_cand = list(cand.process_signal(x[:half]))
    ref.set_cutoff(MID_CHANGE)
    cand.set_cutoff(MID_CHANGE)
    y_ref += list(ce.process_pywdf(ref, x[half:], reset=False))
    y_cand += list(cand.process_block(x[half:]))
    results.append(ce.compare(
        f"noise, cutoff {CUTOFF:g} -> {MID_CHANGE:g} Hz at 0.5 s",
        y_ref, y_cand, TOL,
    ))

    return ce.write_report(
        EXAMPLE,
        "passive_lpf: srwdf-examples PassiveLpf vs pywdf PassiveLPF (E4)",
        results,
        checkout,
        args.out,
        notes=[f"fs {FS} Hz, cutoff {CUTOFF:g} Hz, impulse, noise, sine, sweep of {len(SWEEP)} cutoffs, cutoff change mid-signal"],
    )


if __name__ == "__main__":
    sys.exit(main())
