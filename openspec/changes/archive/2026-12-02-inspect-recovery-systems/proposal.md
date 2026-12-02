# Proposal

## Why

An Ubuntu Core 20+ device keeps one or more recovery systems in
ubuntu-seed (`systems/<label>`), and those decide what install, recover
and factory reset do. idiot can't show them. `inspect image` reads only
the first label's model. The `inspect state` explorer has no view of
snapd's records about the systems: `seeded-systems`, newest first, and
`default-recovery-system`. Nor does it show modeenv's
`current_recovery_systems` and `good_recovery_systems`. You can only find
them by folding open the raw Tree, or with `snap recovery` on a running
device. Remodels and `snap recovery --create` add systems, so a device can
hold several, and which one is current, default or recovery-capable is
exactly what goes wrong in the field. It was one of the gaps left when
`inspect image` was trimmed to the seed (the deferred "Model and Seed tabs").

## What Changes

- **A Systems tab in the `inspect state` explorer**, between Changes and
  Tree (keys 1–5: Snaps, Connections, Changes, Systems, Tree;
  `--view systems`). It lists one row per recovery system:
  - label;
  - `<brand-id>/<model>` and model revision;
  - seed time (blank when never seeded from);
  - flags: `current`, `default`, `recovery` (in modeenv's
    `current_recovery_systems`), `good` (in `good_recovery_systems`),
    `not seeded` (in the seed but not in `seeded-systems`), and
    `missing` (in snapd's records but no longer in the seed, when the
    seed was read).

  The detail pane adds the model's grade and timestamp, the time it was
  made default, whether a seed refresh created it, and the actions snapd
  offers for it in run mode:
  - the current system: Reinstall, Recover, Factory reset, Run normally;
  - any other: Install, Recover, Factory reset.

  Enter opens the Tree at the system's `seeded-systems` entry when it has
  one.
- **Sources.** For a disk image (raw, qcow2, or a stopped VM's disk) and
  for a running VM, `inspect state` also reads the seed's `systems/`
  labels and their model headers, and ubuntu-data's modeenv. A state file
  and stdin carry only the state. There the tab shows what the state
  records, and its top line says the seed wasn't read. `--local` reads
  `/var/lib/snapd/seed/systems` and `/var/lib/snapd/modeenv` when they
  exist. On a classic host they don't, and the tab says this isn't an
  Ubuntu Core 20+ system.
- **`--view systems --json`** prints the merged rows as a JSON array on
  stdout, for scripts. It is the one `--view` that `--json` accepts.
  `--json` alone is unchanged: it prints the redacted state, which already
  holds `seeded-systems` and `default-recovery-system`.
- **`inspect image` lists the seed's recovery systems** in a `Recovery
  systems:` section after the model. Each line has the label and the
  model with its revision. On a booted image it adds the one modeenv
  installed from (`installed from`), and the ones it can recover with
  (`recovery`). That reads nothing new: the seed and modeenv are already
  read for the summary.
- Read-only throughout: nothing reboots into, creates or removes a
  system.
- **stdout:** new only for `inspect state --view systems --json`. The
  eval file: nothing.
- **Dependencies:** none new. The seed is read with the mtools and
  debugfs an image already needs, and a running VM over the ssh it
  already uses, with no extra sudo. The snap stages nothing new.

## Capabilities

### New Capabilities

None.

### Modified Capabilities
- `inspect`:
  - "Image summary" gains the `Recovery systems:` section.
  - "Reading snapd's state" also reads the seed's systems and modeenv for
    an image, a stopped or running VM and `--local`.
  - "Exploring snapd's state" gains the Systems view, its keys and
    `--view systems`.
  - "Exporting the redacted state" allows `--view systems` with `--json`,
    printing the systems.

## Impact

- **share/image.sh:**
  - `image_load` also records `systems.tsv` (label, brand-id, model,
    revision, grade, timestamp per `systems/<label>`, from each model's
    headers) and `modeenv` (ubuntu-data's modeenv, when readable).
  - `label` and `model` stay the first system's, for the summary.
- **cmd/inspect/state:**
  - Each source also writes the systems file. For an image it comes from
    `image_load`. For a running VM, one more ssh call lists the seed's
    labels, the headers of their models and the modeenv. For `--local`,
    the same read on this machine.
  - The file is passed to the helper as `--systems <file>`.
  - `--view systems` with `--json` is accepted.
- **cmd/inspect/image:** the `Recovery systems:` section.
- **tools/idiot-helper:**
  - `snapd_state/views.rs`: `list_systems` and `show_system`, merging the
    state with the systems file.
  - `snapd-state --list systems` and `--show systems <label>`.
  - `--json-systems`, which prints the merged rows as JSON.
  - `ui/state.rs`: the Systems tab (key 4; Tree moves to 5).
  - Fixtures in `testdata/` with `seeded-systems`,
    `default-recovery-system` and a systems file.
- **Docs:** README, `skills/using-idiot` (SKILL.md, references/commands.md),
  `inspect state` and `inspect image` help.
- **Tests:**
  - helper unit tests on the fixtures;
  - bare-host `inspect`: the synthetic image gains a second, unseeded
    label and `seeded-systems` in its state;
  - bare-host's booted VM can't cover it. It boots with a TPM, so its
    ubuntu-data is encrypted and can't be read from the disk, and its
    console-conf guest has no ssh user. Real snapd records get a manual
    check instead, on a VM with a Launchpad user (`idiot inspect state
    --name <vm> --view systems`).
