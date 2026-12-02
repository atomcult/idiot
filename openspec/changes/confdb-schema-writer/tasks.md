## 1. The draft and its check

- [ ] 1.1 In `tools/idiot-helper/src/draft.rs`, add the confdb-schema type:
  - primary keys `account-id` and `name`;
  - `views` and `storage` kept whole as JSON, including numbers inside `storage`;
  - `draft read` of a signed schema lifts `storage` out of the body.

  Verify: `cargo test -p idiot-helper`, with a round trip of a signed schema from snapd's test data.
- [ ] 1.2 Add `check_confdb_schema` with the rules in the spec:
  - names match `[a-z](?:-?[a-z0-9])*`;
  - views are non-empty with `rules`;
  - each rule has `storage`, an optional non-empty `request`, and `access` of `read`, `write` or `read-write`, recursing into `content`;
  - `storage.schema` exists;
  - `authority-id` equals `account-id`.

  Verify: unit tests with valid views and each refusal, naming the rule's path (for example `views.wifi-setup.rules[1].access`).
- [ ] 1.3 Run `make check` until it passes, then commit: `feat(helper): read, write and check confdb-schema drafts`.

## 2. Writing, editing and signing

- [ ] 2.1 In `share/assertion.sh` and `cmd/assertion/new`, add the type:
  - the headers (`account-id` defaulting as a validation set's, `authority-id` the same, `name`, `summary`);
  - `--views <file>` and `--storage <file>`;
  - the plain-mode editor step with the example view;
  - the default name `<name>.json`;
  - refusal without a terminal when a part is missing;
  - for `--from`, the template's identity (`account-id`, `authority-id`, `name`, `revision`, `timestamp`) left out.

  Verify: `idiot assertion new confdb-schema --set name=t --views v.json --storage s.json --no-edit -o -` gives the draft; without `--views` it fails naming it.
- [ ] 2.2 In `cmd/assertion/edit`, accept confdb-schema drafts and signed schemas, offering the next revision. Add `edit confdb-schema <account>/<name>` through `assertion fetch confdb-schema account-id=… name=…`, and `new confdb-schema --from-store <account>/<name>`. Verify: editing a signed schema writes `<name>.json` with `revision` raised by one.
- [ ] 2.3 In `cmd/assertion/sign`, for a confdb schema, sign a temp copy with `body` built from `storage`; when `snap sign` refuses, show its message and write nothing. Verify: a valid draft signs with the bare-host test key, and `idiot assertion show` on the result shows the views and storage; a rule pointing at a missing storage path fails with snapd's message.
- [ ] 2.4 Add bare-host checks to `tests/bare-host.d/assertion-writer`: a draft from files, two check refusals, signing, and `assertion push`'s pre-send check passing (stopping before it publishes, as the existing push checks do). Verify: bare-host in a `local:` container, or ask the user.
- [ ] 2.5 Document confdb schemas in the README's assertion section and `skills/using-idiot/references/commands.md`, noting that devices need `experimental.confdb`. Verify: grep for `confdb-schema` in both.
- [ ] 2.6 Run `make check` until it passes, then commit: `feat(assertion): write, edit and sign confdb schemas`.

## 3. The sheet

- [ ] 3.1 In `tools/idiot-helper/src/ui/draft.rs`, show a confdb schema's headers, one read-only row per view (name, rule count, summary), and a storage row of its top-level entries. `e` edits them, and `d` on a view row removes that view. The check runs after every change. Verify: `cargo test -p idiot-helper`, with render and key tests for the view rows and `d`.
- [ ] 3.2 Run `make check` until it passes, then commit: `feat(ui): confdb schemas in the draft sheet`.
