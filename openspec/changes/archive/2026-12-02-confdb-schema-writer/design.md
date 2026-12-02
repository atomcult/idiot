## Context

The writer's records (`share/assertion.sh`) hold scalars and lists as
tab-separated lines. Maps idiot doesn't model are kept whole as JSON:
`HVal::X` in the sheet, which shows them and lets the editor change them.

snapd's confdb-schema (in `asserts/confdb.go` and `confdb/confdb.go` of
the snapd source):
- primary key `account-id`, `name`;
- `authority-id` must equal `account-id`;
- `views` is a required map;
- `summary` is optional;
- the body is JSON `{"storage": <schema>}`, whose `schema` entry is
  required.

`snap sign` takes the body through a `body` pseudo-header string, and
assembling the assertion runs snapd's full checks.

## Goals / Non-Goals

**Goals:**
- Write, check, edit and sign confdb schemas with the same flow as the
  other types.
- Catch the common structural mistakes before signing, with idiot's usual
  row marks.

**Non-Goals:**
- Reimplementing snapd's storage-schema type system or matching rule
  paths against the schema. `snap sign` is the authority, and idiot shows
  its message.
- A view editor inside the sheet. Views are nested rules, so `$EDITOR`
  suits them better than a form.
- confdb-control, which the device signs (see the `confdb-control`
  change).

## Decisions

**`storage` as a draft field, the body only when signing.**
The draft holds `"storage": {…}` so that it can be edited and diffed as
JSON. `sign` writes a temp copy with `storage` replaced by
`"body": "<compact JSON of {\"storage\": …}>"`, then runs `snap sign`.
Reading a signed schema does the reverse: `draft read` parses the body
and lifts `storage` out.

The alternative, keeping `body` as an escaped string in the draft, is
what snap sign wants but nobody can edit.

**`views` and `storage` are kept whole, as unmodelled JSON (`X`), not as
records.**
- The records can't hold numbers, and storage schemas use them (`min`,
  `max`).
- Views nest (`content`).
- The sheet's existing `X` handling shows them and sends them to the
  editor. The only new work is the per-view rows, which are read-only
  summaries.

**The check copies snapd's regexes and enumerations, nothing deeper.**
Snapd's `subkeyRegex` is `[a-z](?:-?[a-z0-9])*`, and access is one of
`read`, `write` or `read-write`. The unit tests reuse the valid and
invalid views from snapd's `confdb_test.go` cases that the structural
check covers.

**The editor step in plain mode.**
After the headers, if `views` or `storage` is missing, the writer writes
`{"views": …, "storage": …}`, starting from a one-view example
(`wifi-setup` → `wifi.ssid`), to a temp file and opens it with
`as_editor`. It reads it back and checks it, reopening on a JSON error, as
the existing editor step does for the whole draft.

## Risks / Trade-offs

- **confdb is experimental in snapd.** Schemas can be written and
  published, but devices need `experimental.confdb`.
  → The help and README say so. `push` already publishes schemas.
- **snapd's rules may move.** The structural checks are few and stable,
  and anything deeper is left to `snap sign`. So idiot drifting from
  snapd can at worst miss an early warning, never refuse a valid schema.
  This holds as long as the checks stay structural; the unit tests pin
  them to snapd's own cases.
