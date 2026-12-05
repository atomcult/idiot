# Proposal

## Why

idiot can check and build a classic image definition
(`classic-image-build`), but writing one still means copying an old
definition and editing it by hand, which is where the mistakes come from:
a series in one place and not the seed branch, the archive mirror for the
wrong architecture, a model for another architecture, a gadget that
doesn't match. idiot already has a writer for assertions that proposes
defaults, checks as you edit and offers the store's snaps; a definition
deserves the same.

## What Changes

- New command `idiot image define`: writes a new classic image definition
  (YAML) to `<name>.yaml`, `-o <file>` or stdout.
- On a terminal it opens a **definition sheet**: the whole definition on
  one screen, with defaults filled in, checked as it is edited, with
  menus for the fixed choices and for the store's snaps.
- Defaults that keep the parts of a definition consistent: the seed
  branch follows the series, the mirror follows the architecture, the
  architecture follows the model, the artifact names follow the name.
- Options give any value up front (`--model`, `--arch`, `--series`,
  `--gadget`, `--snap`, `--package`, `--set <key>=<value>`), and
  `--from <file.yaml>` starts from another definition.
- Plain mode (`--no-edit`, `IDIOT_UI=plain`, a small terminal) asks line
  by line; without a terminal it takes the options and defaults and asks
  nothing, as `idiot assertion new` does.
- What is written is checked with the rules of `idiot image check`
  before it is written; the command ends by naming `idiot image check`
  and `idiot image build`.
- `idiot-helper` gains `definition write` (records to YAML) and the
  `ui definition` screen.

It prints nothing on stdout except the definition with `-o -`, and
queues nothing in the eval file.

Not in this change: editing an existing definition in place (`idiot
image edit`). A YAML file people maintain by hand has comments, key
order and anchors, and idiot's YAML reader keeps none of them; rewriting
someone's file would lose them. `--from` covers the common case (a new
file from an old one) without that risk. Also not here: a writer for
`snapcraft.yaml`.

## Capabilities

### New Capabilities

- `image-definition-writing`: writing a classic image definition with
  `idiot image define`: options, defaults, the definition sheet, plain
  mode, and what is written.

### Modified Capabilities

None. `image-building` (check and build) is unchanged; the writer uses
its checks.

## Impact

- **Code:** new `cmd/image/define`; `cmd/image/help`; `share/imagedef.sh`
  (defaults, records for a new definition, writing); `share/complete.sh`;
  `tools/idiot-helper` (`definition write`, `ui/definition.rs`, and the
  background loader and menu moved out of `ui/draft.rs` so both sheets
  share them).
- **Dependencies:** none new. YAML is written with the crate
  `classic-image-build` added (`yaml-rust2`); the snap stages nothing
  new. The helper grows by the new screen; measured in the tasks.
- **Depends on:** `classic-image-build` (the reader, the checks,
  `share/imagedef.sh`). This change is applied after it.
- **Docs:** `README.md`, `skills/using-idiot`, `CLAUDE.md`.
- **Security:** a definition can hold a private PPA's `auth` and a
  user's `password`. The sheet never shows either value, and a file that
  holds one is written readable by the user only.
