# Proposal

## Why

`idiot assertion new model` takes about five seconds before anything
shows. Before the draft sheet opens, the writer makes one store call at a
time:
- `whoami`, for the account behind the credential, even when
  `idiot auth status` has already cached it;
- one `info` call for each proposed snap.

Timed anonymously here, the `info` calls took 0.96 s for snapd, 0.70 s
for core24, 0.82 s for pc and 1.63 s for pc-kernel. Each one starts a new
process with a new TLS connection. Running them in parallel is worse: four
at once drew `429 Too Many Requests` and took 7.4 s.

The sheet already copes with snaps that are filled in later. It shows
them as pending, its `…` marks don't block `w`, and the lookups run when
writing. So the wait before the sheet opens can go. The lookups can run
while the user edits.

## What Changes

- **The sheet opens before any snap lookup.**
  - The proposed snaps (the essentials, console-conf, and those given
    with `--snap`) go into the sheet as pending rows.
  - A background job looks them all up, one after another on one
    connection, while the sheet is open.
  - Writing waits for that job, which is usually done by then, and uses
    its answers.
  - Problems the store finds are marked when writing, as they are
    already for snaps added in the sheet. A proposed gadget or kernel
    with no revision for the architecture reopens the sheet with the row
    marked. A proposed console-conf with no revision is left out with a
    note.
- **Channel menus use the answers already looked up.** Enter on a
  prefetched snap's channel opens at once, instead of asking the store
  again.
- **The account ID comes from the whoami cache,** when the credential is
  a saved one that has a cached whoami and hasn't expired. Otherwise it
  is asked for live, as now.
- **One `idiot-store` process for several snaps:**
  - `idiot-store info --into <dir> <snap>...` looks up each snap in turn
    over one connection.
  - For each snap it writes that snap's answer, a not-found marker, or a
    failure with its message.
  - Plain mode, `--no-edit` runs and `assertion edit --refresh` use it
    too. Plain mode starts it before asking the headers, so the lookups
    are done by the time the snaps are asked.

Nothing changes on stdout or in the eval file. There are no new runtime
dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `assertion-writing`:
  - "Defaults from the environment": the cached account ID.
  - "Model essentials": in the sheet, the check that a proposal has a
    revision happens when writing.
  - "The draft sheet": it opens without waiting for the store, and
    channel menus reuse the answers already looked up.

## Impact

- `tools/idiot-store/src/main.rs` and `cmd/query.rs`: `info` takes
  several snaps with `--into <dir>`. A single snap without `--into`
  behaves exactly as now.
- `share/assertion.sh`:
  - a new `as_prefetch`;
  - `as_lookup` waits for the prefetch and reads its files;
  - `as_account_id` reads the whoami cache;
  - `as_model_essentials` adds pending rows in sheet mode;
  - the sheet's channels command reads prefetched answers.
- `tools/idiot-helper/src/ui/draft.rs`: `--pending` is accepted for
  models (today it is only used for validation sets).
- `tests/bare-host.d/assertion-writer`: the sheet still writes the same
  drafts. A timing check is in tasks.md.
- This change modifies the same requirements as `optional-snaps`, and its
  deltas are written on top of that change's. Apply `optional-snaps`
  first.
