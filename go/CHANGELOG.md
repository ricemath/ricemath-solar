# Changelog

This file follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Each release is the git tag `go/v<version>` (for example, `go/v0.1.2`).
The version matches the Rust crate. Version v0 makes no stability promise.

## [0.1.2]

### Added

- First Go release.
- Pure Go functions for solar position, Julian days, sunrise, transit and sunset.
- Air mass, extraterrestrial irradiance, clear-sky models and clear-sky index.
- Irradiance decomposition, component closure, transposition and incidence angle modifiers.
- Cell and module temperatures, tracker geometry and row shading models.
- Input, result and error types for `float32` and `float64` calculations.
- Examples, reference-value tests and optional cgo wrappers for the C library in a clone.
