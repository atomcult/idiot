# Tasks

## 1. Kernel series completion

- [x] 1.1 Before changing anything, record every first-word answer: for each `"<path>:#1"` entry in `share/complete.sh`, plus `kernel` and `init`, save `./idiot __complete <path> ''` (from a source checkout with `IDIOT_DATA_HOME` and `IDIOT_CACHE_DIR` in a temp dir holding one saved credential, store, profile and VM) to a file in the scratchpad. Verify: one file per path.
- [x] 1.2 In `complete_words`' first-word branch, ask `complete_values` for `#1` first. Use its answer when it is non-empty and not `:files`; otherwise use the help's `s`/`p` rows; otherwise the table's answer, as today. Add `"kernel:#1"` (`_cp_column` of `share/kernels/series`) beside `kernel:--series`. Verify: rerun 1.1's answers and diff them. Only `kernel` may differ (now every series). Any other difference is either kept and named in the commit message, or fixed.
- [x] 1.3 Add `cpl "bionic" kernel bi` and `cpl "bash fish zsh" init ''` to `tests/unit/complete.sh`, and `kernel bi` to `tests/bare-host.d/complete`'s `cpl` lines. Verify: `make test-sh` passes.
- [x] 1.4 Run `make check` until it passes, then commit: `fix(complete): complete every kernel series as kernel's first word`.

## 2. Example subcommand help

- [x] 2.1 In `cmd/example`, give `list`, `add`, `remove`, `drop` and `update` a help check on their first argument (`-h`, `--help`, `help`). Each prints its own usage with `help_heading`, plus `help_option "--all"` for `remove` and `drop`, and exits 0 before doing anything. Verify: `./idiot example <sub> --help`, `-h` and `help` each print `Usage:` and exit 0 for all five, and `./idiot example list` still lists.
- [x] 2.2 In `do_add`, refuse a name starting with `-` and the name `help`, with the existing invalid-name error. Verify: `./idiot example add -x canonical/my-snap` fails and saves nothing (temp `IDIOT_DATA_HOME`).
- [x] 2.3 Add `example list`, `example add`, `example remove`, `example drop` and `example update` to the `extra` list in `tests/bare-host.d/help`. Verify: `bash -n` on the file; bare-host in a `local:` container, or ask the user.
- [x] 2.4 Run `make check` until it passes, then commit: `fix(example): show help for each subcommand's --help`.

## 3. Sign's next step, and the main help spec

- [ ] 3.1 In `cmd/assertion/sign`, after the signature line: for a model written to a file (`out` isn't `-`) that isn't classic (`classic` isn't `true` in the draft), say `Build an image with: idiot image build <file>`, quoted like the push line. Verify: read the branch against the push line's. Then, with a private `SNAP_GNUPG_HOME` and a test key (never the user's keyring), sign a model draft from `idiot assertion new model --no-edit` and check that the last stderr line names `idiot image build`. Ask the user before any store call with their credential.
- [ ] 3.2 Mention the suggestion in the `assertion sign` row of `skills/using-idiot/references/commands.md`. Verify: grep for `image build` in that row.
- [ ] 3.3 Run `make check` until it passes, then commit: `feat(assertion): point a signed model at idiot image build`. The command-layout delta (Main help lists `image`) needs no code: `NO_COLOR=1 ./idiot --help` already shows `image` under VM & device.
