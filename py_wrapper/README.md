# py_wrapper

Python bindings (PyO3 + maturin) of the srwdf-examples circuits, and the
scripts that compare them with pywdf. The results go into `VALIDATION.md` at
the root of the repository.

The bindings wrap the circuits of the crate; the scripts use only the
reference pywdf and the circuits through these bindings: there are no Python
ports or replicas of the DSP. This folder is a standalone crate
(`srwdf_examples_py`): it is not in a workspace with srwdf-examples, it is
excluded from its package and it is not built by its CI.

| Python class (`srwdf_examples_py`) | Wraps | pywdf |
|---|---|---|
| `PassiveLpf` | `srwdf_examples::PassiveLpf` | `examples/passivelpf.py` (`PassiveLPF`, corrected: E4) |
| `LcOscillator` | `srwdf_examples::LcOscillator` | `examples/lc_oscillator.py` (`LCOscillator`, corrected: E5) |
| `Tr808HatResonator` | `srwdf_examples::Tr808HatResonator` | `examples/tr_808_hatresonator.py` (`TR_808_HatResonator`) |
| `BaxandallEq`, `UnadaptedBaxandallEq` | `srwdf_examples::BaxandallEq`, `UnadaptedBaxandallEq` | `examples/baxandalleq.py` (`BaxandallEQ`, `UnadaptedBaxandallEQ`, corrected: E9–E11) |

Method names follow the pywdf `Circuit` class: `process_signal` and
`get_impulse_response` reset the circuit first, `process_sample` does not;
`process_block` processes an array without resetting. `get_impulse_response`
takes a number of samples (pywdf takes a duration in seconds). Circuit-specific
setters keep the pywdf names (`set_cutoff`, `set_params`, …). The corrected
examples need a pywdf-ref checkout that contains the corrections (see
`VALIDATION.md`).

## Setup

Requirements: Rust toolchain, Python >= 3.11, a pywdf checkout
(`simo-pandolfi/pywdf-ref`, branch `fixes`).

From the `py_wrapper` folder:

```powershell
python -m venv .venv
.venv\Scripts\activate            # Linux / macOS: source .venv/bin/activate
pip install maturin numpy scipy matplotlib
python -m maturin develop --release
```

`scipy` and `matplotlib` are imported by pywdf. Rebuild with
`python -m maturin develop --release` after any change to the crate or to
`src/`.

## Running a comparison

Every script is a module of the `tools` package, run from the `py_wrapper`
folder:

```powershell
python -m tools.compare_baxandall_eq                      # pywdf from $PYWDF_REF or ..\..\pywdf-ref
python -m tools.compare_baxandall_eq --pywdf C:\path\to\pywdf-ref
python -m tools.compare_baxandall_eq --help
```

The pywdf checkout is chosen with `--pywdf`; the default is the `PYWDF_REF`
environment variable, then `pywdf-ref` next to the srwdf-examples
repository. The scripts put `<checkout>/pywdf` at the front of `sys.path`,
because the pywdf examples import `core.wdf` directly.

Each script prints its report and writes it to `results/<example>/report.txt`
(`--out` overrides the folder). The header records the date, the command and
the commits of pywdf and srwdf-examples. The last line is the row for
`VALIDATION.md`. The exit status is 0 if every comparison is within its
tolerance, 1 otherwise. `results/` is not versioned.

## Other tools

- `python -m tools.gen_scatter [EXAMPLE ...]` regenerates the files of
  `src/scatter/` from the pywdf examples (same `--pywdf` option); `--check`
  only reports whether they are up to date (exit status 1 if not).
- `python -m tools.corrections_effect --orig PATH --fixes PATH` runs the
  comparisons of the two R-type examples against the original pywdf
  (`orig-3a1dac9`) and against a temporary copy with the original library and
  the corrected examples, which isolates E1/E2 (table "R-type examples" in
  `VALIDATION.md`). A measurement: the exit status is always 0.
- `python -m tools.bench_pywdf` times the pywdf examples and the
  `srwdf_examples_py` classes on the same white noise (minimum of five runs).
  Times depend on the machine.

## Layout

```
Cargo.toml                    standalone crate srwdf_examples_py (cdylib)
src/
  lib.rs                      Python module srwdf_examples_py
  circuits/
    mod.rs                    shared helpers (process_block)
    py_baxandall_eq.rs        BaxandallEq, UnadaptedBaxandallEq
    py_lc_oscillator.rs       LcOscillator
    py_passive_lpf.rs         PassiveLpf
    py_tr808_hat_resonator.rs Tr808HatResonator
tools/
  bench_pywdf.py              time per sample of pywdf and srwdf_examples_py
  compare_baxandall_eq.py     baxandall_eq vs pywdf BaxandallEQ, UnadaptedBaxandallEQ
  compare_engine.py           pywdf loading, signals, metrics, report
  compare_lc_oscillator.py    lc_oscillator vs pywdf LCOscillator
  compare_passive_lpf.py      passive_lpf vs pywdf PassiveLPF
  compare_tr808_hat_resonator.py  tr808_hat_resonator vs pywdf TR_808_HatResonator
  corrections_effect.py       effect of the corrections on the R-type examples
  gen_scatter.py              R-type scattering matrices from the pywdf examples
```
