# Design

## Context

See proposal.md for why. Today:
- **`cmd/inspect/state`** reads one source into a redacted `state.json`.
  - An image goes through `image_load` (which also reads the seed and
    modeenv), then the work directory is removed.
  - A qcow2 file or stopped VM is converted to raw first.
  - A running VM is read with `sudo -n cat` over ssh; `--local` with sudo.
  - The result goes to `idiot-helper ui state <file> --view <v> --source
    <label> --redacted <n>`.
  - `--json` and `-o` print or save the redacted state, and either one
    with `--view` fails.
- **`share/image.sh`:**
  - `image_read_model` records the first label under `systems/` and its
    model.
  - `image_read_data` reads `mode=` from
    `system-data/var/lib/snapd/modeenv` with debugfs, and dumps
    `state.json`.
  - Nothing keeps the other labels or the rest of modeenv.
- **`tools/idiot-helper`:**
  - `snapd_state/views.rs` builds each view's `<key>\t<display>` rows
    and previews.
  - `snapd_state.rs` exposes them as `snapd-state --list <view>` and
    `--show`.
  - `ui/state.rs` is the explorer, with tabs Snaps, Connections, Changes
    and Tree on keys 1–4.
- **snapd's records**, from `overlord/devicestate`, `boot/modeenv.go`
  and `client/systems.go`:
  - `data.seeded-systems`: a list, prepended at each seeding. Each entry
    has `system`, `model`, `brand-id`, `revision`, `timestamp`,
    `seed-time`, and `seed-refresh` when set. Element 0 is the current
    system in run mode.
  - `data.default-recovery-system`: `system`, `model`, `brand-id`,
    `revision`, `timestamp`, `time-made-default`. Set by remodel and by
    `snap recovery --create --default`.
  - `data.tried-systems`: transient, during a try. Not shown.
  - modeenv: `key=value` lines, with lists comma-separated. The keys used
    here are `mode`, `recovery_system`, `current_recovery_systems` and
    `good_recovery_systems`.
  - `/v2/systems` lists the seed's `systems/*`. It marks the current one
    and the default, and gives each one's actions:
    - default: install, recover, factory-reset;
    - current: install ("Reinstall"), recover, factory-reset, run;
    - in recover mode, the current one has no recover action.
- None of these member names match the redaction rules, so redaction
  keeps them. `brand-id` and labels are kept by design, and
  `model_sign_key_id` is not a `-key`/`_key` suffix.

## Goals / Non-Goals

**Goals:**
- See every recovery system and which one is current, default and
  recovery-capable, from any source `inspect state` reads, offline.
- The same rows for scripts as for the explorer.
- No new tools, no new sudo, nothing that changes the device.

**Non-Goals:**
- Acting on systems: no reboot into a mode, create, remove or set
  default. That stays with `snap recovery` and `snap reboot` on the
  device.
- Calling snapd's `/v2/systems` on a running VM or this machine. Its
  answer is the same merge, but needs snapd up and a socket, and wouldn't
  work offline on an image or a stopped VM.
- Showing a system's seed snaps per label. `inspect image` lists the
  first system's seeded snaps, and per-label seeds belong to a later Seed
  view.
- `inspect diff` comparing systems.

## Decisions

### Merge in the helper, from a small systems file sh writes
sh already holds every source and the tools to read it (mtools, debugfs,
ssh). Each source writes one plain file, `systems`:
- `seed <label>\t<brand-id>\t<model>\t<revision>\t<grade>\t<timestamp>`
  per `systems/<label>`, from the model's headers (up to the first blank
  line, with the same awk `image_read_model` uses);
- `modeenv <key>\t<value>` for the four modeenv keys;
- a first line `source seed|state-only` saying whether a seed was looked
  for.

`ui state` and `snapd-state` take `--systems <file>`. The helper joins
the file with `seeded-systems` and `default-recovery-system` from the
redacted state into rows. Without `--systems`, it treats the source as
state-only.

This keeps the parsing of untrusted JSON in Rust, which already does it.
The flag and order rules live in one place for the explorer and `--json`,
and get unit tests on fixtures. sh only lists directories and copies
header lines.

*Alternative:* inject the seed facts into the redacted state as a
synthetic `data` member. That would make `--json` and `-o` output
something snapd never wrote, and the Tree would show it as if it were
state.

*Alternative:* the helper reads the image itself. It has no partition or
FAT code, and adding it would duplicate `image.sh`.

### Systems is key 4, Tree moves to 5
The Tree is the raw catch-all and stays last; the curated views come
first. The help, `?` screen and README move with it. This changes muscle
memory for `4`. It is a new explorer (v0.8.0), so few people have it
yet, and the tab bar shows the numbers.

*Alternative:* Systems as 5. Smaller change, but then a raw view would
sit between curated ones.

### `--view systems --json` prints rows, `--json` stays the state
`--json` is the redacted state that `jq` users already pipe (`jq
.data.snaps`), so it can't change shape. Scripts asking "which system is
current" need the merge, which is only possible with the seed. Reusing
`--view` to pick the view keeps one flag vocabulary. Other views with
`--json` still fail: their raw data is already in the state. `-o` with
`--view` still fails.

The array element uses snapd's names where they exist (`brand-id`,
`seed-time`) and booleans for the flags. `in-seed` is null when the seed
wasn't read, so a script can tell "not in the seed" from "didn't look".
`actions` uses snapd's mode names.

### Running VM: one ssh call, no sudo
The seed and modeenv are world-readable on Core: `/var/lib/snapd/seed`
(ubuntu-seed, bind-mounted) and `/var/lib/snapd/modeenv`. One more
`_guest sh -c '…'` prints the `systems` file's lines directly, so the
host gets text, not files. It lists `systems/*`, prints each model's
header block, and greps the four modeenv keys. A failure there (an old
UC16/18 guest without `systems/`) gives `source seed` with no `seed`
lines, which is `(none)` in the view, not an error.

### `--local`
On classic there is no `/var/lib/snapd/seed/systems` and no modeenv, so
the file has only the source line. An empty merged list then shows
`(none)` and "not an Ubuntu Core 20+ system". Run on a Core device, it
reads both without sudo.

### Actions are derived, and say so
`/v2/systems`' actions depend only on whether the system is current and
on the mode. The helper copies snapd's three tables
(`defaultSystemActions`, `currentSystemActions`,
`recoverSystemActions`) and picks from them by the modeenv mode, run
when unknown. The detail labels them "snapd offers (run mode)" so
nobody takes them for a live answer from snapd.

### `inspect image` lists systems without new reads
`image_read_model` already lists `systems/`, and `image_read_data`
already opens modeenv. They now keep `systems.tsv` and the four modeenv
values, and `cmd/inspect/image` prints `Recovery systems:` after the
model. On an encrypted image, modeenv is unreadable and the marks are
left off.

## Risks / Trade-offs

- **Stale snapd tables.** snapd could add an action. Mitigation: the
  detail says the actions are derived, and the tables are one constant
  in `views.rs` with a comment naming the snapd file.
- **Big seeds.** A seed with many labels means one `mcopy` per model.
  Labels are few in practice (one per remodel or created system).
- **Key 4 moves the Tree.** Documented in help, `?`, the README and the
  skill.
- **Coverage on real snapd.** bare-host's booted VM has a TPM, so its
  ubuntu-data is encrypted and can't be read from the disk, and it has no
  ssh user. The real records get a manual check on a VM with a Launchpad
  user, and the fixtures follow snapd's structs field for field.
