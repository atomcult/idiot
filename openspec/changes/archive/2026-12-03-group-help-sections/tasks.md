## 1. vm

- [x] 1.1 `cmd/vm`: add `_vm_help` (usage with boot's explicit form, the shortcut and `<subcommand> [args...]`; a description; `Manage VMs:`, `In a running VM:`, `Connect:`, `Firmware and TPM:`; a line naming `idiot vm boot --help`), and send `""`, `-h`, `--help` and `help` to it from `main`
- [x] 1.2 `cmd/vm`: trim `do_run`'s help to boot's: usage, a description of booting, `Options:`, the state and `--user` paragraphs, `Environment:`; no subcommands

## 2. The other groups

- [x] 2.1 `cmd/store/help`: `Active store:`, `Saved stores:`, `In the active store:` instead of `Subcommands:` and blank-line blocks
- [x] 2.2 `cmd/auth/help`: `Active credential:`, `Saved credentials:`, `Signing keys:`
- [x] 2.3 `cmd/pkg/help`: `Install and update:`, `Look up:`, `Sources:`

## 3. Rule and checks

- [x] 3.1 STYLE.md: the rule (eight or fewer: `Subcommands:`; more: labelled blocks saying what they act on, no `Subcommands:`, each subcommand once) next to the section order, and a grouped example
- [x] 3.2 `tests/unit/help.sh`: the grouped-subcommands check for every group page, and the `vm --help` / `vm boot --help` checks
- [x] 3.3 `share/complete.sh`: subcommands from labelled blocks on a page whose usage names `<subcommand>`; a shorter form's options from the subcommand its usage names; `tests/unit/complete.sh` checks `vm --mem`, `vm core.img --ssh` and `vm s`
- [x] 3.4 `make check` and `make test` pass
- [x] 3.5 Commit: `feat(help): label the subcommands of long groups; vm boot gets its own help`
