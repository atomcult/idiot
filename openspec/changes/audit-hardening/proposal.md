# Proposal

## Why

The December security audit fixed what was clearly a bug (commit 330f9fb)
and left six findings that change what a command accepts or prints, so they
need deciding rather than patching. The worst of them lets `idiot vm
delete` or `reset` remove a user's own files, or another VM's state,
through a `--state-dir` idiot never checked.

## What Changes

- **A `--state-dir` belongs to one VM, and is idiot's.** `idiot vm boot
  --state-dir <dir>` refuses a directory another VM already uses, and a
  directory that holds files but no VM. The name isn't kept when that boot
  fails before the VM exists. `vm delete` and `vm reset` remove a
  snapshot's directory only when it is a snapshot (it has a
  `snapshot.conf`), never a `snapshots/` of the user's. A state
  directory's recorded ports are checked again when read. **BREAKING**
  for anyone who passed a non-empty directory of their own as
  `--state-dir`: it is now refused.
- **Text from files and the store can't drive the terminal.** Control
  characters in assertion headers, draft problems and store text (snap
  summaries, display names, publisher names) are printed in a visible
  escaped form (`\x1b`), so an untrusted `.assert` can't repaint the
  `signature:` line of `idiot assertion show`. Byte-exact outputs
  (`assertion fetch --raw` and `-o`, `inspect state -o`) are unchanged.
- **`idiot assertion fetch -o <dir>` fails** instead of dropping a hidden
  file into the directory and reporting success. Replacing an existing
  file stays as specified (as does `inspect image --extract-state`): both
  are documented behaviour, and are left alone.
- **Confined means inside the idiot snap.** A source install run from a
  shell that inherited another snap's `SNAP` (a terminal started by a
  classic snap) keeps its own state directory and integration, instead of
  writing credentials under the other snap's directory. Inside the idiot
  snap, an empty `SNAP_USER_COMMON` is an error, not `/auth`.
- **Completion offers only plain words.** `idiot __complete` drops a
  candidate with a character a shell would act on, and the assertion
  cache records only names that are names, so bash (which inserts
  candidates unquoted) can't be handed `x;cmd` from a store answer or a
  planted cache file.
- **Paths with commas or spaces boot.** A comma in an image path is
  escaped for QEMU instead of becoming a drive option, and a state
  location whose path QEMU's option strings can't carry (whitespace or a
  comma in `IDIOT_VM_DIR`) is refused before anything is started, naming
  it.

stdout: `idiot assertion show`, `assertion fetch` (the summary form),
`assertion check`, `store search`, `store list`, `store members` and
their `--tsv` forms print a control character as its escaped form where
they printed it raw; nothing else on stdout changes. `idiot __complete`
may print fewer lines. Nothing changes in what is queued in the eval
file. No new runtime dependency; the snap stages nothing new.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `vm`: a state directory belongs to one VM and holds only idiot's files;
  paths QEMU's options can't carry.
- `inspect`: control characters in an assertion's text are shown escaped.
- `store`: control characters in store text are shown escaped; `assertion
  fetch -o` refuses a directory.
- `shell-integration`: confinement is decided by the idiot snap's own
  name, not by `SNAP` being set.
- `shell-completion`: candidates are plain words; the assertion cache
  records only names.

## Impact

- `cmd/vm` (`_link_state_dir`, delete, reset, `_pick_forwards`, the QEMU
  option strings), `share/vm.sh`, `share/vm-firmware.sh`.
- `tools/idiot-helper` (assertion summary, `draft check` and `draft read`
  messages) and `tools/idiot-store` (`field()` in `cmd/query.rs` and
  `cmd/metrics.rs`): a rebuild of the helpers, so a new tools identity.
- `share/common.sh` and `cmd/init` (the confined test), `cmd/doctor` where
  it reports the install kind.
- `share/complete.sh` (`_cp_filter`), `share/assertcache.sh`.
- `cmd/assertion/fetch`.
- Tests: `tests/unit/` (state directory, confinement, completion, escapes
  through the built helpers), `tests/bare-host.d/vm` and `assertion-writer`;
  `skills/using-idiot` and the README where they describe `--state-dir`.
