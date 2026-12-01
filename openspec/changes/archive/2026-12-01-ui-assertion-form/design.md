# Design

## Context

The writer lives in `share/assertion.sh`, about 1000 lines, used by
`cmd/assertion/{new,edit}`. Headers live as tab-separated records in
`${as_rec}`. Each per-type function (`as_model_headers`,
`as_system_user_headers`, `as_vs_headers`, `as_model_kind`) calls
`as_header` or `as_ask` for one header at a time. When there is no
terminal, `as_header` takes the default without asking. Snaps go through
`as_model_snaps`/`as_vs_snaps`, which call:
- `as_pick_snap` (`cmd/store/snaps --tsv` into fzf);
- `as_pick_channel` (from the `idiot-store info` output that `as_lookup`
  caches);
- `as_model_snap`/`as_vs_snap`, which fill `id`, `type`,
  `default-channel` or `revision`, and die on store problems.

`as_build` turns the records into `draft.json` with `idiot-helper draft
write`, and then loops between `$EDITOR` and `as_check` (`idiot-helper
draft check`, TSV `level, at, message`). Some defaults depend on earlier
answers:
- a validation set's `sequence`, from the store, depends on `name`;
- a model's essential snaps depend on `base`, the kind and `arch`;
- `until` depends on `since`;
- a system-user's `format` depends on its headers.

`ui-state-explorer` provides the `ui` layer in idiot-helper (terminal
guard, theme, list and chrome widgets, size checks).

## Goals / Non-Goals

**Goals:**
- The whole draft on one screen, checked live with the same rules as
  `assertion check`, with no round-trip through sh for each edit.
- Every store call and every credential stays in sh, as it is today.
- Plain mode is exactly today's behaviour, for scripts, small terminals,
  screen readers and anyone who prefers it.

**Non-Goals:**
- A generic form engine. The sheet knows the three assertion types.
- Signing from the sheet (`assertion sign` is unchanged).
- Editing values the store fills in.

## Decisions

### The sheet is a leaf: sh fills, the sheet edits, sh finishes
```
 sh: parse options, template, --set/--snap   (as today)
 sh: fill defaults, no prompts               (the no-terminal path)
 sh: draft write -> draft.json
 loop:
   idiot-helper ui draft draft.json --type T --arch A
        --choices <dir> --snaps-cmd ... --channels-cmd ...
        [--problems store.tsv] [--given <headers>] [--kept <headers>]
        [--pending <file>] [--mode new|edit]
     -> exit 0: the edited draft on stdout, and a result file
               (password=keep|ask|none, and a "snap <name> <channel>
               <new|changed>" line for each snap to look up)
     -> exit 1: cancelled  => as_cancel (exit 0, nothing written)
   sh: read the draft back into records
   sh: derive (sequence for a new name, essentials for a changed base,
       format), then look up the store fill-ins (as_model_snap /
       as_vs_snap made non-fatal: problems collected into store.tsv)
   sh: no store problems -> leave the loop, else reopen with --problems
 sh: password prompt if asked; as_write
```
This keeps the boundary the project already has: idiot-helper parses,
checks and draws, and sh talks to the store and handles secrets. The
store-backed functions are refactored so that they can report a problem
instead of dying. Plain mode keeps the dying behaviour.

Alternative: the sheet calls back into sh for each change, to recompute
defaults live. That would mean a protocol per edit and an sh process per
keystroke. Defaults that depend on other answers are applied when
writing, and the sheet shows them dim as "set when writing" until then.

### What waits for the store
A snap the sheet adds or moves to another channel has no `id` (or an
old one) until the writer looks it up after `w`, so the check finds
errors the lookup will settle: its `id` in a signed model, or a model
without a gadget while the new snap's type is unknown. Those are marked
… ("may be settled when writing") and don't block `w`. The store's own
problems (`--problems`) always block, until their snap changes or goes.
After the lookups the writer runs `draft check` itself, and opens the
sheet again on any error, so nothing wrong is written. A snap the store
couldn't fill in stays in the records as a row, so its problem has a
place and `d` can remove it.

In the sheet, Enter commits an edit in place and Tab commits and moves
on; `d` also clears a header that isn't required.

### Choices are files, except the two store lists
Before opening the sheet, sh writes the fixed choices to a directory:
- `grade`, `kind`;
- `next` (validation-set revision or sequence, with the numbers);
- `models` (`as_saved_models`);
- `ssh-keys` (`~/.ssh/*.pub`: the file name, comment and key line).

Store lists are fetched lazily by running the commands sh names, the
first time they are needed:
- `--snaps-cmd` is `"${IDIOT_ROOT}/cmd/store/snaps" --tsv [--cred c]`;
- `--channels-cmd` is `"${IDIOT_ROOT}/cmd/store/channels" --tsv --arch A
  [--cred c]`, with the snap name appended.

Their output is cached for the session. The sheet runs them with the
user's environment, so credentials are found as idiot finds them. They
never pass through idiot-helper's argv or stdout. While a list loads, the
sheet shows a spinner and stays responsive, and Escape cancels the
loading.

### Checking in-process
`draft.rs` already has `check` behind `check_cmd`. Its core is exposed as
a function returning `Vec<Problem{level, at, message}>`. The sheet calls
it after every change and maps each `at` (a header name or
`snaps[n].field`) to a row. Store problems from `--problems` use the same
shape, so they mark rows the same way.

### Plain mode selection
`cmd/assertion/{new,edit}` set `as_ui=sheet` when all of these hold:
- stdin and stderr are terminals;
- `--no-edit` isn't given;
- `IDIOT_UI` isn't `plain`;
- `idiot-helper ui check-size` succeeds (60×16, not dumb).

Otherwise they set `as_ui=plain`. The per-type functions read `as_tty`
as the trigger for prompts today. In sheet mode they run with prompts off
(as no-terminal), and the sheet takes over. `IDIOT_UI=plain` is
documented as the general switch for idiot's screens. The explorer has
no plain form, so it ignores it, and says `--json` is the other way.

### Passwords
The sheet's `password` row is a toggle (keep / set a new one / none). The
toggle reaches sh in the result file. `as_password` runs after the loop,
as today, with `stty -echo` and the hash from `openssl passwd -6 -stdin`.
idiot-helper never sees the plaintext. That keeps the credentials rule
(never printed, eval'd, logged or written world-readable) exactly as
today.

### The editor from the sheet
`e` suspends the terminal guard (leaves the alternate screen and raw
mode), runs the editor on a private temporary copy of the draft (0600, in
the writer's work directory), resumes, and parses and checks the copy
again. A copy that doesn't parse shows its JSON error and keeps the
sheet's previous values, offering `e` again.

## Risks / Trade-offs

- **Two paths, sheet and plain, to keep in step.** → Both go through the
  same records, `draft write` and `draft check`, so the sheet adds no
  validation of its own. bare-host runs the existing prompt checks under
  `IDIOT_UI=plain`, and new sheet checks run under `script`.
- **Derived defaults update only when writing** (a new name's sequence, a
  changed base's essential snaps). → Those rows show "set when writing"
  in dim. The sheet reopens after writing if the store adds problems, so
  nothing wrong is written silently.
- **A slow store makes the menus wait.** → Lists load lazily with a
  spinner, and cancelling a load keeps the typed name.
- **A large refactor of `share/assertion.sh`**, where store fill-ins must
  report problems instead of dying. → Do it behind the existing tests
  first (task group 1), before the sheet exists.

## Migration Plan

Nothing is stored differently. Anyone who wants the old prompts sets
`IDIOT_UI=plain`, or passes `--no-edit` to skip the editor as well. To
roll back, revert the commits.
