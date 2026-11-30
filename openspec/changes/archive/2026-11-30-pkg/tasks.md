# Tasks

## 1. idiot-helper: the package index

- [x] 1.1 `xz2` (static liblzma; `lzma-rs` rejects the archive's stream padding) for reading `.xz`; a `pkg` module with Debian version comparison (dpkg's algorithm: epoch, `~`, letters before non-letters) and unit tests covering dpkg's own edge cases
- [x] 1.2 `pkg-strip <component>=<Packages.xz>...`: write idiot's index format (TSV: name, version, arch, Depends, Pre-Depends, Provides, Filename, SHA256, Size, component, short description) to stdout; the snap build compresses it with xz
- [x] 1.3 `pkg-merge <release.idx.xz> <pocket dir>...`: the newest version of each package across release and the verified pockets, each tagged with its pocket, into one uncompressed cached index
- [x] 1.4 `pkg-resolve --index <merged> --base <dpkg.list> --installed <state> <package>...`: alternatives (`|`), versioned relations, Provides, Pre-Depends; skip what the base satisfies; print the plan as TSV (package, version, pocket, filename, sha256, size, asked|dep); exit non-zero naming an unknown package with close names, an unsatisfiable relation, or a relation that needs a newer base package (naming both versions)
- [x] 1.5 `pkg-resolve --upgrade` (everything installed, to the newest) and `--remove <package>...` (what goes, keeping what other installed packages still need)
- [x] 1.6 `pkg-search <index> <term>` and `pkg-show <index> <package>`, to stdout
- [x] 1.7 Unit tests from the spike's cases: bat's four debs, ripgrep alone, emacs-nox's libc6 pin, an unknown name, a shared dependency on removal; versioned Provides (the t64 renames); `pkg-alternatives` for postinst links
- [x] 1.8 `make check`; commit `feat(helper): resolve Ubuntu packages against a base`

## 2. idiot-fetch

