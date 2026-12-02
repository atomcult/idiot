# Proposal

## Why

idiot has around sixty commands and a hundred options, plus names the
user saved themselves (credentials, stores, profiles, VMs), and none of it
completes on Tab. Users look up `idiot <group> help` for every
subcommand, and type credential, store and VM names from memory. The
shell integration (`idiot init`) is already in every user's rc file, so
it is the natural place to add completion for bash, zsh and fish.

## What Changes

- **`idiot init bash|zsh|fish` also sets up Tab completion** for the
  `idiot` and `iot` functions:
  - bash: `complete -F`;
  - zsh: `compdef`, only when the completion system is loaded (no error
    or noise when it isn't);
  - fish: `complete -c`.
- **A hidden `idiot __complete <word>…` answers every shell.** It takes
  the words typed after `idiot`, the last one being the word being
  completed (possibly empty), and prints the candidates that start with
  it, one per line. It isn't listed in the help.
- **What completes:**
  - **Commands and subcommands:** the groups and leaf commands in
    `cmd/`, so a new command completes with no extra work. The old
    command names (aliases) are not offered.
  - **Options:** each command's flags, read from its own help text
    (`help_option "--flag …"` lines), so the help and the completion
    can't drift apart. An option that takes a value (`--cred <name>`)
    completes its value next.
  - **Saved names:** credentials (`auth use|remove|export|bind`,
    `--cred`), stores (`store use|remove`), profiles (`profile
    use|remove`), VMs (`--name`, and the VM argument of `vm` commands),
    all read from idiot's own state directories.
  - **Fixed values:** architectures (`arch set`, `--arch`), `init`'s
    shells, `inspect state --view` views, assertion types (`assertion
    new|edit|list|fetch`), `store metrics --metric` names, and the tools
    `idiot run` knows (from the component indexes).
  - **Files:** where a command takes a file (an image, a snap, a draft,
    an assertion) or nothing else matches, the shell's own file
    completion.
- **Offline, fast and confined:**
  - `__complete` reads only idiot's own files: no store, no network, no
    ssh, no sudo.
  - It runs confined under the snap (it is not a host command), and
    doesn't count as an invocation or show the daily credential-expiry
    warning.
  - It doesn't need the shell integration's eval file, so the completion
    functions call the idiot executable directly, not the `idiot`
    function.
- **Not in this change:** completing values that would need the store
  (snap names, channels), or anything inside a VM.

stdout: `idiot init` prints more shell code (the completion functions).
`idiot __complete` prints candidates on stdout, one per line, and is only
for the completion functions. Nothing new is queued in the eval file.

Dependencies: none new. The completion functions use only each shell's
built-in completion support, and `__complete` is POSIX sh with awk and
grep. The snap stages nothing new.

## Capabilities

### New Capabilities

- `shell-completion`: Tab completion of commands, options and values in
  bash, zsh and fish, and the `idiot __complete` interface behind it.

### Modified Capabilities

- `shell-integration`: "Shell wrapper generation" also defines the
  completion for `idiot` and `iot`.

## Impact

- `cmd/init`: the completion functions for each shell.
- `idiot` (the dispatcher): routes `__complete` before counting,
  expiry warnings and the wrapper check.
- A new `share/complete.sh`: the word walk over `cmd/`, the option
  scan of each command's help, and the value sources (it reuses
  `creds.sh`, `stores.sh`, `profiles.sh`, `vm.sh` and `arch.sh`).
- Docs: README (shell setup), `skills/using-idiot`
  (references/commands.md's `init` row), `idiot init --help`.
- Tests: `tests/bare-host.d/help` (or a new `complete` check):
  `__complete` answers for each kind of candidate, through the snap; a
  bash session where the completion function fills COMPREPLY; zsh and
  fish when they're available in the container.
