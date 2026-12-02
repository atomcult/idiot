# Tasks

## 1. idiot-store: published and publish

- [x] 1.1 Add the `published <validation-set|confdb-schema> [--name <n>] [--sequence all|latest] [--json]` subcommand.
  - It does an authenticated GET of `{DASHBOARD}/api/v2/validation-sets[/<name>]` or `/api/v2/confdb-schemas[/<name>]`.
  - It prints `validation-set <account> <name> <sequence> <revision> <timestamp> <snaps>` or `confdb-schema <account> <name> <revision> <timestamp> <views>` lines (`-` for a missing value), or, with `--json`, the headers array.
  - On 401 or 403 it prints `refused permission <p>|<reason>`.
  - Fixtures: `validation-sets.json`, `validation-sets-all.json`, `confdb-schemas.json`, `validation-sets-403.json`.
  - Verify with `cargo test -p idiot-store` covering latest/all, the counts, an empty list and the refusal.
- [x] 1.2 Add the `publish <validation-set|confdb-schema>` subcommand.
  - It reads one assertion from stdin, refusing an empty input or one of another type.
  - It POSTs it to the matching endpoint with `Content-Type: application/x.ubuntu.assertion` and `Accept: application/json`, and prints `published <type> <account> <name> <sequence|-> <revision>` from the reply's single assertion.
  - Store errors give the store's message and exit 3.
  - Verify with fixture tests of a published reply, a rejected one (`error-list` body) and a reply with no assertions, through the existing test `Client` seam. The credential must never appear in output.
- [x] 1.3 Run `make check`, then commit `feat(store): list and publish validation sets and confdb schemas`.

## 2. idiot assertion list

- [x] 2.1 Write `cmd/assertion/list` (`# idiot: host`), in the CLAUDE.md layout.
  - Arguments: `<validation-set|confdb-schema> [<name>] [--sequence all|latest|<N>] [--tsv|--json] [--cred <name>]`.
  - It uses `query_cred`, failing with the no-credential message before any request.
  - `<N>` is filtered from `all`; `--sequence` is refused for confdb schemas.
  - The table is a bold heading on a terminal (`stdout_colors`), plain with `--tsv`, passed through with `--json`.
  - With none published, stderr says so and the command exits 0.
  - Refusals use the missing-permission message the other store queries use.
  - Verify by hand with the user's credential, after asking them, on a real account, and check that `--tsv` has no escapes when piped through `cat -v`.
- [x] 2.2 Add `list` to `cmd/assertion/help` and the README's assertion section, and update `skills/using-idiot/references/commands.md` and SKILL.md's task table. Run `make check`, then commit `feat(assertion): list what the account has published`.

## 3. idiot assertion push

- [x] 3.1 Write `cmd/assertion/push` (`# idiot: host`): `<file|-> [--yes] [--cred <name>]`.
  - **Input:** `draft read`; a JSON draft fails with "unsigned — sign it first: idiot assertion sign <file>", and other types fail naming the two. It finds the single validation-set or confdb-schema in a stream, using the split `assertion show` already uses, or adding a small `idiot-helper assertion --pick <type>` if there isn't one.
  - **Checks:** the signature, as `sign` checks it (`invalid` fails, `unverified` warns). For a validation set, `draft check` on its draft.
  - **Summary:** what it will publish, and the store's latest for the name (`published --name`).
  - **Confirmation:** `[y/N]` on /dev/tty, or `--yes`; with no terminal it fails saying to re-run with `--yes`.
  - **Sending:** only that assertion goes to `idiot-store publish`, and stderr reports what was published. stdout stays empty.
  - Verify by hand that a declined prompt sends nothing (no idiot-store process is started).
- [x] 3.2 In `cmd/assertion/sign`, after writing a validation set to a file, end with `Publish it with: idiot assertion push <file>`. Add `push` to `cmd/assertion/help`, with a note in its help that a published sequence can only be superseded. Update the README (the new → sign → push flow), `skills/using-idiot` (commands.md, and SKILL.md's Rules: confirm with the user before `push`, which publishes) and the command-layout help list. Run `make check`, then commit `feat(assertion): push signed validation sets and confdb schemas`.

## 4. bare-host

- [x] 4.1 In `tests/bare-host.d/assertion-writer`, add checks that need no credential or network:
  - `assertion push` on an unsigned draft fails naming `assertion sign`;
  - `push` on Canonical's bundled-key-signed model from the fixtures fails naming the two types;
  - `push` with no terminal and without `--yes` on a signed validation set fails asking for `--yes` (sign one there with a throwaway `snap create-key` key, as the sign checks already do);
  - `assertion list validation-set` with no credential fails with the activate-one message;
  - `idiot assertion help` lists `list` and `push`.

  Run `make check`, then commit `test(bare-host): assertion list and push refusals`.
- [x] 4.2 Have the user build the snap and run `tests/bare-host` (24.04 and 26.04). Fix any failures.
- [ ] 4.3 With the user's go-ahead and their credential: list their account's validation sets, push a fresh sequence of a test set, and check `list` shows it and `assertion fetch validation-set <acct>/<name>` serves it.
  - Skipped on 2026-12-02 at the user's request: no live push (publishing is permanent). The push path was checked against a stub store with a throwaway key instead.

## 5. Before archiving

- [x] 5.1 (Rebased on the main spec after auth-keys was archived.) If `auth-keys` was archived first, rebase this delta's MODIFIED "Signing an assertion" on the main spec (keep its `idiot auth keys register` wording) before `openspec archive`
