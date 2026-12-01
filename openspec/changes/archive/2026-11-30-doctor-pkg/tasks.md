# Tasks

## 1. Doctor

- [x] 1.1 `check_install`: the `idiot-fetch` line (missing / doesn't run / ✓), like idiot-helper's
- [x] 1.2 `check_packages` (snap only, skipped confined, left out with nothing installed and no source): counts by source; earlier series and base revision `!`; per launcher target (and `.real` / interpreter), `ld.so --list` through the base's loader: missing file or "not found" `✗`, a library outside the prefix and the base `!`; sources without `lists/src-<id>/when` `!`; `-security` older than 7 days (or never) `!`
- [x] 1.3 `idiot doctor --help` mentions the packages section; `make check`; commit `feat(doctor): check idiot pkg's prefix, sources and indexes`

## 2. Docs and tests

- [x] 2.1 README's doctor example and the using-idiot skill (doctor reports pkg problems)
- [x] 2.2 `tests/bare-host.d/pkg`: after installing, doctor's packages section is `✓`; a deleted library makes its command `✗`; a backdated security `when` gives the stale `!`; a removed `state/series` gives the earlier-series `!`; `tests/bare-host.d/doctor`: no packages section without pkg, and the idiot-fetch line — the pkg check passed 33/33 locally against a core26 stand-in
- [x] 2.3 `make check`; commit `docs: doctor's package checks` and `test(bare-host): doctor's package checks`
- [ ] 2.4 `tests/bare-host` on `local:` after `snapcraft pack` — archived with this open: the bare-host run was still to do
