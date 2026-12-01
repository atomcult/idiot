# Tasks

## 0. Before applying

- [x] 0.1 Archive the core26 change (this change's pkg deltas are written against its spec text)

## 1. idiot-helper

- [x] 1.1 `pkg-dearmor <in> <out>`: ASCII armour to binary packets, CRC24 checked; binary input copied; unit tests with deadsnakes' key and a corrupted one
- [x] 1.2 `pkg-ppa <json>`: `fingerprint\tprivate\tstatus` from Launchpad's archive JSON; exit 1 on a missing field
- [x] 1.3 The index's pocket `src:<name>`; `pkg-resolve --from <source>=<pkg>`: named packages only from their source, dependencies Ubuntu first then that source (passed down the chain), plain names and everything else never from a source; installed packages keep their pocket's source on upgrade and keep; an unknown name from a source names the source
- [x] 1.4 `pkg-search` and `pkg-show` cover sources (`<source>/<pkg>`) and show the component
- [x] 1.5 Unit tests: named from a PPA with Ubuntu and PPA deps; a plain name ignores a newer source package; upgrade keeps the source; a missing name; a dependency only the source has
- [x] 1.6 `make check`; commit `feat(helper): package sources in the resolver, dearmor, Launchpad lookups`

## 2. restricted and multiverse

- [x] 2.1 `PKG_COMPONENTS` and the `pkg-index` part: main restricted universe multiverse
- [x] 2.2 `make check`; commit `feat(pkg): restricted and multiverse`

## 3. idiot pkg source

- [x] 3.1 `share/pkg.sh`: sources under `${IDIOT_PKG_DIR}/sources/<id>/`; `pkg_source_verify` (`gpgv --status-fd 1` with the source's keyring, `VALIDSIG`'s primary fingerprint equal to the recorded one); refresh loops over every source into `lists/src-<id>/` with the replay guard, and the merge takes them as `src:<name>`
- [x] 3.2 `cmd/pkg/source/help`, `add` (ppa: via Launchpad and the keyserver, or `<name> <url> <suite> <component>... --key <file>`; fingerprint shown and confirmed on /dev/tty or `--yes`; the index fetched and verified before anything is written), `list` (confined, stdout), `remove` (host: it takes the pkg lock; refuses while packages from it are installed)
- [x] 3.3 `install`: `<source>/<pkg>` and `--from <source>`; `pkg list`'s fourth column; `show <source>/<pkg>`; upgrade's note when a source no longer has an installed package; a source's .deb fetched from that source only; patchelf-host no longer moves a non-PIE program's interpreter (deadsnakes' python3.13 segfaulted), launchers skip its hidden .real copy
- [x] 3.4 `make check`; commit `feat(pkg): package sources (PPAs and apt repos)`

## 4. Docs and tests

- [x] 4.1 README (sources, the rule, restricted/multiverse), CLAUDE.md layout, the using-idiot skill (ask before adding a source: it trusts a new key)
- [x] 4.2 `tests/bare-host.d/pkg`: add `ppa:deadsnakes/ppa --yes`, `source list`, install `ppa:deadsnakes/ppa/python3.13` (or whichever Python it publishes for resolute) and run it, a plain name from Ubuntu, remove refused while in use, remove the package then the source; a source whose recorded fingerprint is changed by hand is set aside on refresh; a multiverse install — passed 31/31 locally against a core26 stand-in snap
- [x] 4.3 `make check`; commit `docs: idiot pkg sources` and `test(bare-host): idiot pkg sources`
- [ ] 4.4 `snapcraft pack` and `tests/bare-host` on `local:` — archived with this open: the bare-host run was in progress (its pkg checks passed 31/31 against a local core26 stand-in)
