# Tasks

## 1. Local .deb files

- [x] 1.1 `share/pkg.sh`: `pkg_local_line <file>` (validate with `dpkg-deb -I`, arch is the snap's or `all`, index line with pocket `src:local`, absolute Filename, SHA256, size); `pkg_name_args` turns an existing `*.deb` argument into `--from local=<pkg>` and collects the lines; `pkg_resolve` uses merged.idx plus those lines when there are any (pkg-resolve takes --index more than once, rather than concatenating indexes: core26 has no xz)
- [x] 1.2 `pkg_apply`: a `src:local` line copies its file into the deb cache (then the usual SHA256 check); a note that it's installed unverified
- [x] 1.3 `tools/idiot-helper`: an installed `src:local` package is kept on upgrade without a note; unit test
- [x] 1.4 `pkg source add` refuses the name `local`
- [x] 1.5 `make check`; commit `feat(pkg): install a local .deb`

## 2. The user's own directory

- [x] 2.1 `share/common.sh`: `snap_tool_dirs` lists `${IDIOT_DATA_HOME}/bin` before idiot pkg's launchers
- [x] 2.2 `make check`; commit `feat(run): find the user's own programs in ~/snap/idiot/common/bin`

## 3. Docs and tests

- [x] 3.1 README (local .debs, the directory), the using-idiot skill
- [x] 3.2 `tests/bare-host.d/pkg`: build a tiny .deb with `dpkg-deb -b` (a script and a dependency on an Ubuntu package), install it, it's listed as `local`, upgrade keeps it, remove removes it; a non-package `.deb` refused; a static binary in `~/snap/idiot/common/bin` found by `idiot run` — the pkg check passed 41/41 locally against a core26 stand-in
- [x] 3.3 `make check`; commits `docs: …`, `test(bare-host): …`
