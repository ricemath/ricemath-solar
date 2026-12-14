# Changelog

This file follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Each release is the git tag `go/v<version>`.
The version is the version of the Rust crate.
Version v0 makes no stability promise.

## [0.1.1]

### Added

- First Go release.
- Pure Go functions for solar position, Julian days, sunrise, transit and sunset.
- Air mass, extraterrestrial irradiance and clear-sky models.
- Irradiance decomposition, component closure and clear-sky index.
- Tilted-plane irradiance and incidence angle modifiers.
- Cell and module temperature models.
- Tracker geometry and row shading models.
- Input, result and error types for `float32` and `float64` calculations.
- Examples and reference-value tests.
- Optional cgo wrappers for the C library in a repository clone.

Tag: `go/v0.1.1`.
