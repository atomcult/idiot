# Tasks

## 1. The writer's bases and old format (sh)

- [x] 1.1 Refuse a base outside `core16`–`core26` (and below `core20` for a classic model) in `as_model_kind`, naming the bases; verify with a `tests/unit/` case for `--set base=bare --no-edit` failing and writing nothing
- [x] 1.2 Make `as_essentials` give header-style gadget and kernel lines for `core16` (`pc`, `pc-kernel`) and `core18` (`pc=18`, `pc-kernel=18`), with no console-conf; verify with unit cases printing the lines for each base on amd64 and arm64
- [x] 1.3 Write old-format models in `as_model_essentials` and `as_model_snap`: `gadget` and `kernel` headers, other snaps in `required-snaps`, no `grade`, no `base` for core16, and a refused channel or presence; verify with unit cases for the "core18 in the old format", "core16 has no base header" and "Other snaps in required-snaps" scenarios
- [x] 1.4 Convert formats in `as_sheet_derive` when the base crosses core18/core20; verify with a unit case editing a core26 draft to `--set base=core18`
- [x] 1.5 Update `skills/using-idiot/` and `assertion new --help` where they describe bases; run `make check` and commit (`feat(assertion): Canonical bases only, core16 and core18 in the old model format`)

## 2. The essentials table

- [x] 2.1 Have `as_sheet_essentials` (before each sheet) write `choices/essentials` (`kind<TAB>base<TAB>role<TAB>name<TAB>channel`) for each offered base, from `as_essentials`; verify with a unit case reading `${work}/choices` for an amd64 Ubuntu Core and a classic model
- [x] 2.2 Parse `essentials` in the sheet's `--choices` reader; verify with a Rust test loading a choices file and listing core24's proposals

## 3. The base menu and re-proposal (sheet)

- [x] 3.1 Add a base menu to `menu_for` (newest first, classic from `core20`), with no typed value; verify with the "Base from a menu" scenario as a Rust test
- [x] 3.2 On a base pick, replace the snaps still as the old base proposes them, from the table, adding them as pending; warn on a kept essential whose track isn't the base's; verify with the "A new base re-proposes the essentials" and "A snap the user chose is kept" scenarios as Rust tests
- [x] 3.3 Convert the draft to and from the old format on a pick across core18/core20, stashing `grade`, `storage-safety` and the moved snaps' fields; make `required()` and `shown("base")` format-aware; verify with the "To the old format and back" scenario as a Rust test, and a test that core26 → core18 → core26 restores the same draft
- [x] 3.4 Update the "Whole draft at once" scenario's test if needed, run `make check` and commit (`feat(assertion): pick a model's base from a menu in the draft sheet`)

## 4. Integration

- [x] 4.1 Run `idiot assertion new model` in a terminal: pick core18, write, and check the file with `idiot assertion check`; pick core24 and back to core26, and confirm the proposals were looked up and written
- [x] 4.2 Run `openspec validate --all` and `make test`
