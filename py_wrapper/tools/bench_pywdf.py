# srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
# Copyright (c) 2026 Simone Pandolfi
# Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
#
# SPDX-License-Identifier: GPL-3.0-only

"""Time per sample of the pywdf examples and of srwdf-examples called from Python.

Run from the ``py_wrapper`` folder, after ``maturin develop --release``::

    python -m tools.bench_pywdf [--pywdf PATH] [--seconds S] [--repeat N] [--out DIR]

For every circuit of ``srwdf::circuits``, the same white noise (seed 0,
amplitude 1, ``S`` seconds at 44.1 kHz) goes through:

- the pywdf example (``process_signal``, a Python loop over
  ``process_sample``);
- the ``srwdf_examples_py`` class (``process_signal``: one call, the loop runs in
  Rust).

The time is the minimum over ``N`` repetitions (``time.perf_counter``),
divided by the number of samples. The time of srwdf-examples alone (no Python) comes
from ``cargo bench --bench tick``; both go into
``BENCHMARKS.md``. Times depend on the machine: compare only figures measured
on the same one. The report is written to
``results/bench_pywdf/report.txt``; the exit status is always 0 (a
measurement, not a test).
"""

import argparse
import datetime
import pathlib
import platform
import sys
import time

import numpy as np

import srwdf_examples_py
from tools import compare_engine as ce

FS = 44100


def circuits(checkout):
    """(name, pywdf factory, srwdf_examples_py factory), same parameters for both."""
    ex = lambda module: ce.import_pywdf_example(checkout, module)  # noqa: E731
    lpf, lc = ex("passivelpf"), ex("lc_oscillator")
    tr, bax = ex("tr_808_hatresonator"), ex("baxandalleq")
    f = float(FS)
    return [
        ("passive_lpf", lambda: lpf.PassiveLPF(FS, 1000), lambda: srwdf_examples_py.PassiveLpf(f, 1000.0)),
        ("lc_oscillator", lambda: lc.LCOscillator(FS, frequency=440, decibels=0, closed=True),
         lambda: srwdf_examples_py.LcOscillator(f, frequency=440.0, decibels=0.0, closed=True)),
        ("tr808_hat_resonator", lambda: tr.TR_808_HatResonator(FS, 1000, 0.4),
         lambda: srwdf_examples_py.Tr808HatResonator(f, 1000.0, 0.4)),
        ("baxandall_eq", lambda: bax.BaxandallEQ(FS, 0.5, 0.5),
         lambda: srwdf_examples_py.BaxandallEq(f, 0.5, 0.5)),
        ("unadapted_baxandall_eq", lambda: bax.UnadaptedBaxandallEQ(FS, 0.5, 0.5),
         lambda: srwdf_examples_py.UnadaptedBaxandallEq(f, 0.5, 0.5)),
    ]


def per_sample(factory, x, repeat):
    """Minimum time per sample (s) of ``process_signal`` over ``repeat`` runs."""
    circuit = factory()
    best = float("inf")
    for _ in range(repeat):
        start = time.perf_counter()
        circuit.process_signal(x)
        best = min(best, time.perf_counter() - start)
    return best / len(x)


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--pywdf", type=pathlib.Path, default=None,
                        help="pywdf checkout (default: $PYWDF_REF or ../pywdf-ref)")
    parser.add_argument("--seconds", type=float, default=1.0, help="signal length (s)")
    parser.add_argument("--repeat", type=int, default=5, help="repetitions (minimum taken)")
    parser.add_argument("--out", type=pathlib.Path, default=None, help="report directory")
    args = parser.parse_args()
    checkout = ce.resolve_pywdf(args.pywdf)
    x = np.random.default_rng(0).uniform(-1.0, 1.0, int(args.seconds * FS))

    lines = [
        "# Time per sample: pywdf and srwdf-examples from Python",
        "",
        f"date:     {datetime.datetime.now().isoformat(timespec='seconds')}",
        f"command:  {' '.join([pathlib.Path(sys.executable).name, *sys.argv])}",
        f"machine:  {platform.processor() or platform.machine()}, {platform.platform()}",
        f"python:   {platform.python_version()}, numpy {np.__version__}",
        f"pywdf:    {checkout} @ {ce.git_describe(checkout)}",
        f"srwdf-examples:    {ce.REPO_DIR} @ {ce.git_describe(ce.REPO_DIR)}",
        f"signal:   white noise, {len(x)} samples at {FS} Hz; minimum of {args.repeat} runs",
        "",
        f"{'circuit':<24} {'pywdf (us)':>11} {'srwdf_examples_py (ns)':>14} {'ratio':>9}",
    ]
    for name, ref, cand in circuits(checkout):
        t_ref = per_sample(ref, x, args.repeat)
        t_cand = per_sample(cand, x, args.repeat)
        lines.append(f"{name:<24} {t_ref * 1e6:>11.2f} {t_cand * 1e9:>14.1f} {t_ref / t_cand:>9.0f}")
        print(lines[-1], flush=True)
    text = "\n".join(lines) + "\n"
    out_dir = (args.out or ce.PY_WRAPPER_DIR / "results" / "bench_pywdf").resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    report = out_dir / "report.txt"
    report.write_text(text, encoding="utf-8", newline="\n")
    print(f"\nreport: {report}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
