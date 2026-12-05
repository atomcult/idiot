# Design

## Context

See proposal.md for why. What shapes the approach:

- `cmd/image/build` today runs `ubuntu-image snap` as the user, in a
  private directory beside the output, with the credential in the
  child's environment only. That stays as it is.
- `ubuntu-image classic` builds a root filesystem with `debootstrap`,
  `chroot`, `mount` and `losetup`, so it needs root. It has no rootless
  mode. Lauren decided that idiot calls `sudo` itself (explore session,
  2026-12-04).
- idiot already calls `sudo` in two places: `idiot run --sudo` and
  `idiot inspect state --local` (`sudo cat` of one file). Neither runs a
  build or removes files as root.
- A definition is YAML. idiot has no YAML reader: sh can't parse it
  safely, and there is no python3 on the host.
- `ubuntu-image` builds a `git` gadget by running `make` in the clone,
  as root, with its whole environment passed on. So a git gadget's
  Makefile sees `UBUNTU_STORE_AUTH`.

## Goals / Non-Goals

**Goals:**

- One command for both kinds of build; the Core path's behaviour and
  code path untouched.
- Root is used for exactly three things: the build, handing the
  artifacts back, and removing the work directory.
- The user sees what will run as root before it does.

**Non-Goals:**

- Reproducing `ubuntu-image`'s schema exactly. idiot checks what it
  needs to be useful early; `ubuntu-image` stays the final judge.
- A rootless classic build.
- Reading or booting the result (later changes).
- Resuming a partial build (`ubuntu-image -r`).

## Decisions

### 1. Tell a definition from a model by content

`image build` already reads the file to refuse a JSON draft. The order
becomes: starts with `{` → draft (refused); `idiot-helper draft read`
succeeds → an assertion, handled as today; otherwise `idiot-helper
definition read` → a definition; otherwise neither.

A definition is recognised by being a YAML mapping with a top-level
`class` or `rootfs` key, so a stray YAML file gets "neither a signed
model nor an image definition", not a list of missing keys.

*Alternative:* choose by suffix (`.yaml`). Rejected: `.model` isn't
required for models today either, and content can't be wrong.

### 2. YAML is read by `idiot-helper`

New subcommand `idiot-helper definition read <file>`, printing
tab-separated lines as `draft read` does (`h<TAB>key<TAB>value` for
scalars, one line per list entry with a dotted path such as
`customization.manual.execute.0.path`), and `idiot-helper definition
check <file>` for the structural rules. sh keeps the flow, the path and
model cross-checks, and all messages' wording stays reviewable in one
place (`share/imagedef.sh`).

Why Rust and not sh: YAML has quoting, anchors, block scalars and flow
syntax; a sed/awk reader would be wrong on real files, and here a wrong
read decides what the user is told runs as root.

