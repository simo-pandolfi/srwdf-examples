# srwdf-examples - circuits from the WaveDigitalFilters examples, on srwdf
# Copyright (c) 2026 Simone Pandolfi
# Ports of examples by Jatin Chowdhury (GPL-3.0) via pywdf - see ATTRIBUTION.md
#
# SPDX-License-Identifier: GPL-3.0-only

"""Effect of the corrections on the R-type examples: srwdf-examples against the original pywdf.

Run from the ``py_wrapper`` folder, after ``maturin develop --release``::

    python -m tools.corrections_effect --orig PATH --fixes PATH [--out DIR]

``--orig`` is a checkout of the original pywdf (pywdf-ref tag
``orig-3a1dac9``), ``--fixes`` a checkout of the corrected one (branch
``fixes``). For every R-type example (``tr808_hat_resonator``,
``baxandall_eq``) the script runs
the comparisons of its ``compare_<example>`` script, with the check of the
corrections disabled, against:

1. the original pywdf: effect of E1/E2 and of the example corrections;
2. a "hybrid" copy, built in a temporary folder: the library (``core/``) of
   the original pywdf with the examples of the corrected one, so that only
   E1/E2 remain.

srwdf-examples matches the corrected pywdf bit for bit, so the differences measure the
corrections. Each run is a separate Python process: the pywdf examples import
``core.wdf`` by name, and two copies in one process would share it. The
report (``results/corrections_effect/report.txt``) lists every comparison;
the maximum absolute differences are the figures of the table "R-type
examples" in ``VALIDATION.md``. The exit status is always 0 (a measurement,
not a test).
"""

import argparse
import datetime
import importlib
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile

from tools import compare_engine as ce

EXAMPLES = ["tr808_hat_resonator", "baxandall_eq"]


def worker(example, checkout, json_out):
    """Run the comparisons of ``compare_<example>`` against ``checkout``."""
    module = importlib.import_module(f"tools.compare_{example}")
    if hasattr(module, "check_corrections"):
        module.check_corrections = lambda _module: None
    captured = []

    def capture(_example, _title, comparisons, _checkout, _out, notes=()):
        captured.extend(comparisons)
        return 0

    ce.write_report = capture
    ce.parse_args = lambda _description: argparse.Namespace(pywdf=checkout, out=None)
    module.main()
    rows = [dict(name=c.name, max_abs=c.max_abs, rms=c.rms, peak=c.peak) for c in captured]
    pathlib.Path(json_out).write_text(json.dumps(rows), encoding="utf-8")


def make_hybrid(orig, fixes, folder):
    """Original library with the corrected examples, in ``folder``."""
    ignore = shutil.ignore_patterns("__pycache__", ".git")
    shutil.copytree(orig, folder, ignore=ignore)
    shutil.rmtree(folder / "pywdf" / "examples")
    shutil.copytree(fixes / "pywdf" / "examples", folder / "pywdf" / "examples", ignore=ignore)
    return folder


def run_worker(example, label, checkout, tmp):
    json_out = tmp / f"{example}-{label}.json"
    subprocess.run(
        [sys.executable, "-m", "tools.corrections_effect", "--worker", example,
         "--pywdf", str(checkout), "--json", str(json_out)],
        cwd=ce.PY_WRAPPER_DIR, check=True, stdout=subprocess.DEVNULL,
    )
    return json.loads(json_out.read_text(encoding="utf-8"))


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--orig", type=pathlib.Path, help="checkout of the original pywdf (orig-3a1dac9)")
    parser.add_argument("--fixes", type=pathlib.Path, help="checkout of the corrected pywdf (fixes)")
    parser.add_argument("--out", type=pathlib.Path, default=None, help="report directory")
    parser.add_argument("--worker", help=argparse.SUPPRESS)
    parser.add_argument("--pywdf", type=pathlib.Path, help=argparse.SUPPRESS)
    parser.add_argument("--json", help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.worker:
        worker(args.worker, args.pywdf, args.json)
        return 0
    if args.orig is None or args.fixes is None:
        parser.error("--orig and --fixes are required")
    orig = ce.resolve_pywdf(args.orig)
    fixes = ce.resolve_pywdf(args.fixes)

    lines = [
        "# Effect of the corrections on the R-type examples (srwdf-examples vs original pywdf)",
        "",
        f"date:    {datetime.datetime.now().isoformat(timespec='seconds')}",
        f"command: {' '.join([pathlib.Path(sys.executable).name, *sys.argv])}",
        f"orig:    {orig} @ {ce.git_describe(orig)}",
        f"fixes:   {fixes} @ {ce.git_describe(fixes)}",
        f"srwdf-examples:   {ce.REPO_DIR} @ {ce.git_describe(ce.REPO_DIR)}",
        "",
        "hybrid = library of orig with the examples of fixes (only E1/E2 remain)",
    ]
    with tempfile.TemporaryDirectory() as tmp_name:
        tmp = pathlib.Path(tmp_name)
        hybrid = make_hybrid(orig, fixes, tmp / "hybrid")
        for example in EXAMPLES:
            runs = {label: run_worker(example, label, checkout, tmp)
                    for label, checkout in (("orig", orig), ("hybrid", hybrid))}
            lines += ["", f"## {example}", "",
                      f"{'comparison':<48} {'peak':>9} {'orig max':>10} {'orig RMS':>10} "
                      f"{'hybrid max':>10} {'hybrid RMS':>10}"]
            for o, h in zip(runs["orig"], runs["hybrid"]):
                lines.append(
                    f"{o['name']:<48} {o['peak']:>9.3g} {o['max_abs']:>10.2e} {o['rms']:>10.2e} "
                    f"{h['max_abs']:>10.2e} {h['rms']:>10.2e}"
                )
            worst = {label: max(r["max_abs"] for r in rows) for label, rows in runs.items()}
            lines.append(f"{'maximum over the comparisons':<48} {'':>9} {worst['orig']:>10.2e} "
                         f"{'':>10} {worst['hybrid']:>10.2e}")
    text = "\n".join(lines) + "\n"
    print(text, end="")
    out_dir = (args.out or ce.PY_WRAPPER_DIR / "results" / "corrections_effect").resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    report = out_dir / "report.txt"
    report.write_text(text, encoding="utf-8", newline="\n")
    print(f"report: {report}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
