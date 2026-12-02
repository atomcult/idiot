# Tasks

## 1. Fetching another series' pockets

- [x] 1.1 Add an optional architecture argument (ninth, default `pkg_source arch`) to `pkg_fetch_list` in share/pkg.sh, and an optional fifth argument to `_pkg_refresh_failed` for what it says in place of "resolving without it"; verify `idiot pkg refresh` and tests/bare-host.d/pkg behave as before (its second-refresh check still fetches only InRelease)
- [x] 1.2 Add `pkg_series_lists <suite> <arch>` to share/pkg.sh: archive.ubuntu.com for amd64/i386, else ports.ubuntu.com; the snap's keyring, else the host's, else die naming it; `-updates` and `-security`, all four components, into `${IDIOT_PKG_CACHE}/series/<suite>-<pocket>-<arch>/`; fail when a pocket has no verified copy at all. Verify by hand that it fetches jammy for arm64 on an amd64 host, that a second call downloads only InRelease, and that `pkg_refresh` leaves `series/` alone
- [x] 1.3 Update the share/pkg.sh header comment and CLAUDE.md's pkg.sh line for the series cache; verify `make check` passes
- [x] 1.4 Commit: `feat(pkg): fetch another series' update pockets`

## 2. The comparison helper

- [x] 2.1 Add `pkg-fresh` to tools/idiot-helper/src/pkg.rs and the main.rs dispatch and usage: read `name=version` lines (dropping a `:arch` suffix) and `<pocket>=<component>=<Packages>` lists; the newest per name with `vcmp`, `security` winning a tie; statuses current/outdated/newer/release; TSV sorted by name, or `--json` with the snap's name, version, base, series and arch; exit 2 on usage or unreadable input
- [x] 2.2 Unit tests in pkg.rs, all passing under `cargo test --manifest-path tools/Cargo.toml -p idiot-helper`: each status; a tie between pockets reporting `security`; epochs and `~` ordering through `vcmp`; a `:arch` suffix; the JSON shape
- [x] 2.3 Run `make check` and commit: `feat(helper): pkg-fresh compares a snap's packages with the archive`

## 3. `idiot inspect snap --packages`

- [ ] 3.1 Parse `--packages`, `--check`, `--tsv` and `--json` in cmd/inspect/snap (`--check`, `--tsv` and `--json` only with `--packages`; `--tsv` and `--json` exclusive); without `--packages` the behaviour is unchanged. Verify `idiot inspect snap idiot_*.snap` still prints meta/snap.yaml
- [ ] 3.2 Read snap/manifest.yaml and meta/snap.yaml with awk: base (or the snap's own name for `type: base`), architecture (manifest, snap.yaml, then the host), primed-stage-packages. Map core20/22/24/26 to focal/jammy/noble/resolute. Give the errors for no manifest (naming `SNAPCRAFT_BUILD_INFO=1`), an unknown or bare base, and no stage packages (exit 0), and the focal ESM note. Verify each against a hand-made snap (`snap pack` of a meta/ and snap/ directory)
- [ ] 3.3 Call `pkg_series_lists` and `pkg-fresh`; print the aligned table (a header and coloured statuses on a terminal, plain when piped), `--tsv` raw, `--json` as is; the outdated and security counts on stderr; `--check` exits 1 only when an `outdated` row's pocket is `security`. Verify against a real Launchpad-built snap with a manifest, and that `idiot pkg search` afterwards shows only the base series' packages
- [ ] 3.4 Update the help in cmd/inspect/snap (usage, the four flags, what `release` means, how to get a manifest)
- [ ] 3.5 Update the docs: the README's inspect section; the Tasks table in skills/using-idiot/SKILL.md ("Are a snap's stage packages current"); and references/commands.md's `inspect snap` row (`--packages [--check] [--tsv|--json]`, needs network, the exit status). Verify they match the help text
- [ ] 3.6 Add checks to tests/bare-host.d/inspect, verifying they pass in a bare-host run:
  - a `snap pack`ed core22 amd64 snap whose manifest lists jammy's release `libssl3` (outdated, pocket security), a package missing from both pockets (`release`) and one at a far-future version (`newer`);
  - `--check` exits 1, and a manifest without the libssl3 line exits 0;
  - `--tsv` has five tab-separated columns;
  - `--json | jq` gives the series;
  - a snap without a manifest fails mentioning `SNAPCRAFT_BUILD_INFO`;
  - a second run downloads only InRelease (the lists' sha256 files unchanged).
- [ ] 3.7 Run `make check` and commit: `feat(inspect): compare a snap's stage packages with the archive`

## 4. Integration

- [ ] 4.1 Run `tests/bare-host` on the built snap with the core component (24.04 image and the 26.04 default); verify the new inspect checks and the existing pkg checks all pass, then tick this change's tasks and commit: `docs(openspec): inspect-snap-packages passes bare-host`
