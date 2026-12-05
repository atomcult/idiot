# Tasks

## 1. Writing YAML (idiot-helper)

- [x] 1.1 Add `idiot-helper definition write [--base <file.yaml>]`: records on stdin to YAML on stdout, top-level keys in the spec's order, block style, empty values left out, records applied over `--base`'s tree when given. Verify with `cargo test`: a round trip (`read` of what `write` printed gives the records back), key order, a value needing quotes (`a: b`, `1.0`, `yes`), a multi-line `x` record, lists of mappings, and a base whose `customization.manual` is carried untouched
- [x] 1.2 Add `--rebase <old-dir> <new-dir>` to `definition write`: rewrite the known path keys (design decision 7) so they name the same files from the new directory. Verify with `cargo test`: a file below the new directory becomes relative, one outside becomes absolute, a URL and an `execute` path are untouched
- [x] 1.3 Update the helper's `--help` and CLAUDE.md's `tools/idiot-helper/` line; run `make check`. Verify `cargo test -p idiot-helper definition` passes
- [x] 1.4 Commit: `feat(helper): write a classic image definition as YAML`

## 2. `idiot image define` without the sheet

- [x] 2.1 Add `share/imagedefs/boards` (design decision 5) and, in `share/imagedef.sh`, `imagedef_boards <arch>`, `imagedef_board <name>`, the series list and the base-to-series mapping. Verify in a new `tests/unit/image-define.sh`: the first board for amd64 and arm64, none for riscv64, an unknown board, `core24` gives `noble`
- [x] 2.2 Add `imagedef_define_records`: options and defaults to records ("Defaults that agree with each other", "Boards", "Options"), including `--model` (checked with `_imagedef_check_model`'s rules, path relative to the output directory) and `--set` (refused for a path that isn't a scalar of a definition). Verify each scenario of those three requirements that needs no terminal, with `-o -`
- [x] 2.3 Add `cmd/image/define` (host command, standard structure, help): option parsing, no terminal means options and defaults only, the first missing required value named, the temporary file in the output directory checked with `imagedef_check` and renamed (design decision 4), refusal to overwrite, `-o -`, the closing lines naming `image check` and `image build`. Verify the "Writing a definition" scenarios that need no terminal, that `idiot image check` passes what was written, and that a missing `prebuilt` gadget directory stops the write
- [x] 2.4 Add `--from`: the base tree, new name, display name, revision and artifact names, paths rebased, the "comments aren't carried" line once. Verify the "From another definition" scenario, and that a file that isn't a definition is refused
- [x] 2.5 Secrets: a definition holding a PPA `auth` or an `add-user` `password` is written 0600 with the reason said, and neither value is in any message. Verify both scenarios of "Secrets in a definition" with a `--from` file holding each
- [x] 2.6 Plain mode: ask for the name and each required value without a default, showing defaults, on `--no-edit`, `IDIOT_UI=plain`, or a `dumb` or small terminal; cancelling writes nothing and exits 0. Verify through `script` in `tests/unit/image-define.sh` (skipped without `script`): the prompts appear, Enter accepts a default, Ctrl-D cancels
- [x] 2.7 List `define` in `cmd/image/help`; completion for its options (`--arch`, `--class`, `--board`, `--series` values; `--model`, `--from`, `-o`, `--gadget` files) in `share/complete.sh`, and `tests/unit/complete-all.table`. Verify `tests/unit/complete-all.sh` and `help.sh` pass
- [x] 2.8 Document `image define` (options, defaults, boards as proposals, `--from`) in README.md and the skill's commands reference; add `share/imagedefs/` to CLAUDE.md. Verify the documented commands run as written
- [x] 2.9 Run `make check` and `make test-sh`; commit: `feat(image): write a classic image definition`

Notes from applying group 2 (2026-12-05): plain mode asks for the name, then architecture, series and class with their defaults (and the gadget when the architecture has no board); a `--gadget` directory is written as `file://<path>`, relative to the definition's directory when it is in or below it; `--from` renames an artifact by swapping the old name's prefix when it has one (`kiosk-recovery.img` gives `desk-recovery.img`), else `<name>.<kind>`. Until group 4, a terminal gets plain mode.

