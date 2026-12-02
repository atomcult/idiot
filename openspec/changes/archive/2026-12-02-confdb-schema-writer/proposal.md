# Proposal

## Why

idiot can list and publish confdb schemas (`assertion list confdb-schema`,
`assertion push`), but not write one. Today a confdb schema is written by
hand:
- a JSON file of headers;
- its views as a nested map;
- its storage schema squeezed into a `body` string for `snap sign`.

Then you wait for `snap sign` to say what's wrong with it. The writer
already does all of this well for models, system users and validation
sets: defaults from the credential, the sheet, live checks, editing a
published one, and starting from a template.

## What Changes

- **`idiot assertion new confdb-schema`** writes a confdb-schema draft:
  - `account-id` and `authority-id` default to the credential's account
    and must match, as snapd requires.
  - `name` and an optional `summary`.
  - `views` and `storage`, kept as JSON, from `--views <file>` and
    `--storage <file>`. On a terminal without them, they open in the
    editor, starting from an example view.
  - The default file name is `<name>.json`.
- **Editing.**
  - `idiot assertion edit` reads a confdb-schema draft or a signed one,
    and offers the next `revision`.
  - `idiot assertion edit confdb-schema <account>/<name>` starts from the
    published one.
  - `new confdb-schema --from`/`--from-store` uses another schema as a
    template, without its identity.
- **Checking.** `idiot assertion check` checks a confdb schema's
  structure:
  - the name and view names;
  - every view has rules;
  - each rule has `storage`, and `request` and `access` are well-formed;
  - storage has a `schema`;
  - `authority-id` equals `account-id`.

  Deeper rules stay snapd's, and `sign` shows snapd's message when it
  refuses.
- **Signing.** `idiot assertion sign` turns `storage` into the body
  `{"storage": …}` for `snap sign`.
- **In the sheet,** the headers are edited as for the other types. The
  views are shown one row each (name, number of rules, summary) and the
  storage as one row of its top-level entries. Both are edited with `e`.
  `d` removes a view.

Nothing changes in the eval file. The draft goes to stdout only with
`-o -`, as for the other types. There are no new runtime dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `assertion-writing`:
  - Adds "Confdb schemas" and "Confdb schemas in the draft sheet".
  - Modifies "Writing an assertion", "Editing an assertion", "Editing an
    assertion from the store" and "Starting from another assertion",
    adding the type to their lists.

## Impact

- `tools/idiot-helper/src/draft.rs`:
  - the confdb-schema type in `draft read`/`draft write`, keeping
    `views` and `storage` as JSON;
  - `check_confdb_schema`;
  - unit tests from snapd's own test schemas.
- `tools/idiot-helper/src/ui/draft.rs`: the view and storage rows, `d`
  on a view, and the type's headers.
- `share/assertion.sh`: the confdb-schema headers, the editor step for
  `views`/`storage` in plain mode, `--views`/`--storage`, the default
  name, and the template's identity.
- `cmd/assertion/new`, `edit` and `sign`:
  - the type, the options and the help;
  - `sign` builds `body` from `storage`;
  - `edit confdb-schema <account>/<name>` fetches through `assertion
    fetch confdb-schema account-id=… name=…`, which already works.
- `tests/bare-host.d/assertion-writer`: a draft from files, the check's
  refusals, and a signed schema that `assertion show` and `push`'s checks
  accept (signed with the test key bare-host already uses).
- `skills/using-idiot/references/commands.md` and the README.
- **Order:** apply after `account-choices`. That change's saved-login menu
  for `account-id` then covers confdb schemas, and these changes touch
  the same files.
