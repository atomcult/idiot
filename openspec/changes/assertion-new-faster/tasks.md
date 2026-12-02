## 1. Several snaps in one `idiot-store info`

- [ ] 1.1 In `tools/idiot-store` (`main.rs` `InfoArgs`, `cmd/query.rs` `run_info`), accept several snaps with `--into <dir>`. Using one client, write each snap's lines to `<dir>/info.<snap>` (through a temp file and a rename), or `info.<snap>.none` for not found, or `info.<snap>.fail` with the message. Exit 0 once every snap has an answer. One snap without `--into` behaves exactly as before. Update the module doc comment. Verify: `cargo test -p idiot-store`, with a test against the test-data store; `idiot-store info --into "$d" snapd core24 nosuchsnap` writes two answers and a `.none`.
- [ ] 1.2 Run `make check` until it passes, then commit: `feat(store-helper): look up several snaps in one info run`.

## 2. Cached account and the prefetch

- [ ] 2.1 Make `as_account_id` in `share/assertion.sh` use the whoami cache:
  - only for a named credential that hasn't expired, and when the credential file is not newer than the cache;
  - write a live answer back to the cache, private.

  Verify: with a cached saved credential, `idiot assertion new model --no-edit -o - --set model=t` makes no `whoami` request (check with a stub `idiot-store` in a copied tree's `libexec/`, which logs its subcommands).
- [ ] 2.2 Add `as_prefetch`. It computes the snaps to look up (new: `--snap` names, essentials and console-conf for the base and architecture; edit: all snaps with `--refresh` or `--snap`) and starts `idiot-store info --into "${work}"` in the background. Record its pid and list. Kill the job in the cleanup trap of `cmd/assertion/new` and `cmd/assertion/edit`. Verify: with the stub helper, a `--no-edit` model run calls `info` once with all the snaps.
- [ ] 2.3 Make `as_lookup` wait for the prefetch while it runs and the snap is in its list, then read the files. Other snaps are looked up singly as before. Verify: the stub run in 2.2 makes no other `info` calls; plain mode with a `--snap` outside the list makes one more.
- [ ] 2.4 Run `make check` until it passes, then commit: `perf(assertion): look the snaps up once, in the background`.

## 3. The sheet opens first

- [ ] 3.1 In `tools/idiot-helper/src/ui/draft.rs`, accept `--pending` for models, and update the module doc. A pending model snap shows "filled in when writing", and `result()` emits it with its `default-channel`. Verify: `cargo test -p idiot-helper`, with a unit test loading a model with `--pending` and checking `result()`.
- [ ] 3.2 In sheet mode, make `as_model_essentials` and `as_given_snaps` write records and pending lines instead of looking up. On `w`, a proposed gadget or kernel with no revision becomes a store problem (the sheet reopens), and a proposed console-conf with no revision is dropped with a warning. Verify: with the stub helper and a pseudo-terminal (`script -qc`), the sheet starts before `info` returns (the stub sleeps for 3 s), and the draft written after `w` equals the one written before this change.
- [ ] 3.3 Make the sheet's `--channels-cmd` read `${work}/info.<snap>` when it exists, falling back to `cmd/store/channels --tsv`. Share the TSV formatting with `cmd/store/channels`. Verify: with the stub, opening a prefetched snap's channel menu makes no extra `info` call.
- [ ] 3.4 Add bare-host checks to `tests/bare-host.d/assertion-writer`: a `--no-edit` model and validation set still write the same drafts, and a run with a cached account makes no `whoami` call (by counting stub calls, if the test already copies a tree; otherwise by timing below a bound). Verify: bare-host in a `local:` container, or ask the user.
- [ ] 3.5 Update the README's and the skill's note on what `assertion new` asks the store and when, if either describes it. Verify: grep for "look" in both sections.
- [ ] 3.6 Run `make check` until it passes, then commit: `perf(assertion): open the draft sheet before the store answers`.
