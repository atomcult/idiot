# Proposal

## Why

Snaps now ship optional parts as components (`snap install snap+comp`).
idiot's own tools are components, and so are kernel modules and firmware
in recent kernel snaps. The store's channel map lists each revision's
components, but idiot never asks for them. So "which revision of
component X does `latest/edge` have for arm64" and "why can't I install
`snap+comp`" have no answer short of trying on a device.

## What Changes

- **`idiot store channels <snap> --components`.** It shows each channel's
  component revisions instead of the snap revisions:
  - on a terminal, one row per channel and one column per component, for
    the target architecture (or `--arch`);
  - with `--tsv`, one row per channel, architecture and component.

  Without the flag, the output is unchanged, except for one stderr hint
  naming the snap's components when it has any.
- **`idiot store check <snap> [<component>]`.** It also accepts
  `<snap>+<component>`, as snapd does. After the snap's own checks, it
  checks the component:
  - it is released with the snap revision in that channel and
    architecture;
  - the credential (or anyone) may download it;
  - the store has both assertions snapd needs to install it,
    `snap-resource-revision` and `snap-resource-pair`.

  When the component is missing, the conclusion names the channels and
  architectures that do have it, or the components the snap has.
- **`idiot store browse`:**
  - a snap's preview lists its components under the channel grid;
  - a channel row's preview lists that revision's components (type,
    revision, version and size);
  - `--tsv --components` prints one row per snap, channel, architecture
    and component.
- **idiot-store:**
  - `info --components` adds `component` lines after the `channel` lines;
  - `channel-maps` always adds them;
  - `probe --component <name>` adds the component's release, download and
    assertion checks.

**stdout:**
- Changed, but only under new flags: `store channels --components` and
  `store browse --tsv --components` print new row shapes.
- Unchanged: `store channels` and its `--tsv` five columns, `store browse
  --tsv`, `--tsv --revisions` and what Enter prints, and `store check`
  (stderr only).
- Nothing is queued in the eval file.

No new runtime dependencies: this is the existing idiot-store and sh, and
the snap stages nothing new.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store`, four requirements:
  - **Channel map:** a `--components` view and its TSV.
  - **Checking a snap's availability:** an optional component, with its
    release, download and assertion checks.
  - **Exploring a store:** components in the snap and row previews.
  - **Machine-readable exploration:** `--tsv --components` rows.

## Impact

- **sh:** `cmd/store/channels`, `cmd/store/check`, `cmd/store/browse`.
- **Rust** (`tools/idiot-store`):
  - `src/store/query.rs`: the info fields, parsing `resources`, the probe;
  - `src/store/explore.rs`: `MAP_FIELDS`;
  - `src/cmd/query.rs`: the line formats;
  - `src/main.rs`: the new `info` and `probe` options;
  - new fixtures under `src/testdata/store/`.
- **Requests:**
  - the info call asks for `resources` only when components are wanted
    (`store channels --components`, `store check` with a component);
  - `channel-maps` (browse) always asks, which makes each answer larger;
  - two assertion GETs per component check.
- **Docs:** README, `skills/using-idiot` (SKILL.md and
  `references/commands.md`) and each command's help.
- **Tests:** the offline bare-host store checks (usage and the
  `snap+comp` parsing).
