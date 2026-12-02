# Proposal

## Why

idiot already writes, checks and signs validation sets, but publishing
one still needs snapcraft (`snapcraft edit-validation-sets`, or a
hand-made upload). Seeing what an account has published needs it too
(`snapcraft validation-sets`, `snapcraft confdb-schemas`). The store
dashboard has endpoints that list an account's validation sets and confdb
schemas and take signed ones. With those, the workflow `assertion new`,
then `sign`, then publish runs without snapcraft, using the credential
idiot already manages.

## What Changes

- **New `idiot assertion list validation-set|confdb-schema [<name>]
  [--sequence all|latest|<N>] [--tsv|--json] [--cred <name>]`.** It lists
  what the credential's account has published. For validation sets: the
  name, sequence, revision, timestamp and number of snaps. For confdb
  schemas: the name, revision, timestamp and number of views. By default
  it shows the latest sequence of each validation set. `--sequence all`
  shows every sequence, and `--sequence <N>` shows only that one.
- **New `idiot assertion push <file|-> [--yes] [--cred <name>]`.** It
  publishes a signed validation set or confdb schema to the store:
  - the type is read from the file;
  - an unsigned JSON draft is refused and `idiot assertion sign` is
    suggested;
  - any other type is refused, naming the two types it takes;
  - a stream such as `sign --chain` writes is accepted, and only the
    validation set or confdb schema in it is sent.
- **Checks before `push` sends anything:**
  - the signature, as `assertion show --remote` checks it (an `invalid`
    signature is refused);
  - for a validation set, snapd's rules, as `assertion check` applies them.
- **`push` confirms before publishing.** Publishing changes the store, and
  devices that track the set can see it. `push` shows what it will publish
  (type, account, name, sequence or revision, and what the store has now)
  and asks `[y/N]` on the terminal. Without a terminal it needs `--yes`.
  Afterwards it prints the sequence and revision the store published.
- **`idiot assertion sign`** ends with a line suggesting `idiot assertion
  push <file>` after signing a validation set. `sign` doesn't take confdb
  schemas, because `check` has no rules for them.
- **Next sequence: no change.** `assertion new` and `edit` already take a
  validation set's next sequence from the latest the store serves (through
  the public assertions endpoint), falling back to 1. This change keeps
  that, and adds nothing there.
- **`idiot assertion help`** lists `list` and `push`.
- **stdout:**
  - `assertion list` prints its table (or `--tsv` rows, or `--json`) on
    stdout;
  - `assertion push` prints nothing on stdout; its report and the
    published sequence and revision go to stderr.
- **Eval file:** nothing is queued. Both are host commands, like `fetch`
  and `sign`.
- **Dependencies:** no new runtime dependencies. The store calls go in
  idiot-store, which the snap already builds. `push` uses idiot-helper's
  existing signature check and `draft check`.
- **Later idea, not in this change:** `assertion new confdb-schema`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities
- `assertion-writing`:
  - adds "Listing published assertions" and "Publishing an assertion";
  - "Signing an assertion" gains the push suggestion.
- `command-layout`: "Assertion and model groups" adds `list` and `push`
  to the `idiot assertion` group.

## Impact

- **tools/idiot-store:** two subcommands.
  - `published`: GET `/api/v2/validation-sets[/<name>]` with
    `?sequence=all|latest`, or GET `/api/v2/confdb-schemas[/<name>]`.
    Prints one TSV line per assertion, or the headers as JSON.
  - `publish`: POST to the matching endpoint with `Content-Type:
    application/x.ubuntu.assertion`, the assertion read from stdin. Prints
    `published <type> <account> <name> <sequence|-> <revision>`, or
    `refused ...` with the store's reason.
  - Both get new fixtures under `src/testdata/store/`.
- **cmd/assertion/list, cmd/assertion/push:** new host commands.
- **cmd/assertion/sign:** the closing suggestion.
- **cmd/assertion/help:** the two new lines.
- **Docs:** README ("Writing assertions"), `skills/using-idiot`
  (SKILL.md, references/commands.md).
- **Tests:**
  - idiot-store fixture tests;
  - a bare-host check, needing no credentials, that `push` refuses an
    unsigned draft and a model, and that `list` without a credential fails
    with the usual message.
