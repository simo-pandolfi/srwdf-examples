# Changelog

All notable changes to this project are documented in this file. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.0] - 2026-12-19

First release.

### Added

- `PassiveLpf`, `LcOscillator`, `Tr808HatResonator`, `BaxandallEq` and
  `UnadaptedBaxandallEq`, on srwdf 0.1.0, with one example program per
  circuit.
- Tests against models independent of pywdf and an allocation check of the
  sample loop.
- `py_wrapper`: Python bindings, comparisons with pywdf, generator of the
  scattering matrices, effect of the corrections.

[0.1.0]: https://github.com/simo-pandolfi/srwdf-examples/releases/tag/v0.1.0
