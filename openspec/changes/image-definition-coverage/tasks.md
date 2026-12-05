# Tasks

## 1. The schema table

- [x] 1.1 Read `internal/imagedefinition/image_definition.go` and `internal/statemachine/classic.go` at ubuntu-image's current `main`; record the commit, and whether `artifacts.manifest-v2` and `rootfs.seed.pocket` exist, in design.md. Verify by the recorded commit and the two answers
- [x] 1.2 Add the schema table to `tools/idiot-helper/src/definition.rs` (path pattern, type, required, fixed values, secret, description) and `idiot-helper definition key <path>`; move the sheet's `describe()` texts into it. Verify with a unit test that every struct field recorded in 1.1 has a row and `definition key` answers for each
- [x] 1.3 Replace `imagedef_is_scalar` in `share/imagedef.sh` with the helper's answer; `--set` refuses a key the schema lacks, naming it. Verify with new cases in `tests/unit/image-define.sh`
- [x] 1.4 Run `make check` and `make test`; commit: `refactor(image): one schema for a definition's keys`

## 2. Types and values kept as read

- [x] 2.1 Load plain scalars with their source text and read `Bool`, `Mode`, `Int` and `id` values by the schema's type; write them normalised (true/false, four-digit octal, quoted strings). Verify with a table-driven unit test of source text → meaning, and a round trip of ubuntu-image's `testdata/image_definitions/*.yaml` (copied into the test as fixtures) compared key by key
- [x] 2.2 Type records by the schema, not the last path segment; refuse a value that doesn't fit, naming the key and what it takes. Verify with unit tests for `vcs`, `dump`, `fsck-order`, `permissions`, `keep-enabled`, `revision`
- [x] 2.3 Add `--set <key>=@<file>` for documents in `cmd/image/define`; document it in the command's help, README and the using-idiot skill. Verify with a case in `tests/unit/image-define.sh` that a three-line file is written line for line
- [x] 2.4 `--from` keeps the base's artifact names, `display-name` and absent kernel unless a name, board or gadget is given (`imagedef_define_records`, the sheet's `settle`). Verify with cases in `tests/unit/image-define.sh` for both scenarios of the spec
- [x] 2.5 Run `make check` and `make test`; commit: `fix(image): a rewritten definition means what it meant`

## 3. Checks

- [x] 3.1 Add to `problems()` the type, fixed-value, required-field, pattern and cross-key checks of the spec, each citing the `classic.go` or struct-tag line it mirrors; warn about unknown keys at any depth; drop any rule stricter than upstream. Verify with a unit test per rule and one definition that passes ubuntu-image's own test data unchanged
- [x] 3.2 Add the new checks to `image check`'s entry in README and the skill's command reference. Verify the documented examples run as written
- [x] 3.3 Run `make check` and `make test`; commit: `feat(image): check a definition as ubuntu-image does`

Notes on groups 1 to 3 (2026-12-05): landed as one commit (see design.md,
"Findings while building"). 2.1's round trip uses fixtures written for the
test, not ubuntu-image's `testdata` (not copied into this repository). The
sheet half of 2.4 (a base's artifact names when no name is given, no
kernel proposed) is checked with the sheet in group 4.

## 4. The sheet: single keys

- [x] 4.1 Build the sheet's rows from the schema: add `archive`, `flavor`, `sources-list-deb822`, seed `vcs`, and a Customization section with `components`, `pocket`, installer `preseeds` and `layers`; booleans and fixed values open a menu. Verify with screen tests for each new row and the written YAML
- [x] 4.2 Document rows (cloud-init) open the editor on the one value; secrets can be typed and are never drawn (extend the existing never-drawn test to typed values). Verify with tests using a scripted `EDITOR`
- [x] 4.3 Update the sheet's `?` keys, the command's "Sheet keys" help, README and the skill. Verify `tests/unit/help.sh` passes
- [x] 4.4 Run `make check` and `make test`; commit: `feat(image): a row for every key of a definition`

## 5. The sheet: list entries

- [x] 5.1 Fold and unfold entries (in `ui/sheet.rs` if `assertion-header-coverage` has put it there, else add it there): Enter on an entry shows its fields as rows. Verify with a screen test on a snap's `store` and `revision`
- [x] 5.2 Lists for fstab and the six manual lists, shown when empty, with `a` and `d`; entry fields for PPAs (`fingerprint`, `auth`, `keep-enabled`) and artifacts (`volume`, `xorriso-command`, `compression`); an entry with an empty required field is an error. Verify with screen tests for each scenario of "List entries in the sheet"
- [x] 5.3 Keep "Edited with e" only for keys the schema lacks; remove `PARTS`. Verify with a test that an unknown top-level key is listed and survives
- [x] 5.4 Update `tests/bare-host.d/image` for one added fstab entry through `script`; update the docs touched in 4.3 for lists. Verify `make test-sh` passes
- [x] 5.5 Run `make check` and `make test`; commit: `feat(image): list entries in the definition sheet`

Notes on groups 4 and 5 (2026-12-05): landed as one commit, the rows and
their entries being one piece of code. 5.2's "added and left empty" is
reached another way than the task says: see design.md, "Findings while
building".

## 6. Integration

- [ ] 6.1 Run `openspec validate --all`, `make snap` and `make bare-host`; record the helper's size against 2,087,960 bytes in design.md. Verify all three pass
- [ ] 6.2 With Lauren: open a real definition that uses `manual` and `fstab` in the sheet, write it, and diff it against the original for any changed meaning; record the result in design.md
- [ ] 6.3 Commit: `docs(openspec): image-definition-coverage findings`
