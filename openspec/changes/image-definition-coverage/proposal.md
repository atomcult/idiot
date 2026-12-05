# Proposal

## Why

An audit of `idiot image define` against ubuntu-image's definition schema
(`internal/imagedefinition/image_definition.go`, checkout `4842e19`) found
that it does not support every key-value pair. A rewrite changes values
(`permissions: 0755` comes back as `755`, `dump: yes` as `dump: "yes"`),
`--set` writes four boolean and integer keys as strings ubuntu-image won't
decode, and about a third of the keys — all of `fstab`, `manual`,
`installer` and `cloud-init`, and single keys such as an artifact's
`volume` — can only be reached by editing the YAML in `$EDITOR`.

## What Changes

- Every key of the schema has a known type (string, integer, octal mode,
  boolean, list of words, document). `--set`, the sheet and a rewrite all
  write a key with that type, and refuse a value that doesn't fit it.
- A value the user didn't change is written back as it was read: an octal
  mode stays octal, a quoted ID keeps its leading zeros, a `yes`/`no`
  boolean stays a boolean.
- `--set` refuses a key the schema doesn't have (today any made-up field
  of a list entry is accepted), and takes a multi-line value from a file
  (`--set key=@file`).
- The sheet gets a row for every key: the missing single keys, and every
  list (`fstab`, the six `manual` lists, `installer`, PPAs, snaps,
  artifacts) with `a` to add an entry, `d` to remove it and Enter to edit
  each of its fields. The "Edited with e" section stays only for keys the
  schema doesn't have.
- `--from` keeps what the base had: its artifact names unless a name is
  given, and no kernel it didn't ask for.
- `image check` (and so `image define`) checks what ubuntu-image itself
  enforces: the remaining enums, required fields of list entries, types,
  and the cross-key rules (a private PPA needs a fingerprint, absolute
  paths in `manual`).
- The schema is checked against ubuntu-image's current `main`, and the two
  keys idiot knows that the audited checkout lacks (`artifacts.manifest-v2`,
  `rootfs.seed.pocket`) are confirmed or dropped.

Nothing changes in what any command writes to stdout or queues in the eval
file. No new runtime dependency: nothing new for the snap to stage.

## Capabilities

### New Capabilities

### Modified Capabilities
- `image-definition-writing`: requirements added for key types, values
  kept as read, a row for every key, list entries in the sheet, and
  `--from` keeping the base's values. (The capability is introduced by the
  change `image-definition-writer`, not yet archived; this change only
  adds requirements to it.)
- `image-building`: a requirement added for the checks `image check` owes
  ubuntu-image's own rules.

## Impact

- `tools/idiot-helper/src/definition.rs` (schema table, typed write,
  values kept as read, checks), `tools/idiot-helper/src/ui/definition.rs`
  (rows, entry editing), `tools/idiot-helper/src/ui/sheet.rs` if entry
  editing is shared with the draft sheet.
- `share/imagedef.sh` (`imagedef_is_scalar` gives way to the helper's
  schema; `imagedef_define_records` for `--from`), `cmd/image/define`
  (`--set key=@file`, help).
- `tests/unit/image-define.sh`, `tests/bare-host.d/image`, README, the
  using-idiot skill.
- The helper grows; the size is measured and recorded as before.
