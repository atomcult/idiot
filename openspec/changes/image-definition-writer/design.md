# Design

## Context

See proposal.md for why. What shapes the approach:

- `classic-image-build` gave idiot a reader (`idiot-helper definition
  read`: a definition as `h`/`x` records with dotted paths), the
  structural rules (`definition check`), and `share/imagedef.sh` (the
  file and model cross-checks). The writer builds on all three and adds
  no second set of rules.
- The assertion writer is the pattern: sh owns the flow (options,
  defaults, the store, writing the file); the sheet is a leaf screen in
  `idiot-helper` (`ui draft`), started with a draft and returning the
  edited draft and a result file.
- `ui/draft.rs` is 4,550 lines and assertion-shaped throughout: flat
  headers, one snaps table, snapd's rules, model essentials, system-user
  times. About 90 places name an assertion type.
- A definition is nested: four sub-mappings and several lists of
  different shapes. Parts of it are free-form (`customization.manual`,
  cloud-init text).
- `yaml-rust2` reads into a value tree that keeps key order but not
  comments or anchors, and it has an emitter.

## Goals / Non-Goals

**Goals:**

- A new definition that is consistent by construction and passes
  `idiot image check`.
- The same feel as the assertion sheet: one screen, live marks, menus,
  `e`, `w`, Escape.
- No rule written twice: the sheet and the final check use the code
  `image check` uses.

**Non-Goals:**

- Editing an existing definition in place (see proposal.md).
- Rows for every key. Free-form parts are carried and edited with `e`.
- Verifying that a board's gadget and kernel still build for a series:
  the board list is a proposal, and says so.
- Fetching anything while writing, other than the store's snap lists the
  user opens a menu for.

## Decisions

### 0. The command is `image define`, not `image new`