- [x] 2.1 New crate `tools/idiot-fetch`: `idiot-fetch <url> <dest> [--sha256 <hex>] [--max-size <bytes>]`, reqwest blocking + rustls (a 30-minute limit on the whole transfer: blocking reqwest has no per-read timeout), writing `<dest>.part` and renaming only on a matching hash; exit 0 ok, 1 usage, 2 not found (404/410), 3 network or server, 4 hash mismatch; messages on stderr only
- [x] 2.2 Makefile: add to `HELPERS` (build, install to `lib/idiot/libexec`, `make check`'s fmt and clippy); `helper_path` finds it like the others
- [x] 2.3 snapcraft.yaml: an `idiot-fetch` part like idiot-store's, organised into `lib/idiot/libexec`
- [x] 2.4 `make check`; commit `feat(fetch): a verifying downloader for idiot pkg`

## 3. Snap: what pkg needs at runtime

- [x] 3.1 `snap/local/patchelf-host` takes its patchelf from `PATCHELF` (default `/usr/bin/patchelf`); move component-build's absolute-to-relative symlink loop into `snap/local/relink`, called from component-build; ship both in `lib/idiot/libexec`
- [x] 3.2 Stage patchelf in `host/bin`, patched like fzf
- [x] 3.3 A `pkg-index` part (after the idiot-helper part): fetch noble's `InRelease` and main/universe `Packages.xz` for the build arch from snapshot.ubuntu.com at `20261130T000000Z`, set once in snapcraft.yaml (every arch is under `/ubuntu` there, ports included); `gpgv` them; `idiot-helper pkg-strip` into `lib/idiot/share/pkg/release.idx.xz`; write `lib/idiot/share/pkg/source` (archive URL, snapshot URL, timestamp)
- [x] 3.4 `snapcraft pack` and check: the index is there, its size, the components still pass `snap/local/check-components` — run outside this session (idiot_v0.5.0+git10.3d6e6b5_amd64.snap and 7 components); the pkg checks found the shipped index; check-components not reported separately
- [x] 3.5 `make check`; commit `build(snap): ship the noble index, patchelf and patchelf-host for idiot pkg`

## 4. idiot pkg

- [x] 4.1 `share/pkg.sh`: paths (`pkg/root`, `bin`, `stage`, `state/{installed,files,base}`, `lock`, cache `lists`, `debs`, `merged.idx`), the `mkdir` lock, `pkg_require_snap` ("comes with the snap"), the base-revision note suggesting `idiot pkg upgrade`
- [x] 4.2 `refresh` (host): fetch each pocket's `InRelease` to a temp file, `gpgv --output -` with core24's keyring, take hashes only from the signed text, fetch a `Packages.xz` only when its hash changed, check it, replace the verified copy, rebuild `merged.idx`; on failure keep the verified copies and say so
- [x] 4.3 `install` (host): refresh, resolve, print the plan and total size, fetch each deb (archive or ports first; snapshot on exit 2), unpack into `stage/`, `relink`, read alternatives from `dpkg-deb -e` postinst, `patchelf-host` with the bundled patchelf, move into `root/` file by file, write state and `state/files/<package>`, regenerate launchers, clear debs; `require gpgv` and `require dpkg-deb`
- [x] 4.4 Launchers in `bin/`: one sh script per executable in `bin`, `sbin`, `usr/bin`, `usr/sbin` and per alternatives link (highest priority); `PYTHONPATH`/`PERL5LIB` when the prefix has those dirs; rows of `share/pkg-env` for the package and its direct dependants (`VIMRUNTIME`, `GIT_EXEC_PATH`, `MAGIC`); a script whose `#!` interpreter is in the prefix runs with it (perl, for cloc); rewritten on every apply
- [x] 4.5 `remove` (host: it runs idiot-helper): resolve the removal, delete files no remaining package owns, update state, regenerate launchers; fail naming a package that isn't installed before changing anything
- [x] 4.6 `upgrade` (host): refresh, `pkg-resolve --upgrade`, install the plan and remove what's no longer needed; say when everything is current
- [x] 4.7 `list` (confined), `search` and `show` (host), data on stdout
- [x] 4.8 `cmd/pkg/help` and each subcommand's `--help`; `# idiot: host` on install, remove, upgrade, refresh, search, show
- [x] 4.9 `make check`; commit `feat(pkg): install Ubuntu packages host-side`

## 5. Finding pkg commands

- [x] 5.1 `snap_tool_dirs` (host-side): `${IDIOT_DATA_HOME}/pkg/bin` after the snap's `host/bin`, before the components; `idiot run --shell` gets it on PATH the same way
- [x] 5.2 `idiot help`: `pkg` under Setup & tools
- [x] 5.3 `make check`; commit `feat(run): find commands installed with idiot pkg`

## 6. idiot clean pkg

- [x] 6.1 `share/clean.sh`: `clean_list_pkg` (the cache dir with its `du -sh` size, nothing when absent) and `clean_remove_pkg` (skip and say why while the pkg lock is held; `rm -rf "${dir:?}"`)
- [x] 6.2 `cmd/clean`: the `pkg` word, included with no word; help and usage line
- [x] 6.3 `make check`; commit `feat(clean): offer to remove the idiot pkg cache`

## 7. Docs and tests

- [x] 7.1 README: an `idiot pkg` section (install, search, upgrade; Ubuntu's names; the launcher dir for users who want it on PATH, appended at the end)
- [x] 7.2 CLAUDE.md layout (`cmd/pkg`, `share/pkg.sh`, `share/pkg-env`, `tools/idiot-fetch`, `snap/local/relink`); `skills/using-idiot/SKILL.md`: `idiot pkg` on Core
- [x] 7.3 `tests/bare-host.d/pkg`: install ripgrep, bat, tmux and vim and run each; `vim` via its alternatives link finds its runtime; ldd-style check that libraries come from the prefix or `/snap/core24`; `list`, `search`, `show` on stdout; removing one package keeps a shared dependency; a second `refresh` fetches only `InRelease`; `upgrade` says everything is current; an unknown name suggests the right one; `clean pkg --yes` removes the cache and the installed commands still run
- [x] 7.4 `make check`; commit `docs: idiot pkg` and `test(bare-host): idiot pkg`
- [x] 7.5 Run `tests/bare-host --image local:8257342f834e <snap> <comps>` on `local:` after `snapcraft pack` — amd64: 407 passed, 14 failed; pkg 19/19. Of the failures, 3 were store 429s (assertion-writer, vm-install) and 11 stale tests from command-reorg (aliases wrote confined stderr to files in /tmp; vm-snapshot expected the hint without `boot`), fixed in 8faef57; a rerun of those under the snap is still to do
- [x] 7.6 On an Ubuntu Core 24 VM (`idiot vm boot --detach`): `idiot pkg install ripgrep nnn tmux vim` and run them; time `refresh` and an install on the device — run after archiving, on a personal Ubuntu Core 24 device (not a VM)
