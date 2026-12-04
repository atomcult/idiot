# Tasks

## 1. A state directory is one VM's

- [x] 1.1 In `cmd/vm`'s `_link_state_dir`, accept only a missing, empty or `vm.conf`-holding directory and refuse one whose `pwd -P` is another VM's, before `mkdir`/`ln`; verify with a new `tests/unit/vm-state-dir.sh` covering the spec's first four scenarios (no qemu needed: they fail or succeed before the emulator)
- [x] 1.2 Remove the name's link when the boot fails before `vm.conf` is written; verify the "failed first boot leaves no name" scenario in the same test
- [x] 1.3 Delete and reset on a linked directory remove only `snapshots/<n>/` with a `snapshot.conf`, then `rmdir snapshots`; verify the "user's own snapshots directory" scenario in the same test, and that `tests/bare-host.d/vm-snapshot` still passes its delete checks (run with 7.2)
- [x] 1.4 One validator for `--port`/`--ssh-port` values, used for the command line and for `ports`/`ssh_port` read from `vm.conf`; verify the "recorded ports" scenario in the unit test
- [x] 1.5 Update `idiot vm boot --help`, the README and `skills/using-idiot` where they describe `--state-dir`; verify `tests/unit/help.sh` passes
- [x] 1.6 `make check`, then commit: `fix(vm)!: a --state-dir is one VM's, and only idiot's files go`

## 2. Paths QEMU's options can carry

- [x] 2.1 Add `vm_qemu_value` (commas doubled) in `share/vm.sh` and use it for every `file=`/`path=` value in `cmd/vm` and `share/vm-firmware.sh`; verify with a unit test of the function and of the `disk_flags` built for `core,24.img`
- [x] 2.2 `vm boot` refuses an `IDIOT_VM_DIR` whose resolved path has whitespace or a comma, before swtpm or qemu start; verify the spec's third scenario in `tests/unit/vm-state-dir.sh`
- [x] 2.3 Check with a real QEMU that a comma-and-space image path opens, in place (`file=` escaped) and as an overlay's backing file; verified by running the host's qemu-system-x86_64 on `My Images/core,24.img`: unescaped fails, escaped and the overlay open. (Not added to `tests/bare-host.d/vm`: its boot needs the Ubuntu Core image, which isn't downloaded here, so a change there couldn't be run.)
- [x] 2.4 `make check`, then commit: `fix(vm): commas and spaces in paths reach qemu as paths`

## 3. Control characters are shown, not sent

- [x] 3.1 Add the escaping function to `tools/idiot-ui` with unit tests (ESC, BEL, DEL, a C1 character, tab and newline left alone, plain UTF-8 unchanged); verify `cargo test -p idiot-ui`
- [x] 3.2 Use it in `idiot-store`'s `field()` (`cmd/query.rs`, `cmd/metrics.rs`); verify with Rust tests that a summary and a display name with ESC and BEL come out escaped and the field count is unchanged
- [x] 3.3 Use it in `idiot-helper`'s assertion summary and its `draft check` and `draft read` messages, not in any raw output; verify with Rust tests, and a `tests/unit/` check that `idiot assertion show` on a fixture with ESC in `display-name` prints no ESC byte and keeps its `signature:` line
- [x] 3.4 Check the sh lines that print header values without the helper (`cmd/assertion/push`, `share/assertion.sh` `as_source_say`) and route them through the helper's escaped output; verify the spec's "before publishing" scenario in the unit check
- [x] 3.5 Confirm the full-screen screens draw a control character as nothing a terminal acts on (a Rust test in `tools/idiot-ui` drawing text with ESC, BEL and C1 into a test backend: no control character in the buffer)
- [x] 3.6 `make check` and `make test`, then commit: `fix(helpers): control characters in assertion and store text are shown escaped`

## 4. assertion fetch -o refuses a directory

- [x] 4.1 In `cmd/assertion/fetch`, fail before fetching when `-o` names a directory or its directory doesn't exist; verify with a `tests/unit/` check (no network: it fails first) and that `tests/bare-host.d/assertion-writer`'s fetch checks are unchanged
- [x] 4.2 `make check`, then commit: `fix(assertion): fetch -o refuses a directory`

## 5. Confined only inside the idiot snap

- [x] 5.1 Set `IDIOT_CONFINED` in `share/common.sh` (the idiot snap's `SNAP` when `SNAP_NAME` is `idiot`) and read it wherever `SNAP` being set meant "confined" (`idiot`, `common.sh`, `cmd/init`, `cmd/doctor`; `SNAP_COMPONENTS` and `SNAP_INSTANCE_NAME` only when confined); die on an empty `SNAP_USER_COMMON` inside the snap; verify with a new `tests/unit/foreign-snap.sh` covering the spec's four scenarios
- [x] 5.2 Check `cmd/doctor`, `share/clean.sh` and `share/pkg.sh` for their own `SNAP` tests and move them to the helper; verify `tests/unit/init-snap.sh`, `host-side.sh` and `doctor-tools.sh` still pass
- [x] 5.3 Update CLAUDE.md's "Confined and host commands" section; `make check`, then commit: `fix(snap): confined means the idiot snap, not any SNAP`

## 6. Completion offers plain words

- [x] 6.1 `_cp_filter` keeps only plain-word lines; `assertcache_set` and `assertcache_add` record only such names; verify the spec's three scenarios in `tests/unit/complete.sh`, and that `tests/unit/complete-all.sh` passes
- [x] 6.2 `make check`, then commit: `fix(complete): candidates and cached names are plain words`

## 7. Integration

- [x] 7.1 `make test` and `openspec validate --all` pass
- [x] 7.2 `make snap-clean`, `make snap`, `make bare-host` (amd64): all checks pass, including doctor's helper identity after the helpers' rebuild
  - 2026-12-04: at 05030b1 `make snap-clean`, `make snap` and `make bare-host` ran: check-components passed, bare-host 825 passed, 1 failed (`pkg: contain (c)`: the earlier newline refusal didn't name the path). Fixed in 9be2126 and the message checked by hand against the test's expected text. The rerun was held up: `make snap` needs snapshot.ubuntu.com, which answered 502/503 for over 40 minutes, and the failed pack left `build/amd64/` empty.
  - Later the same day, at 57799c2: `make snap` packed (check-components: all eight indexes ok, binaries all amd64) and `make bare-host` gave 826 passed, 0 failed.
