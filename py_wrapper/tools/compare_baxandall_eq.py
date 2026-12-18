# srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
# Copyright (c) 2026 Simone Pandolfi
# Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
#
# SPDX-License-Identifier: GPL-3.0-only

"""Compare srwdf-examples ``BaxandallEq`` / ``UnadaptedBaxandallEq`` with pywdf ``examples/baxandalleq.py`` (E9-E11).

Run from the ``py_wrapper`` folder, after ``maturin develop --release``::

    python -m tools.compare_baxandall_eq [--pywdf PATH] [--out DIR]

The reference must contain the corrections E9-E11 (pywdf-ref branch
``fixes``): ``set_treble`` sets ``Pt_minus``, ``Ca`` is 1 uF and ``Cc`` is
220 nF. The script checks them before comparing and stops otherwise.

Both pywdf classes are compared with their srwdf-examples counterparts (fs = 44.1 kHz,
as in the pywdf ``main``): ``BaxandallEQ`` (R-type adaptor under the source,
E2) and ``UnadaptedBaxandallEQ`` (root R-type adaptor, E1). For each:

* impulse response, white noise (fixed seed) and 1 kHz sine, 1 s each, with
  bass = treble = 0.5;
* sweeps on one instance, so that every value goes through the update path:
  impulse response at 7 bass and 7 treble values (0 and 1 included, which
  pywdf clamps);
* bass and treble changed in the middle of a noise signal, without reset;
* sample rate changed to 48 kHz.

The scattering matrices are generated from the pywdf code with the same order
of operations (``tools/gen_scatter.py``): bit-identical outputs are expected;
tolerance 1e-9 on the maximum absolute error, as for the other linear
circuits.
"""

import sys

import srwdf_examples_py

from tools import compare_engine as ce

EXAMPLE = "baxandall_eq"
FS = 44100
DURATION_S = 1.0
CONTROLS = [0.0, 0.01, 0.25, 0.5, 0.75, 0.99, 1.0]
TOL = 1e-9


def check_corrections(module):
    """Stop if the pywdf checkout does not contain E9-E11."""
    eq = module.BaxandallEQ(FS, 0.5, 0.5)
    eq.set_treble(0.3)
    problems = []
    if abs(eq.Pt_minus.Rp - 70e3) > 1e-6:
        problems.append(f"E9: Pt_minus = {eq.Pt_minus.Rp} after set_treble(0.3), expected 70000")
    if eq.Ca.C != 1e-6:
        problems.append(f"E10: Ca = {eq.Ca.C}, expected 1e-06")
    if eq.Cc.C != 220e-9:
        problems.append(f"E11: Cc = {eq.Cc.C}, expected 2.2e-07")
    if problems:
        sys.exit("the pywdf checkout does not contain the corrections: " + "; ".join(problems))


def compare_class(label, make_ref, make_cand, results):
    n = int(DURATION_S * FS)
    noise = ce.white_noise(n)

    ref, cand = make_ref(0.5, 0.5), make_cand(0.5, 0.5)
    results.append(ce.compare(
        f"{label}: impulse response (1 s)",
        ref.get_impulse_response(DURATION_S, 1.0), cand.get_impulse_response(n, 1.0), TOL,
    ))
    for name, x in [("white noise (1 s, seed 0)", noise), ("1 kHz sine (1 s)", ce.sine(n, FS))]:
        ref, cand = make_ref(0.5, 0.5), make_cand(0.5, 0.5)
        results.append(ce.compare(f"{label}: {name}", ref.process_signal(x), cand.process_signal(x), TOL))

    for control in ("bass", "treble"):
        ref, cand = make_ref(0.5, 0.5), make_cand(0.5, 0.5)
        for v in CONTROLS:
            getattr(ref, f"set_{control}")(v)
            getattr(cand, f"set_{control}")(v)
            results.append(ce.compare(
                f"{label}: {control} {v:g}, impulse response",
                ref.get_impulse_response(DURATION_S, 1.0), cand.get_impulse_response(n, 1.0), TOL,
            ))

    ref, cand = make_ref(0.5, 0.5), make_cand(0.5, 0.5)
    q = n // 3
    events = [lambda c: c.set_bass(0.1), lambda c: c.set_treble(0.9)]
    y_ref = list(ce.process_pywdf(ref, noise[:q], reset=True))
    y_cand = list(cand.process_signal(noise[:q]))
    for k, event in enumerate(events, start=1):
        event(ref)
        event(cand)
        seg = noise[k * q:(k + 1) * q] if k < len(events) else noise[k * q:]
        y_ref += list(ce.process_pywdf(ref, seg, reset=False))
        y_cand += list(cand.process_block(seg))
    results.append(ce.compare(f"{label}: noise, bass and treble changed mid-signal", y_ref, y_cand, TOL))

    ref, cand = make_ref(0.5, 0.5), make_cand(0.5, 0.5)
    ref.set_sample_rate(48000)
    cand.set_sample_rate(48000.0)
    results.append(ce.compare(
        f"{label}: sample rate 48 kHz, noise", ref.process_signal(noise), cand.process_signal(noise), TOL,
    ))


def main():
    args = ce.parse_args(__doc__.splitlines()[0])
    checkout = ce.resolve_pywdf(args.pywdf)
    module = ce.import_pywdf_example(checkout, "baxandalleq")
    check_corrections(module)

    results = []
    compare_class(
        "adapted",
        lambda b, t: module.BaxandallEQ(FS, b, t),
        lambda b, t: srwdf_examples_py.BaxandallEq(float(FS), b, t),
        results,
    )
    compare_class(
        "root",
        lambda b, t: module.UnadaptedBaxandallEQ(FS, b, t),
        lambda b, t: srwdf_examples_py.UnadaptedBaxandallEq(float(FS), b, t),
        results,
    )

    return ce.write_report(
        EXAMPLE,
        "baxandall_eq: srwdf-examples BaxandallEq / UnadaptedBaxandallEq vs pywdf BaxandallEQ / UnadaptedBaxandallEQ (E9-E11)",
        results,
        checkout,
        args.out,
        notes=[
            f"fs {FS} Hz; both classes: impulse/noise/sine at bass = treble = 0.5, impulse response at "
            f"{len(CONTROLS)} bass and {len(CONTROLS)} treble values, changes mid-signal, sample rate 48 kHz"
        ],
    )


if __name__ == "__main__":
    sys.exit(main())
