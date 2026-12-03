# Proposal

## Why

`idiot vm` treats any word that isn't a subcommand as an image to boot.
So `idiot vm foo --help` shows boot's help, and a typo in a subcommand
reads as "image not found". The shortcut saves four characters and
makes the group harder to explain.

`vm --help` also ends by pointing at `idiot vm boot --help`, which says
nothing the subcommand list doesn't.

Tab completion has drifted. A sweep of every command's arguments and
value options (2026-12-03) found five groups of problems:
1. About 25 commands that take no argument offer files.
2. Names and free text get files: `auth add`, `pkg install`, `store
   search`, `vm ssh` and others.
3. Some options offer files where they should offer VM or snap names:
   `assertion new --name <vm>`, `inspect image --name`, `--no-snap`.
4. Some file options offer nothing: `assertion new --from`, `pkg source
   add --key`, `kernel`/`example --dest`.
5. Two bugs:
   - `assertion new --snap ''` offers the literal `optional]`;
   - `vm install --cred` offers nothing.

The root cause is one rule: a position with no known candidates falls
back to files.

## What Changes

### `vm` has no boot shortcut (**BREAKING**)
- `idiot vm boot …` is the only way to boot.
- `idiot vm <word>`, for a word that isn't a subcommand (`foo`,
  `core.img`, `--tpm`), fails with `unknown subcommand: <word>` and a
  pointer to `idiot vm --help`. That includes `idiot vm foo --help`.
- No note or alias is kept: idiot isn't announced yet, as with
  remove-legacy-aliases.
- `idiot example <repo>` keeps its shortcut.

### `vm --help`
- It drops the closing "Boot's options … `idiot vm boot --help`" lines.
- Its usage is `idiot vm <subcommand> [args...]` alone.

### Completion offers files only where a file goes
A position offers files when its placeholder in the help names a file
(`<file>`, `<dir>`, `<image>`, `<state-dir>`, `<a.img>`, …), and for
`-o`. Every other unknown position offers nothing, including commands
that take no arguments.

### New completion values from idiot's state
- VM names for `vm vars`, `vm tpm`, `assertion new --name` and `inspect
  image --name`;
- model repositories for `model remove` and `model update`;
- installed packages for `pkg remove`, `pkg files` and `pkg show`;
- sources for `pkg source remove`;
- the proposed snaps for `assertion new --no-snap`.

### Bugs fixed
- `--snap`'s placeholder no longer produces `optional]`.
- `vm install --cred` offers the saved credentials.

### A completion test for everything
A unit test sweeps every command and value option against a table of
expected kinds. It fails when a new command or option has no row, so the
completion rules can't silently drift again.

Nothing changes on stdout (beyond completion's own answers) or in the
eval file.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-layout`: "Explicit forms for overloaded commands" drops vm's
  shortcut, the unknown word now fails, and the group help loses the
  boot pointer.
- `vm`, `bundled-tools`, `doctor`, `shell-integration`: requirements
  and scenarios that used `idiot vm [options] <image>` now say `idiot vm
  boot …`, with no change in behaviour.
- `shell-completion`:
  - "Subcommands and options": the shorter-form rule's example is now
    `example`, and vm has none;
  - "Files, and values idiot can't know": files only where the
    placeholder names one;
  - "Values from idiot's state": the new lists;
  - new requirement "Every argument has a completion rule".

## Impact

- `cmd/vm`:
  - main's dispatch: unknown words fail;
  - `_vm_help`'s usage, and its closing lines removed;
  - boot's usage loses the "(the same, shorter)" line.
- `share/complete.sh`:
  - placeholder-driven files-or-nothing;
  - usage-line parsing for positional placeholders;
  - the new state lists;
  - the `--snap` placeholder bug;
  - `vm install --cred`.
- Help placeholders that need to say what they take: a few `<name>`s
  become `<vm>`, and help pages without a usage placeholder for a file
  they take get one.
- Docs: STYLE.md (the long-group rule's example ending), README.md,
  `skills/using-idiot` (`vm --tpm` → `vm boot --tpm` and similar),
  `cmd/doctor`'s "needed by idiot vm --tpm" hint, and `share/vm.sh`
  comments.
- Tests:
  - `tests/unit/help.sh` (vm checks);
  - `tests/unit/complete.sh` (the vm shorter-form cases change; new
    cases);
  - a new `tests/unit/complete-all.sh` with its table;
  - `tests/bare-host.d/{vm,data,no-python,doctor}`, which use the
    shortcut.
- No new dependencies.
