# Tasks

## 1. `idiot __complete`

- [x] 1.1 Add `share/complete.sh` with the word walk:
  - start at `cmd/`; a directory's words are its files (`help` included), and a typed word that names one is walked into;
  - a file's subcommands and options come from `NO_COLOR=1 <file> [<sub>…] --help` (stdin from `/dev/null`, stderr read, stdout dropped, under `timeout 2` when it exists): `help_command` names under a `Subcommands:` heading, and the `-`-words of each `help_option` line, noting which take a value (`<…>`, `[<…>]`);
  - typed subcommands of a file are walked into (`vm snapshot create`);
  - the last word decides: a value after a value-taking option, an option when it starts with `-` and the command has options, else a subcommand or the positional value;
  - filter by the current word's prefix, sort, de-duplicate.

  Verify with a shell test harness in the scratchpad over the checkout: `store u`, `''` (no aliases), `vm snapshot ''`, `vm ssh --`, `store metrics ce-dummy --we`, `inspect image ''` (`:files`).
- [x] 1.2 Add the value table in `share/complete.sh` (design "Values from one table"): credentials (plain files in `IDIOT_AUTH_DIR`, none of the dot-files), stores, profiles, VMs (`vm_names`), `STORE_ARCHES`, `init`'s shells, `inspect state --view`'s views, assertion types for `new`/`edit`/`list`/`fetch`, `store metrics --metric`'s names, `run`'s tools from `share/components/*`, file positions and file-valued options as `:files`; anything else `:files`. Verify each with a scratch `IDIOT_DATA_HOME` holding two credentials (with `.store.*` and `.expires.*` beside them), a store, a profile and two VM dirs.
- [x] 1.3 Route `__complete` in the dispatcher (`idiot`) before alias resolution, counting, the expiry warning and any wrapper check; keep it out of `idiot_help`. Make it never fail: no stderr, exit 0, whatever the words (a missing help, an unreadable state dir). Verify `IDIOT_EVAL_FILE= idiot __complete auth ''` answers, and that `invoke-count` doesn't change.
- [x] 1.4 Run `make check`, then commit `feat(complete): idiot __complete`.

## 2. The shells

- [x] 2.1 In `cmd/init`, emit for bash a `_idiot_complete` function and `complete -F _idiot_complete idiot iot`: the words up to and including `COMP_CWORD`, `COMPREPLY` from `__complete`'s lines, and on `:files` `compopt -o filenames` with `compgen -f -- "$cur"`. Verify in a non-interactive bash by sourcing `idiot init bash` and calling `_idiot_complete` with `COMP_WORDS`/`COMP_CWORD` set (`store u` → `unset use`; `iot auth use ''` → the credentials; `inspect image ''` → files).
- [ ] 2.2 Emit for zsh a `_idiot` function (`words[2,CURRENT]`, `compadd -- …`, `_files` on `:files`) and `compdef _idiot idiot iot` only when `compdef` is a function. Verify with `zsh -fc` (when zsh is available here or in bare-host): no output or error without `compinit`; with `autoload -U compinit && compinit`, `_idiot` is registered for both names.
  - Not verified: no zsh here or in bare-host's container (the check skips it). Archived on 2026-12-02 with this open.

- [x] 2.3 Emit for fish `__idiot_complete` (`(commandline -opc)[2..]` and `(commandline -ct)`; `__fish_complete_path` on `:files`) and `complete -c idiot -c iot -f -a '(__idiot_complete)'`. Verify with `fish -c 'idiot init fish | source; complete -C "idiot store u"'`.
- [x] 2.4 Update `idiot init --help` (completion comes with the integration; for zsh, load it after `compinit`), the README's shell setup, and `skills/using-idiot/references/commands.md`'s `init` row. Run `make check`, then commit `feat(init): Tab completion for bash, zsh and fish`.

## 3. Tests

- [x] 3.1 Add `tests/bare-host.d/complete` (and list it in `tests/bare-host`'s header): through the installed snap, `__complete` for a group, the top level (no alias), a `vm` subcommand's options, an option's value, a fixed list, a saved credential (made with `auth import`), `:files`, an empty answer, and an empty stderr every time; a bash session completing `store u` and `iot auth use `; zsh and fish when the container has them (else skipped, saying so). Time one `__complete` call and fail it above 1 s. Run `make check`, then commit `test(bare-host): shell completion`.
- [x] 3.2 Have the user build the snap and run `tests/bare-host` (24.04, and 26.04 with `--boot download --kvm`), and fix any failures; and try Tab in their own shell (bash, zsh or fish).
  - 2026-12-02: bare-host passed on 24.04 and 26.04 after the fix for the snap (988ba71). The user confirmed Tab (vm included) in their own shell.
