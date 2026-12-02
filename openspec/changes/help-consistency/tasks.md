# Tasks

## 1. Rules, padding and the check

- [x] 1.1 Rewrite STYLE.md's "Help handling" as "Help pages", with the rules in design.md:
  - the section order;
  - a description for every leaf;
  - options under a heading;
  - the wording for rows, descriptions and the picker;
  - group usage;
  - no saved state;
  - `-o <file>` (- for stdout).

  Give one example each of a leaf and a group. Verify: read it against design.md.
- [x] 1.2 In `share/common.sh`, add `_help_pad <width> <name>` (the character count: `LC_ALL=C tr -d '\200-\277' | wc -c`) and use it in `help_command`, `help_option` and `help_env`. Verify: `NO_COLOR=1 ./idiot store browse --help` aligns `--arch <a>[,<a>…]` with the other filters, and with `LC_ALL=C` too.
- [x] 1.3 Before any help text changes, record `./idiot __complete <path> ''` and `./idiot __complete <path> --` for every command and group under `cmd/`, plus vm's and example's own subcommands, in the scratchpad (temp `IDIOT_DATA_HOME`/`IDIOT_CACHE_DIR`). Verify: one file per path.
- [x] 1.4 Add `tests/unit/help.sh` with the checks in design.md, listing what fails as `known` lines naming this change, so the suite stays green while groups are fixed. Verify: `make test-sh` passes and lists the known ones.
- [x] 1.5 Run `make check` until it passes, then commit: `docs(style): write down the help page rules, and pad help by characters`.

## 2. Fix the help, group by group

For each group: put its help in the rule's order; give every leaf a description; move bare options under `Options:`; reword rows, descriptions and picker lines; turn its unit-check `known` lines into `ok`. Run `make check` until it passes, then commit one `docs(<group>): make the help consistent` per item.

- [ ] 2.1 `auth`:
  - descriptions for `use`, `remove`, `import`, `unset`;
  - `list` and `status` options under `Options:`;
  - `keys`' second usage line aligned;
  - `export`'s row reworded.
- [ ] 2.2 `store`:
  - descriptions for `add`, `remove`, `use`, `unset`;
  - rows as commands ("Search…", "Check…", "Show a snap's channel map…").
- [ ] 2.3 `arch`, `lp` and `profile`:
  - descriptions for `arch set/status/unset`, every `lp` leaf and
    `profile list/remove/status`;
  - `status`'s "store credential" reworded.
- [ ] 2.4 `assertion`:
  - `new`'s row names all five types, `check`'s help includes
    confdb-control;
  - `sign`'s `-o` notation;
  - the `list` row as a command.
- [ ] 2.5 `model` and `example`:
  - state lists out of help, each naming its `list`;
  - descriptions for `model add/list/remove/update`;
  - `model pick`'s `-o`;
  - `example`'s Subcommands before Options;
  - picker wording;
  - an Environment section for `IDIOT_EXAMPLES_DIR`.
- [ ] 2.6 `vm`:
  - description before Options in `stop`, `install`, `ack`, `remodel`,
    `validate`, `control`, `logs`, `ssh`, `scp` and the snapshot
    subcommands;
  - `--yes` listed for `reset` and `delete`;
  - `tpm`'s usage bracketed;
  - "SB" spelled out;
  - `console`'s description;
  - an Environment section for `IDIOT_VM_DIR`.
- [ ] 2.7 `pkg`:
  - the real prefix in `pkg`, `files` and `owner` (from `IDIOT_PKG_DIR`);
  - `source add`'s options under `Options:`;
  - rows as commands;
  - an Environment section for `IDIOT_PKG_DIR` and `IDIOT_PKG_CACHE`.
- [ ] 2.8 `inspect`, `image`, `kernel`, `run`, `init`, `doctor`, `clean`, `prompt`, `status`, `version`:
  - `inspect state`'s description first;
  - `kernel`'s picker wording;
  - `run`'s options under `Options:`;
  - `init`'s shell rows;
  - `doctor`'s paragraph;
  - group usages as `<subcommand> [args...]` everywhere.

## 3. Finish

- [ ] 3.1 Remove the `known` handling from `tests/unit/help.sh`: every command passes. Verify: `make test-sh`, no `known` lines from it.
- [ ] 3.2 Compare `__complete` with 1.3's recording. Keep or fix each difference, and name the kept ones in the commit message. Verify: the diff is empty or only the named differences.
- [ ] 3.3 Read every help again (dump them all, as for the review) for wording the check can't see. Verify: no row mixes styles, and no picker wording is left over.
- [ ] 3.4 Run `make check` until it passes, then commit: `test(help): every command's help follows the rules`.
