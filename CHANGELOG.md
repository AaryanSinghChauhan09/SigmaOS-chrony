# Changelog

## Unreleased

### Added

- Add persistent store and CLI over the component model (2026-12-06, `570d6a6`)

### Fixed

- --help prints usage to stdout and exits 0 (2026-12-15, `23b960e`)
- mutex poison recovery via into_inner (2026-12-08, `f883469`)
- recover from SigmaTime mutex poisoning instead of expect (2026-12-08, `2690cf5`)

### Changed

- real chronyc-style CLI over sigmatime SNTP backend (2026-12-07, `353a8fb`)
- real SNTP sync, hwclock RTC write, UTC time formatting (2026-12-07, `3767ea2`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `127b87b`)
