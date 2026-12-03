## 1. vm

- [ ] 1.1 `cmd/vm`: add `_vm_help` (usage with boot's explicit form, the shortcut and `<subcommand> [args...]`; a description; `Manage VMs:`, `In a running VM:`, `Connect:`, `Firmware and TPM:`; a line naming `idiot vm boot --help`), and send `""`, `-h`, `--help` and `help` to it from `main`
- [ ] 1.2 `cmd/vm`: trim `do_run`'s help to boot's: usage, a description of booting, `Options:`, the state and `--user` paragraphs, `Environment:`; no subcommands

## 2. The other groups

- [ ] 2.1 `cmd/store/help`: `Active store:`, `Saved stores:`, `In the active store:` instead of `Subcommands:` and blank-line blocks
- [ ] 2.2 `cmd/auth/help`: `Active credential:`, `Saved credentials:`, `Signing keys:`
- [ ] 2.3 `cmd/pkg/help`: `Install and update:`, `Look up:`, `Sources:`

## 3. Rule and checks

- [ ] 3.1 STYLE.md: the rule (eight or fewer: `Subcommands:`; more: labelled blocks saying what they act on, no `Subcommands:`, each subcommand once) next to the section order, and a grouped example
- [ ] 3.2 `tests/unit/help.sh`: the grouped-subcommands check for every group page, and the `vm --help` / `vm boot --help` checks
- [ ] 3.3 `make check` and `make test` pass
- [ ] 3.4 Commit: `feat(help): label the subcommands of long groups; vm boot gets its own help`
