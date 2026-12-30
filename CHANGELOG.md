# Changelog

All notable changes to this project are documented here. The format is based on
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres
to [Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.0.1] - 2026-12-29

The first version on crates.io.

### Fixed

- With only one value, or with equal ones, the concentration could be 0.9999999999999999 and not 1,
  so the deviation was not 0. It depended on the computer.

## [1.0.0] - 2026-12-29

First release.

### Added

- `Circular`, with the mean, the deviation, the concentration, the margin of the mean, the test of
  Rayleigh and κ.
- `difference`, between two angles.

[Unreleased]: https://github.com/fernandodilland/circstat/compare/v1.0.1...HEAD
[1.0.1]: https://github.com/fernandodilland/circstat/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/fernandodilland/circstat/releases/tag/v1.0.0
