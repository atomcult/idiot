# Tasks

## 1. Test runner and `make test`

- [x] 1.1 Add `tests/unit/run`: for each `tests/unit/*.sh`, make a temporary directory, set `HOME`, `IDIOT_DATA_HOME`, `IDIOT_CACHE_DIR`, `XDG_RUNTIME_DIR` and `NO_COLOR` for it, run the file with `ok`/`fail`/`skip`/`known` helpers, and remove the directory. Exit 1 if any line is `FAIL`. Verify: a scratch check file with one `fail` makes `tests/unit/run` exit 1; removing it exits 0.
- [x] 1.2 Add `test-rust` (`cargo test --quiet --locked --workspace` on tools/Cargo.toml), `test-sh` (`tests/unit/run`) and `test` (both) to the Makefile, and add `tests/unit/*` to the shfmt and shellcheck lists. Verify: `make test` runs the tests of all four crates (the output names idiot-store, idiot-helper, idiot-fetch and idiot-ui) and the sh runner.
- [x] 1.3 Replace the `cargo test --manifest-path tools/idiot-store/Cargo.toml` line in the README's Development section with `make test` and `make test-sh`, and add both to CLAUDE.md's Commands block. Verify: grep finds no `--manifest-path tools/idiot-store` in README.md.
- [x] 1.4 Run `make check` until it passes, then commit: `test: add make test with a sh runner and the workspace's cargo tests`.

## 2. First checks

- [ ] 2.1 `tests/unit/aliases.sh`: for each `old|new` line of `IDIOT_ALIASES` (sourced from share/aliases.sh), `./idiot <old> --help` prints the `note: 'idiot <old>' is now 'idiot <new>'` line on stderr and otherwise the same help as `./idiot <new> --help`; a command that only shares an alias's first word (`store list --help`) prints no note. Verify: the runner prints an `ok` line per alias; breaking one line of `IDIOT_ALIASES` gives a `FAIL`.
- [ ] 2.2 `tests/unit/quote.sh`: `shell_quote` round-trips a set of values (empty, spaces, `'`, `"`, `$HOME`, backquotes, a newline, `\\`, a trailing `\`, `*`) through `sh -c 'eval x=…'`, and through bash, zsh and fish when each is on PATH (`skip` otherwise). Mark fish's backslash values `known` with a comment naming the `shell-integration-fixes` change (design.md, Risks); if that change has landed, expect `ok` instead. Verify: the runner shows the round-trips as `ok`, fish's backslash cases as `known`, and a shell that isn't installed as `skip`.
- [ ] 2.3 `tests/unit/init.sh`: for bash, zsh and fish (each if installed), load `./idiot init <shell>` in that shell, run `idiot arch set arm64` and check `UBUNTU_STORE_ARCH` is `arm64` in that shell, then `idiot arch unset` and check it is unset, and check no `idiot.*` eval file is left in `XDG_RUNTIME_DIR`. Also check a failing command (`idiot nosuch`) returns non-zero through the wrapper. Verify: `ok` lines for each installed shell; removing the `rm -f` from the bash wrapper makes the leftover-file check `FAIL`.
- [ ] 2.4 `tests/unit/install.sh`: `make install-sh PREFIX=<tmp>/prefix DATA_HOME=<tmp>/data CACHE_HOME=<tmp>/cache`, then `<tmp>/prefix/bin/idiot version --short` equals `git describe --tags --always --dirty`, `idiot init bash` from it embeds the launcher path, and `make uninstall` with the same `PREFIX` removes `bin/idiot` and `lib/idiot`. Verify: `ok` lines; nothing is written under the real `~/.local`.
- [ ] 2.5 Check `make test-sh` takes under ten seconds on the dev machine; if not, move the slowest check behind `IDIOT_TEST_SLOW=1`. Verify: `time make test-sh`.
- [ ] 2.6 Run `make check` until it passes, then commit: `test: check aliases, quoting, the init wrappers and the source install`.

## 3. More of the tree in `make check`, and the hook

- [ ] 3.1 Add `.githooks/*` to the shfmt and shellcheck lists. Verify: `make check` names them; adding an unquoted expansion to `.githooks/pre-commit` makes it fail.
- [ ] 3.2 Add `# shellcheck shell=sh` and a `# shellcheck disable=SC2154` naming the template's variables (`here`, `comp`) to each `snap/local/wrap/*` file, and add them to `make check` (`shellcheck`, `shfmt -ln posix -d`). Verify: `make check` passes and names them; `snap/local/component-build` still produces the same wrappers (diff a wrapper built before and after, or ask the user).
- [ ] 3.3 Run `openspec validate --all` in `make check` when `openspec` is on PATH; otherwise print a `SKIP` line and continue. Verify: `make check` passes with it; `PATH=/usr/bin:/bin make check` (no openspec) prints the skip line and passes.
- [ ] 3.4 Change `.githooks/pre-commit` to `make check test-sh` and update its header comment. Verify: a commit with a failing unit check is refused.
- [ ] 3.5 Run `make check` until it passes, then commit: `chore(make): check hooks, wrap fragments and openspec; run sh tests before commit`.

## 4. CI (optional: drop this group if CI isn't wanted)

- [ ] 4.1 Add `.github/workflows/check.yml`: on push and pull_request to `main`, on `ubuntu-latest`, install shellcheck, shfmt, zsh and fish, Rust 1.91.1 with rustfmt and clippy, and openspec (npm), then run `make check test`. Verify: `actionlint` if available, and a push to a branch shows the workflow passing (ask the user to push).
- [ ] 4.2 Mention the workflow in the README's Development section. Verify: grep.
- [ ] 4.3 Run `make check` until it passes, then commit: `ci: run make check and make test on GitHub Actions`.
