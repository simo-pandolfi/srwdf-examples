# srwdf-examples

**Circuits on [srwdf](https://github.com/simo-pandolfi/srwdf) ported from the
WaveDigitalFilters examples, through pywdf**

[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](#license)

[srwdf](https://github.com/simo-pandolfi/srwdf) is a Wave Digital Filter
library for Rust, a port of [pywdf](https://github.com/gusanthon/pywdf). Some
pywdf examples derive from the C++ examples of Jatin Chowdhury's
[WaveDigitalFilters](https://github.com/jatinchowdhury18/WaveDigitalFilters),
which are licensed under the GPL-3.0. Their Rust ports live here, under the
same licence, so that srwdf can stay MIT OR Apache-2.0.

They are examples of use of srwdf, in particular of its R-type adaptors, and
test cases: every circuit is compared with the same pywdf example and with a
model independent of pywdf.

---

## Circuits

| Circuit | Shows | pywdf example | WaveDigitalFilters |
|---|---|---|---|
| `PassiveLpf` | nested series and parallel adaptors | `passivelpf.py` (corrected: E4) | `PassiveLPF` (structure) |
| `LcOscillator` | switch at the root | `lc_oscillator.py` (corrected: E5) | `LCOscillator` |
| `Tr808HatResonator` | root R-type adaptor with an op-amp in the matrix | `tr_808_hatresonator.py` | `TR_808/HatResonator` |
| `BaxandallEq`, `UnadaptedBaxandallEq` | R-type adaptor under the source, and at the root | `baxandalleq.py` (corrected: E9–E11) | `BaxandallEQ` |

Apart from the corrections they keep the choices of the pywdf examples: the
TR-808 resonator reproduces the pywdf scattering matrix, which is not a
physical circuit, and the LC oscillator opens its switch in series with the
inductor. For a resonator with a switch, a tone stack or a clipper written
from published schematics, see the `circuits` feature of srwdf.

```toml
[dependencies]
srwdf-examples = { git = "https://github.com/simo-pandolfi/srwdf-examples", tag = "v0.1.0" }
```

---

## Examples

```bash
cargo run --example passive_lpf
cargo run --example lc_oscillator
cargo run --example tr808_hat_resonator
cargo run --example baxandall_eq
```

With `--features analysis` (srwdf's plots) they also write the plots of the
pywdf programs as SVG files.

---

## Validation

```bash
cargo test                  # circuits against independent models, no allocation in the sample loop
cargo test -- --nocapture   # also prints the measured errors
```

`py_wrapper/` holds the Python bindings of these circuits and the scripts
that compare them with pywdf, sample by sample: all the comparisons are
bit-identical to the corrected pywdf. The scattering matrices of the R-type
circuits are generated from the pywdf code by `py_wrapper/tools/gen_scatter.py`.
The corrections, the references and every result are in
[VALIDATION.md](VALIDATION.md).

---

## Credits & Attribution

- Circuits: Jatin Chowdhury, WaveDigitalFilters (GPL-3.0).
- pywdf examples: Gustav Anthon and Xavier Lizarraga (MIT), ported here.
- WDF library: srwdf (MIT OR Apache-2.0).

See [ATTRIBUTION.md](ATTRIBUTION.md) for the details.

---

## AI assistance

This project was developed with the help of Claude (Anthropic), an AI
assistant. The author directed the design choices; correctness relies on the
tests and on the numerical validation described above.

---

## License

GNU General Public License, version 3 only ([LICENSE](LICENSE)), the licence
of the WaveDigitalFilters examples from which these circuits derive.
