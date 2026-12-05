# Tasks

## 1. The header table

- [ ] 1.1 Add the per-type header table to `tools/idiot-helper/src/draft.rs` (name, kind, when it applies, required, format needed, description) from snapd's `asserts/` at the audited commit, and make `template`, `required`, `is_list`, `read_only` and `describe` in `ui/draft.rs` read it. Verify with a unit test that every header in the audit's five tables has a row, and that the existing sheet tests pass unchanged
- [ ] 1.2 Run `make check` and `make test`; commit: `refactor(assertion): one table for each type's headers`

## 2. Kept as read

- [ ] 2.1 Keep an empty list through `draft read`/`write` and the sh helpers; read a JSON number header as its text. Verify with unit tests for `snaps: []`, `validation-sets: []` and `"revision": 3` (edit gives 4)
- [ ] 2.2 `assertion edit` adds no `snapd`, base snap or `grade`; a classic model with no `snaps` and no `base` reads, edits and writes. Verify with new cases in `tests/unit/` for both
- [ ] 2.3 A model's base may be any snap name: the check requires a `base`-type snap entry outside core16..core26, `new` adds it from the store, the base menu gains "another base…". Verify by extending `tests/unit/model-base.sh` with `core22-desktop`
- [ ] 2.4 `assertion edit` takes a confdb control (its header step and usage). Verify with a unit case editing a control's `serial`
- [ ] 2.5 Update README and the skill's command reference for 2.2–2.4. Verify `tests/unit/help.sh` passes
- [ ] 2.6 Run `make check` and `make test`; commit: `fix(assertion): edit keeps what the assertion had`

## 3. Format and checks

- [ ] 3.1 Derive a system-user's `format` in the last step before writing or signing, after the sheet and the editor; the live check no longer reports what that settles; refuse a format above snapd's highest. Verify with unit cases: `serials` added in the sheet, in the editor, and `format: "9"`
- [ ] 3.2 Change the checks listed in "Checks that agree with snapd", each with a comment citing the snapd line; resolve `--set since=`/`until=` forms as the sheet does. Verify with one unit test per rule
- [ ] 3.3 Run `make check` and `make test`; commit: `fix(assertion): check as snapd checks`

## 4. Every header in the sheet

- [ ] 4.1 Show a row for every header that applies, set or not, with menus for fixed values (`storage-safety`, `user-presence`, `force-password-change`); `a` on a header row adds a header by name. Verify with screen tests for the three scenarios of "A row for every header"
- [ ] 4.2 The Authority delegation section: three rows, their menu, `*` kept a string, and the checks of that requirement. Verify with screen tests for its three scenarios and a round trip of `system-user-authority: "*"`
- [ ] 4.3 Update the sheet's `?` keys, `assertion new`'s "Sheet keys" help, README and the skill. Verify `tests/unit/help.sh` passes
- [ ] 4.4 Run `make check` and `make test`; commit: `feat(assertion): a row for every header`

## 5. Nested entries

- [ ] 5.1 Records for a model's validation sets, a snap's components and a control's groups (`draft read`/`write`, the sh helpers that copy records). Verify with a unit test round-tripping a model, a validation set and a control holding every nested key, comparing JSON
- [ ] 5.2 Fold and unfold entries in `ui/sheet.rs` (`→`/`l`, `←`/`h`), used by the draft sheet. Verify with a screen test unfolding a model snap
- [ ] 5.3 Entry rows and `a`/`d` for: a model's validation sets; a model snap's `modes`, `classic`, `components`, `id`, `type`; a validation set snap's `revision` and `components`; a control's groups; a schema's views and rules, with storage and a rule's `content` opened in the editor on that value. Verify with screen tests for the four scenarios of "Nested entries in the draft sheet" and one for a view's rule
- [ ] 5.4 `--set`/`--add` paths into entries in `share/assertion.sh`, `cmd/assertion/new` and `edit`; document them in both commands' help, README and the skill. Verify with unit cases for the three scenarios of "Paths on the command line"
- [ ] 5.5 Add to `tests/bare-host.d/assertion-writer`: a model with a validation set and a snap's modes from the command line passes `assertion check`; the sheet unfolds a snap through `script`. Verify `make test-sh` passes
- [ ] 5.6 Run `make check` and `make test`; commit: `feat(assertion): nested entries in the sheet and on the command line`

## 6. Integration

- [ ] 6.1 Run `openspec validate --all`, `make snap` and `make bare-host`; record the helper's size change in design.md. Verify all three pass
- [ ] 6.2 With Lauren: edit a real signed model that delegates authority and one on a non-core base in the sheet, sign both with `snap sign`, and record in design.md whether snapd accepted them
- [ ] 6.3 Commit: `docs(openspec): assertion-header-coverage findings`