Under `idiot assertion` the group names the thing written, so `assertion
new` is exact. Under `idiot image` the group names the image, and
`image new` would read as "make a new image", which is `image build`.
`define` says what comes out, an image definition, at the cost of not
matching `assertion new` (Lauren's decision, 2026-12-05).

### 1. A new screen, not a mode of the draft sheet

`ui definition` is its own file, `ui/definition.rs`. It shares the
widgets (`idiot-ui`: `FilterList`, `Input`, `Chrome`, `help`,
`too_small`) and two pieces now private to `ui/draft.rs` that are moved
to a shared module first, unchanged: `Load` (a shell command run in the
background, polled) and `Menu` (a filtered list of choices with a
purpose).

*Alternative:* teach `ui/draft.rs` a sixth type. Rejected: its data
model is `headers + snaps`, its rules are snapd's, and nearly every
function branches on the assertion type. A definition would add a
nested model and a second rule set to a file that is already the
largest in the tree.

*Alternative:* a generic "sheet over any records" engine for both.
Rejected for now: one more user doesn't justify rewriting a 4,550-line
screen that works. If a third sheet appears, the two will show what is
actually common.

### 2. The sheet's model is the YAML value tree

The sheet holds the definition as the parser's own tree and edits it by
path. That gives, for free: key order kept, parts the sheet doesn't show
carried untouched, and one emitter for `w`, `e` and `-o -`. A fixed
table describes the rows (path, label, section, kind: text, menu,
follows-what), so adding a row is a table entry.

The values that follow others (spec: "Defaults that agree with each
other") are a small list of `(follower, source, rule)` plus a set of
paths the user has set. A follower not in the set is recomputed after
each change. The set starts from `--set` and the other options, and
from every key present in a `--from` file.

### 3. sh builds the starting definition; the helper writes YAML

`share/imagedef.sh` gains `imagedef_define_records`: it turns options and
defaults into records (`h<TAB>path<TAB>value`), the same form `definition
read` prints. `idiot-helper definition write` turns records into YAML
(top-level keys in the spec's order, block style, empty values left
out), reading an optional base definition to merge over (`--from`: its
tree, with the records applied on top). So:

```
options + defaults --(sh)--> records --(definition write)--> draft.yaml
draft.yaml --(ui definition)--> edited YAML + result file
edited YAML --(imagedef_check, as image check)--> the output file
```

Without a terminal the middle step is skipped. Plain mode asks its few
questions in sh and adds their answers to the records.

Why records and not YAML written by sh: sh can't quote YAML safely (a
name with a colon, a channel that looks like a number).

### 4. The final check runs on the file where it will live

`imagedef_check` resolves relative paths against the definition's
directory. The draft is therefore written as a temporary file *in the
output directory* (`.<name>.yaml.XXXXXX`, 0600), checked there, and
renamed onto the output name on success, or removed. With `-o -` it is
a temporary file in the current directory, printed and removed.

When the check finds errors after `w`, sh reopens the sheet with them in
`--problems` (the assertion sheet's mechanism), so a missing gadget
directory is marked on its row, not printed after the screen has gone.

### 5. Boards are data

`share/imagedefs/boards`, tab-separated: `name`, architectures (comma
list), gadget URL, gadget type, gadget branch, kernel. Two to start,
taken from `ubuntu-image`'s own examples: `pc` (amd64, `pc-gadget`,
branch `classic`, `linux-image-generic`) and `raspi` (arm64 and armhf,
`pi-gadget`, branch `classic`, `linux-image-raspi`). The sheet's board
menu and the `--board` refusal both read this file.

These are proposals. Whether a gadget branch builds for a given series
is only known by building; the sheet says "check against the board's
documentation" on the row, and the README says the same.

### 6. Series

A fixed list in `share/imagedef.sh`: the LTS series `jammy`, `noble`,
`resolute`, newest first, with the `core22`/`core24`/`core26` mapping
for a model's base. The menu accepts a typed series, so an interim
release or a newer LTS than idiot knows is never refused: `ubuntu-image`
is the judge of what exists.

### 7. `--from` and relative paths

`--from old/kiosk.yaml -o desk.yaml` reads the old tree and rewrites the
paths the checker knows about (`model-assertion`, a `directory` or
`prebuilt` gadget's `url`, a `file://` tarball, `copy-file` sources) so
they name the same files from the new directory: relative to it when the
target is in or below it, else absolute. Paths idiot doesn't know to be
paths (inside a cloud-init text, an `execute` path, which is inside the
image) are left alone.

### 8. Secrets

`customization.extra-ppas.N.auth` and
`customization.manual.add-user.N.password` are the two secret paths.
The row table marks them: the sheet renders `(set)`, never the value;
`definition read` is never echoed for them; the YAML the editor opens
does contain them (the user's own file, in their own editor, in a 0600
temporary file). A written definition holding either is created 0600.
A `password` with `password-type: hash` is a hash, not a password, but
is treated the same: a crackable hash is not something to show.

### 9. Why this stays in `idiot-helper`

A full-screen UI can't be POSIX sh, and the project already settled
that such screens are leaf programs in `idiot-helper` (ratatui on
`/dev/tty`), with sh owning the flow. The screen makes no network calls
and sees no store credential: the snap lists come from shell commands sh
gives it (`--snaps-cmd`, `--channels-cmd`), as for the draft sheet.

## Risks / Trade-offs

- [The board list goes stale] → It is data, two entries, marked as a
  proposal; a wrong one costs a failed build, not a wrong image.
- [Moving `Load` and `Menu` out of `ui/draft.rs` breaks the assertion
  sheet] → The move is its own task with no behaviour change, verified
  by the draft sheet's existing tests before anything uses the shared
  module.
- [`e` loses comments the user typed in the editor] → Only within one
  run: the sheet re-emits the YAML. The written file is new, and the
  help says comments belong in the file after it is written.
- [A definition from `--from` has shapes the row table doesn't expect
  (a scalar where a list is)] → The structural check marks it; the row
  shows the problem and `e` fixes it; the tree is never "repaired"
  silently.
- [The helper grows] → Measured in the tasks; the screen reuses the
  widgets and the YAML crate already linked.
- [The interactive screen is the least testable part] → The model,
  followers, row table and emit are unit-tested without a terminal
  (`idiot-ui`'s `test-util` renders a screen to a buffer, as the draft
  sheet's tests do); bare-host drives it once through `script`.

## Measured

The release `idiot-helper` (amd64, this workspace's profile) before and
after the definition sheet (2026-12-05): 1,965,688 bytes at `955aeb4`,
2,087,960 bytes with `ui/definition.rs`: 122 KB more (6.2%). No new
crate.

## Open Questions

- Should `w` offer to build straight away (as the draft sheet's `s`
  signs)? It would chain into a sudo prompt. Left out; adding a key
  later changes no requirement here.

Verified 2026-12-05 on the amd64 snap (`40e0a57`): `make bare-host` 841 passed, 0 failed, with four `image define` checks (no terminal, `image check` on the result, no board without `--gadget`, the sheet through `script`). Not yet verified: a real `idiot image build` of a definition `image define` wrote, for either board (`pc`, `raspi`); that build needs root and is Lauren's to run.
