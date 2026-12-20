# TinyBuilder documentation

TinyBuilder is an experimental command-line tool for inspecting source code.
The read-only Rust CLI can read and search files on its own, or answer
questions using a local model. The [archived prototype](../archive/python/README.md)
has a different privilege model.

## Getting started

- [Build the Rust CLI from source](../rust/README.md)
- [Test native packages and benchmark controls](../tooling/README.md)
- [Read the security guide](SECURITY.md)

## Development status

- [Project status](PROJECT_STATUS.md) tracks the current work and open checks.
- [Release requirements](RELEASE_0_1.md) explain what must pass before a
  standalone 0.1 preview. The preview is on hold.
- [Benchmarks](https://github.com/MrPunyapal/TinyBuilder/tree/main/benchmarks)
  document the tasks, test setup, and results.
- [December 9 inspection study](research/2026-12-09-phase53-pilot.md) compares
  direct inspection with delegation on offline fixtures.
