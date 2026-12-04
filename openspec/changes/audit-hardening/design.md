# Design

## Context

See proposal.md for the six findings. What shapes the approach:

- `cmd/vm`'s `_link_state_dir` runs before `vm_exists`, links the name to
  whatever directory was given, and leaves the link when the boot then
  dies. Delete and reset on a linked directory remove a fixed list of
  files plus `rm -rf snapshots console.lock`.
- QEMU's arguments are assembled as strings (`fw_flags`, `tpm_flags`,
  `user_flags`, `disk_flags`) and expanded unquoted, so whitespace in a
  path splits a word and a comma starts a new sub-option. A `--state-dir`
  is always reached through its link under `IDIOT_VM_DIR`, so only that
  directory and the image's own path can carry such characters.
- People read assertion and store text through two Rust leaves:
  `idiot-helper` (assertion summaries, `draft check`, `draft read`) and
  `idiot-store` (`field()` in `cmd/query.rs` and `cmd/metrics.rs`, which
  today replaces only tab, newline and CR). sh prints what they give it.
- `share/common.sh` and `cmd/init` test `[ -n "${SNAP:-}" ]` for
  "confined". snapd sets `SNAP_NAME=idiot` for the snap and for a
  parallel install (`SNAP_INSTANCE_NAME=idiot_<key>`).
- Bash's completion function appends each line of `idiot __complete` to
  `COMPREPLY` as it is; zsh and fish quote candidates themselves.

## Goals / Non-Goals

**Goals:**

- `vm delete` and `vm reset` can't remove a file idiot didn't create, and
  two VMs can't share state by accident.
- No byte from a file or the store reaches the terminal as a control
  character through a summary idiot prints.
- One place decides "confined", and one place decides what a completion
  candidate may be.

**Non-Goals:**

- Replacing an existing file with `assertion fetch -o` or `inspect image
  --extract-state`: both are specified behaviour and stay.
- Rewriting how `cmd/vm` builds QEMU's arguments (a `set --` argv
  throughout). Worth doing, but far larger than what these findings need.
- Trusting or sandboxing a `vm.conf` someone else wrote beyond checking
  its ports: `image=` with `in_place=1` writes to the file it names, as
  the user's own VM does.
- The lower-severity notes in the audit (`example --subdir` through a
  repository's link, `IDIOT_*` overrides pointing at other directories,
  the qemu pid check): not in this change.

## Decisions

### A state directory: empty, new, or already a VM's

`_link_state_dir` accepts a directory that doesn't exist, is empty, or
holds a `vm.conf`. It compares the directory's `pwd -P` with every
existing VM's and refuses a match under another name. Anything else is
refused before `mkdir` or `ln`.

*Alternative: allow a non-empty directory and track what idiot created in
a manifest.* More state to keep right, and delete would still be one
wrong line from removing a user's file. Refusing is simpler and the
directory is cheap to make.

The link is made as now, but the boot's failure path removes it when no
`vm.conf` was written (the same cleanup that removes `boot.pid`), so a
typo doesn't reserve a name.

### Delete and reset remove snapshots one by one

On a linked directory: for each `snapshots/<n>/` with a `snapshot.conf`,
remove that directory; then `rmdir snapshots`. A plain (unlinked) VM
directory is idiot's alone and keeps `rm -rf`. With the refusal above a
foreign `snapshots/` can only appear after the VM was created, which is
exactly the case the spec's scenario covers.

### Recorded ports are validated where they are read

`_pick_forwards` splits recorded `ports` on the first and last `:` only.
The pattern `--port` is checked with (and digits for `ssh_port`) moves
into one function used for both the command line and `vm.conf`, so
`8080:80,tftp=/home/u` fails the same way from either.

### Commas doubled, the VM directory refused

Every `file=` and `path=` value passed to QEMU and swtpm goes through one
`vm_qemu_value` (`sed 's/,/,,/g'`, QEMU's own escape). The image is
passed in `-drive "${disk_flags}"`, already one quoted word, so a space
in it works once commas are escaped. The strings that are expanded
unquoted (`fw_flags`, `tpm_flags`, `user_flags`, `qemu_data_flags`) only
ever hold paths under `IDIOT_VM_DIR` or the snap, so `vm boot` refuses an
`IDIOT_VM_DIR` whose resolved path has whitespace or a comma.

*Alternative: build the whole command with `set --`.* The right end
state, but it touches every flag in a 2,500-line command; refused here
(Non-Goals) and noted as a follow-up.

### Escaping in the Rust leaves, at the point of printing

A shared function in `tools/idiot-ui` (both binaries link it; no new
crate) maps each `char` that is a control character (`char::is_control`:
C0, DEL, C1) to `\xNN`, leaving tab and newline to the callers that
already handle them. `idiot-store`'s two `field()` functions call it
after their tab/newline replacement; `idiot-helper` calls it on header
values and body lines in the assertion summary and in `draft check` and
`draft read` messages. Raw paths (`--raw`, `-o`, the redacted state JSON)
don't go through it.

*Alternative: a `tr -d` filter in each sh command.* It would have to be
repeated at every `say` built from such text, drops the character
instead of showing it, and misses C1 in UTF-8. The helpers already own
the parsing, so they own the escaping; sh stays the UX.

The full-screen screens (ratatui) already render control characters as
cells, not escape sequences, so they are unaffected; a task checks that.

### One `IDIOT_CONFINED` value

`share/common.sh` sets `IDIOT_CONFINED` to `SNAP` when `SNAP_NAME` is
`idiot`, else to nothing, each time it is sourced (never inherited).
Every place that tested `SNAP` for "confined" (`idiot`, `common.sh`,
`cmd/init`, `cmd/doctor`) reads it instead, and the other snap variables
(`SNAP_COMPONENTS`, `SNAP_INSTANCE_NAME`) count only when it is set.
Inside the snap, an empty `SNAP_USER_COMMON` dies in `common.sh` before
the state directories are computed. (A variable rather than the function
first planned: there were some twenty tests, several inside strings
`cmd/init` builds.)

*Alternative: test that `IDIOT_ROOT` is under `$SNAP`.* Equivalent for
the snap, but a source checkout under `/snap/...` is not impossible and
`SNAP_NAME` is what snapd promises.

### Completion filters at the last step

`_cp_filter` (every dynamic candidate passes through it) keeps only lines
matching `^[A-Za-z0-9._/+:=,@-]+$`; help-parsed subcommands and options
already match. `assertcache_set` and `assertcache_add` apply the same
pattern before writing, as `snapcache.sh` does for snap names.

## Risks / Trade-offs

- [Someone's working `--state-dir` is a directory with other files] →
  the refusal names the directory and says to give an empty one; an
  existing VM whose link already points there keeps working (the check
  is on creating the link), and delete no longer touches their files.
- [A legitimate name with a character outside the completion set
  (a display name with a space)] → it isn't completed, but can still be
  typed; these caches hold IDs and names the store restricts to that set.
- [Escaping changes `--tsv` output a script parses] → only for fields
  that held control characters, which no well-formed store value does.
- [The helpers change, so the tools identity changes] → expected: doctor
  reports old helpers after `make install-sh`, as designed.
- [`SNAP_NAME` unset in an old snapd] → snapd has set it since 2.x for
  every snap process; the bare-host run covers the snap path.

## Migration Plan

No data migration. A VM created before this change with a shared or
non-empty `--state-dir` keeps booting; its delete and reset become
narrower. Rollback is reverting the commits.
