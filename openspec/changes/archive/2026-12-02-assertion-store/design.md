# Design

## Context

- **Store calls:**
  - idiot-store is idiot's only store client. It holds the credential and
    prints small TSV lines that sh turns into output (`store-snaps`,
    `store-members`, `releases`).
  - Refusals come back as `refused ...` lines, which sh maps to the
    missing-permission message (`store_admin_alternatives`-style).
  - Dashboard calls go to `DASHBOARD` (`https://dashboard.snapcraft.io`)
    with the macaroon `Authorization` header that `query.rs` already
    builds.
- **The endpoints, from snapcraft's `store/client.py`:**
  - `GET /api/v2/validation-sets[/<name>]`, with an optional `?sequence=`
    (`all` or `latest`; the store returns the latest when it is left out);
  - `GET /api/v2/confdb-schemas[/<name>]`;
  - both answer `{"assertions": [{"headers": {...}, "body": ...}]}`,
    where only a confdb schema has a body;
  - `POST /api/v2/validation-sets` and `POST /api/v2/confdb-schemas` take
    the signed assertion as the request body, with `Content-Type:
    application/x.ubuntu.assertion` and `Accept: application/json`. They
    answer with the same shape, holding the one published assertion.
  - snapcraft also uses the `build-assertion` endpoints. idiot doesn't
    need them: drafts are written locally, by `assertion new` and `edit`.
- **The next sequence already comes from the store.** `as_latest_sequence`
  in `share/assertion.sh` asks idiot-store `assertion validation-set
  account-id=… name=…`, which fetches `sequence=latest` from the public
  `/v2/assertions` endpoint. `as_vs_next_sequence` adds one to it, or uses
  1 with a warning. That is the behaviour the request asked for, so this
  change leaves it alone.
- **The signature check** that `assertion sign` runs at the end
  (`idiot-helper assertion --remote --snap … --trusted …`) already gives
  `verified`, `invalid` or `unverified` for a signed stream.

## Goals / Non-Goals

**Goals:**
- Listing and publishing that look and fail like the existing store
  queries (`--cred`, refusals, TSV and JSON).
- No publish without a check that would catch an obviously bad
  assertion, and no publish without an explicit yes.

**Non-Goals:**
- `assertion new confdb-schema`, and `check` rules for confdb schemas
  (later).
- The `build-assertion` endpoints, and editing published sets in place
  (`snapcraft edit-validation-sets`): that workflow stays `edit`, then
  `sign`, then `push`.
- Pushing models, system-users or other types (the store takes none of
  them here).
- Brand-store-specific endpoints. Validation sets and confdb schemas
  belong to an account, so the calls ignore the active `UBUNTU_STORE_ID`.

## Decisions

### Two idiot-store subcommands, sh owns the UX
- **`published <validation-set|confdb-schema> [--name <n>] [--sequence
  all|latest] [--json]`** prints one line per assertion:
  - `validation-set <account-id> <name> <sequence> <revision> <timestamp>
    <snaps>`;
  - `confdb-schema <account-id> <name> <revision> <timestamp> <views>`;
  - or, with `--json`, the array of header objects as served.

  The snap and view counts are computed in Rust, from `headers.snaps` and
  `headers.views`.
- **`publish <validation-set|confdb-schema>`** reads exactly one signed
  assertion on stdin, POSTs it, and prints `published <type> <account>
  <name> <sequence|-> <revision>`.
- **Exit codes:** both print `refused permission <p>|<reason>` on a 401 or
  403, and exit 2 or 3 on auth or store errors, as the other commands do.

Rust is needed because sh has no HTTP or credential handling that idiot
allows: the credential must stay out of argv and logs, which is the
reason idiot-store exists. `--sequence <N>` is filtered in sh from `all`,
because the endpoint takes only `all` or `latest`.

*Alternative:* one generic `dashboard GET|POST <path>` passthrough.
Rejected: it would let sh send arbitrary authenticated requests, and it
moves the JSON parsing to sh, which can't do it.

### `push` reads and splits the stream in sh with idiot-helper
idiot-helper's `draft read` already says what a signed input holds
(`t <type>`), and refuses a JSON draft as unsigned. For a stream, `push`
uses the same split `assertion show` does (idiot-helper's assertion
parser) to find the single validation-set or confdb-schema, and keeps the
rest only for the signature check. Only that one assertion's bytes, as
signed, go to idiot-store on stdin.

*Alternative:* sending the whole stream. Rejected: the endpoint documents
one assertion, and sending prerequisites the store issued itself is
pointless.

### Checks before the question, then a `[y/N]` on /dev/tty
The order is:
1. type and signedness, offline;
2. the signature (`--remote`: account-keys from the stream, the local
   database, the bundled keys, then the store);
3. for a validation set, `draft read` into a draft, then `draft check`
   (snapd's rules);
4. the store's current state for the name (`published --name`, latest).

Only then does `push` show the summary and ask. The question reads
`/dev/tty` and needs an explicit `y`/`yes`, like `clean_confirm` in
`share/clean.sh`. Without a terminal it dies "no terminal to confirm on —
re-run with --yes". `unverified` is a warning, not a refusal: the store
will reject a key it doesn't know, and saying why is better than
second-guessing it.

*Alternative:* no confirmation, like `snapcraft edit-validation-sets`.
Rejected: this publishes to devices that track the set, and the project
confirms every hard-to-undo action.

### `list` output
- **Formats:** table on a terminal, `--tsv` for scripts, and `--json`
  passing through the store's headers. The table is the TSV, columned with
  a bold heading. `stdout_colors` decides colour, as in `store snaps`.
- **Sort order:** name, then sequence.
- **Timestamps:** shown as served (RFC 3339).

### `sign`'s suggestion
After writing a validation set to a file (not `-o -`), `sign` ends with
`Publish it with: idiot assertion push <file>`. It uses `_word`-style
quoting, so the line can be copied.

## Risks / Trade-offs

- **[The exact permission the dashboard wants for these endpoints is
  undocumented]** → Map any 401 or 403 to the store's own message, plus
  the saved-credentials hint when the body names a permission. A fixture
  covers a refusal.
- **[`POST` replies may differ from snapcraft's model (fields added,
  `revision` as a string)]** → Parse leniently: numbers or strings, and
  missing counts printed as `-`.
- **[Publishing is irreversible from idiot]** (a validation set can only
  be superseded by a new sequence or revision) → the confirmation names
  the sequence and the store's current one, and the help says so.
- **[The public `sequence=latest` endpoint may lag a fresh push]** →
  Unchanged behaviour. `push`'s summary uses the dashboard list, which
  reads the account's own data.

## Open Questions

Checked live on 2026-12-02 with the user's credential (idiot auth add's
default package_* permissions): listing validation sets (every sequence,
one sequence, an unknown name) and confdb schemas works with it. The store
leaves `revision` out when it is 0, as snapd reads it, so idiot shows 0.
Publishing is still to be checked (task 4.3).

- Whether the dashboard requires a specific macaroon permission (for
  example `package_manage`) for listing or publishing. This affects only
  the hint text, not the design. It will be confirmed against the store
  during implementation, with the user's credential and their go-ahead.