The crate is `yaml-rust2` 0.13 (MIT OR Apache-2.0, both compatible with
GPL-3.0-or-later; pure Rust; built without its `encoding` feature, so it
reads UTF-8 only and pulls in two small crates, `hashlink` and
`arraydeque`). `serde_yaml` is unmaintained, so not that one. `saphyr`
0.4 (same licence, same authors' newer API) links to the same size in a
probe program: 452,624 bytes for `yaml-rust2` against 457,672 for
`saphyr`, over a 308,768-byte program without either. `yaml-rust2` has
the smaller dependency tree and the simpler value type. The release
`idiot-helper` grows from 1,781,528 to 1,928,856 bytes (+147,328, 8%).
The helper already works with untyped JSON values, so no derive support
is needed.

A record's value is the definition's own text (a path must stay a path),
with a tab or line break moved to a JSON string so one record is one
line. The problems `definition check` prints have control characters
escaped already; sh passes anything else it shows from a definition
through `show_controls`, so nothing from the file reaches the terminal
raw.

A definition can hold secrets of its own: a private PPA's `auth`
(`user:password`) and an `add-user` `password`. idiot never prints
either; the root list names a PPA by `name` only.

### 3. idiot's own structural check, not `ubuntu-image`'s

`image check` must work without `ubuntu-image` installed and without
root, and whether `ubuntu-image classic --thru parse_image_definition`
runs unprivileged is unverified. So the helper checks a short, stable
set of rules (required keys, the three enums, the rootfs one-of, the
gadget rule for disk artifacts). Unknown keys are warnings, so a newer
`ubuntu-image` never makes idiot refuse a valid file.

*Alternative:* embed `ubuntu-image`'s JSON schema. Rejected: it couples
idiot to one `ubuntu-image` version and needs a schema validator crate.

### 4. The sudo calls

```
sudo --preserve-env=UBUNTU_STORE_AUTH,UBUNTU_STORE_ID -- true      (1)
sudo --preserve-env=UBUNTU_STORE_AUTH,UBUNTU_STORE_ID -- \
     /snap/bin/ubuntu-image classic -O <tmp>/out -w <tmp>/work <def>  (2)
sudo -- chown -h <uid>:<gid> <tmp>/out/<artifact>...               (3)
sudo -- rm -rf --one-file-system -- <tmp>                          (4)
```

- (1) is a pre-flight. It is where the password is asked, and it
  separates "sudo won't keep the variables" (sudoers without `SETENV`)
  from "the build failed". Only a variable that is set is named in
  `--preserve-env`.
- `--preserve-env=<list>` carries names, never values, so the
  credential is in no argv. With `--cred`, the variable is set in a
  subshell around (1) and (2), as the Core path does around
  `ubuntu-image`.
- `ubuntu-image` is called by absolute path (`path_program
  ubuntu-image`), so sudo's `secure_path` can't pick another one.
- Without a terminal, (1) is `sudo -n`; a failure there is the "needs a
  terminal" refusal.
- (3) and (4) use the ticket from (1). If it has expired after a long
  build, sudo asks again on the terminal; without one, `sudo -n` fails
  and idiot names what it left.

*Alternative:* one `sudo sh -c '…'` doing build, chown and rm. Rejected:
it puts a shell script as root between idiot and the tools, and the
quoting of paths into it is a new place to get wrong.

*Alternative:* re-run idiot itself under sudo. Rejected: all of idiot's
state handling would then run as root with root's `HOME`.

### 5. Removing a directory as root, safely

This is the riskiest step: `ubuntu-image` bind-mounts `/dev`, `/proc`
and `/sys` into the chroot, and a killed build can leave them mounted.
`rm -rf` as root over a live `/dev` bind mount would delete the host's
device nodes.

- Before (4), read `/proc/self/mountinfo` for any mount point at or
  below `<tmp>` (compared on resolved paths, with the octal escapes
  mountinfo uses decoded). Any hit: remove nothing, print the directory
  and the mount points, exit non-zero.
- `--one-file-system` is the second guard, for a mount that appears
  between the check and the removal.
- `<tmp>` is a `mktemp -d` directory idiot created itself as the user,
  with a fixed `.idiot-image.` prefix; (4) is refused unless the path is
  absolute, has that prefix, and is a directory the user owns. The
  variable is expanded with `"${tmp:?}"` as elsewhere.
- idiot does not try to unmount anything. Unmounting someone else's
  half-built chroot as root is a judgement call the user makes.

### 6. Handing the artifacts back

`<tmp>/out` is created by the user, so root's files in it can be
renamed out by the user, but they'd stay root-owned. (3) changes owner
and group of each expected artifact, by name from the definition, with
`-h` (never following a link) and only for regular files. Then the
user-side `mv` puts them in the current directory. An artifact the
definition names but `ubuntu-image` didn't write is an error; a file
`ubuntu-image` wrote that the definition doesn't name is left in `<tmp>`
and removed with it.

### 7. Artifacts go to the current directory, and `-o` is refused

A definition names several files of several kinds, so one `-o <file>`
doesn't fit, and reusing `-o` to mean a directory here and a file for a
model would be a trap. The names come from the definition; the place is
the current directory. An output-directory option can be added later
without changing this.

`ubuntu-image` limits the work directory's absolute path to 80
characters. `<cwd>/.idiot-image.XXXXXX/work` is measured before
anything runs; too long is a refusal that names the limit, not a
confusing failure minutes in.

### 8. What the root list holds, and where the code lives

`share/imagedef.sh` holds: reading a definition (through the helper),
the cross-checks (paths, model), and `imagedef_root_list`, used by both
`image check` and `image build` so the two can't drift. The list is
built from the helper's output only, never by grepping the YAML.

The confirmation uses the same wording pattern as `idiot vm reset
--yes`: asks on a terminal, default no; `--yes` skips; no terminal and
no `--yes` is a refusal.

### 9. Testing without root

Unit and bare-host checks put stub `sudo` and `ubuntu-image` programs
first on PATH (as `tests/bare-host.d/image` already does for
`ubuntu-image`). The stub `sudo` records its argv and the names of the
variables it was asked to keep, then runs the rest as the user. That
covers: no credential in any argv, only the two variables kept, no
`sudo` on the Core path, the refusals, the mount guard (with a fake
mountinfo file the function takes as an argument), and clean-up.

A real build needs root and the network; it is a manual task Lauren
runs, and its findings are recorded in this file.

## Risks / Trade-offs

- [A definition from someone else runs their code as root] → The list
  and the confirmation before sudo; `image check` shows the same list
  without building. idiot can't make the definition safe, only visible.
- [A git gadget's `make` sees the store credential] → Named in the list
  ("its build runs as root and sees the store credential"). idiot can't
  withhold the variable from one step of `ubuntu-image`.
- [The sudo ticket expires during a long build] → (3) and (4) ask again
  on the terminal; without one, idiot names the root-owned directory it
  left. Nothing is lost: the artifacts are still in it.
- [idiot's check passes a file `ubuntu-image` rejects, or the reverse] →
  Unknown keys only warn; `ubuntu-image`'s own error is shown in full
  when it fails.
- [The YAML crate grows the helper] → Measured in task 1.1 against the
  size budget; `opt-level = "s"` is already set.
- [`--one-file-system` is GNU `rm`] → GNU coreutils has it; newer Ubuntu
  releases ship uutils' `rm`, which is unchecked. Task 4.2 verifies it on
  this machine and on core26; if it is missing there, the mount check
  becomes the only guard and the removal is refused on any doubt.

## Open Questions

These don't change the specs or the tasks; each is answered by the real
build in the last task group and recorded here:

- Does `ubuntu-image classic` use `UBUNTU_STORE_AUTH` / `UBUNTU_STORE_ID`
  for `extra-snaps` and a model's snaps? (snapd's image code reads them;
  not confirmed for the classic path.) If it doesn't, the warning text
  for a brand-store model changes, nothing else.
- Does a definition for another architecture build on amd64? If not, a
  later change adds a refusal.
