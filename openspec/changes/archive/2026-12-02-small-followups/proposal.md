# Proposal

## Why

Small gaps found while applying the last few changes:
- **`idiot example`'s subcommands ignore `--help`.** `example list --help`
  prints the list. `remove --help`, `drop --help` and `update --help`
  take `--help` as an example's name and fail. `add --help` fails with
  its usage as an error. Every other command shows help for `-h`,
  `--help` and `help`.
- **`idiot kernel <Tab>` offers only six series.** Completion takes a
  command's first-word values from its help, and `kernel --help` shows the
  six newest series and "… and 39 more". `kernel --series <Tab>` already
  offers all of them, from `share/kernels/series`.
- **`idiot assertion sign` stops at the signature for a model.** It
  suggests `idiot assertion push` for a validation set or confdb schema,
  but says nothing for a signed model, whose usual next step is
  `idiot image build`.
- **The command-layout spec's "Main help" doesn't list `image`.** The
  main help has shown `image` under "VM & device" since image-build;
  only the spec is behind.

Two follow-ups noted earlier turned out to be done already, so they are
not in this change. `idiot doctor` already checks `ubuntu-image` (the
`image build` row core-fixes added to its tool table). And the main help
already lists `image`.

## What Changes

- **`idiot example list|add|remove|drop|update`** show help for `-h`,
  `--help` or `help` as their first argument, and exit 0. Each gets its own
  usage line. `list` also shows what it lists.
- **The first word's completion** comes from completion's own value table
  when the table has an entry for that command's first position, and from
  the help otherwise. `kernel`'s first word gets the series in
  `share/kernels/series`, so `idiot kernel bi<Tab>` offers `bionic`.
- **`idiot assertion sign`**, after signing a model to a file, ends with
  `Build an image with: idiot image build <file>` on stderr. It doesn't
  for `-o -`, as with the push line.
- **The command-layout spec's "Main help"** lists `image` under VM &
  device, matching the main help.

Stdout: `idiot __complete kernel <word>` prints more series than before.
That is the only stdout change. Help, and sign's new line, go to stderr.
Nothing changes in the eval file. There are no new runtime dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `repo-cloning`: adds "Example subcommand help": `-h`/`--help`/`help`
  on `example list|add|remove|drop|update`.
- `shell-completion`: "Fixed store and kernel values" now covers
  `kernel`'s first word (every series), and "Subcommands and options"
  says the value table wins over the help for a first word.
- `assertion-writing`: "Signing an assertion" ends a model's signing with
  the `idiot image build` suggestion.
- `command-layout`: "Main help" lists `image` under VM & device.

## Impact

- `cmd/example`: help handling in `do_list`'s branch, `do_add`,
  `do_remove`, `do_drop` and `do_update`.
- `share/complete.sh`: `complete_words`' first-word branch; a
  `kernel:#1` entry in `complete_values`.
- `cmd/assertion/sign`: the closing suggestion for models.
- `tests/bare-host.d/help`: `example list|add|remove|drop|update` in its
  `extra` list. `tests/unit/complete.sh`: `kernel bi`.
- `skills/using-idiot/references/commands.md`: sign's next step.