## 3. Shared sheet pieces

- [x] 3.1 Move `Load` and `Menu` from `ui/draft.rs` to a shared module in `tools/idiot-helper/src/ui/`, with no behaviour change. Verify every existing `ui::draft` test passes unchanged and `make check` is clean
- [x] 3.2 Commit: `refactor(helper): share the sheet's loader and menu`

## 4. The definition sheet

- [x] 4.1 Add `ui/definition.rs`: the model (the YAML tree edited by path), the row table (sections, labels, kinds, optional marks, secret paths), followers and the set of user-set paths (design decision 2). Verify with `cargo test`: each follower moves until its path is set, and never after; a `--given` path counts as set
- [x] 4.2 Render the sheet: sections and rows, `(required)`/`(empty)`, `*`, what a value follows, the detail pane, the top line's counts, the uneditable-part rows with entry counts, `(set)` for secret paths. Verify with `idiot-ui`'s test backend: a rendered sheet for a default definition and for one from a base with `customization.manual` and a PPA `auth` (whose value is nowhere in the buffer)
- [x] 4.3 Live checking: run `definition::problems` on open and after every change, mark rows, block `w` while there are errors. Verify the "A problem as it is made" scenario in a `cargo test`
- [x] 4.4 Editing: Enter edits in place; menus for `architecture`, `class`, board, gadget `type`, rootfs source, `pocket`, artifact kind and `series` (typed value accepted); picking a board sets the gadget and kernel that still follow it. Verify each menu's choices and one pick each in `cargo test`
- [x] 4.5 Lists: `a`/`d` for snaps, packages, PPAs and artifacts; the snaps menu from `--snaps-cmd` and a snap's channels from `--channels-cmd` for the definition's architecture, loaded in the background, typed names accepted meanwhile. Verify with stub commands in `cargo test`: the list loads, a typed name is accepted before it does, channels are filtered by architecture
- [x] 4.6 `e` (the YAML in `$VISUAL`/`$EDITOR`, a 0600 temporary file, re-read; text that isn't a definition is reported and reopened or dropped), `w` (the YAML on stdout, a result file), Escape (asks when changed), `?` (the keys), `--problems` (rows marked from sh's check until they change), the 60 by 16 minimum. Verify the editor round trip with a stub editor, and `--problems` marking a row, in `cargo test`
- [x] 4.7 Wire the sheet into `cmd/image/define`: open it on a terminal, reopen with `--problems` when the final check fails after `w`, pass `--cred`'s snap commands. Verify through `script` in `tests/unit/image-define.sh`: type a name, `w`, the file is written; and a missing gadget directory reopens the sheet
- [x] 4.8 Add the sheet's keys to `idiot image define --help`, README.md and the skill; measure the release helper's size before and after and record it in design.md. Verify `tests/unit/help.sh` passes
- [x] 4.9 Run `make check`, `make test` and `make test-sh`; commit: `feat(image): the definition sheet`

Notes from applying group 4 (2026-12-05): an artifact's kind is chosen from a menu when it is added (`a`); Enter on an artifact edits its file name. A list of words (`seed urls`, `seed names`, `components`, tasks) is one row, edited as words separated by spaces. Changing the root filesystem's source asks for the new source's first value in a small pane. Text from the editor that isn't a definition is reported and kept: `e` opens it again, any other key drops it. sh's problems (`--problems`) mark their rows but don't hold `w` back, since sh checks again when writing. The `script` check for the reopened sheet matches the error count in its top line: a screen is drawn cell by cell, so a message with spaces can't be matched in the log.

## 5. Integration

- [x] 5.1 Add checks to `tests/bare-host.d/image`: `image define` without a terminal writes a definition that `image check` passes; once through `script`, the sheet opens and Escape cancels. Verify `make bare-host` passes
- [ ] 5.2 (`openspec validate --all` passes, 2026-12-05; the real build is still to do) Run `openspec validate --all`. With Lauren: write a definition with the sheet for a real board and build it with `idiot image build`; record in design.md whether the `pc` and `raspi` board proposals built for the series tried
- [ ] 5.3 Commit: `docs(openspec): image-definition-writer findings`
