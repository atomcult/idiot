# Tasks

## 1. idiot-store: find and tracks

- [x] 1.1 Capture fixtures from the real store, anonymously only:
  - a `/v2/snaps/find?q=hello` reply, saved as `testdata/find-hello.json`;
  - a `/v2/snaps/info/hello` reply that includes `default-track` if it
    can be asked for, saved as `testdata/info-default-track.json`;
  - a dashboard channel-map reply with tracks and a guardrail, built
    from snapcraft's schema with ce-dummy's values, saved as
    `testdata/channel-map-tracks.json`.

  Record in design.md's Open Questions what the info reply showed about
  `default-track`. Verify the files are present and parse with `jq .`.
- [x] 1.2 Add `src/store/find.rs`:
  - request: `/v2/snaps/find` with `q`, `fields`, `architecture`,
    `channel=stable` (or `scope=wide`), `category`, `confinement` and
    `private`, plus `Snap-Device-Series`, `Snap-Device-Store` and auth
    through `send`;
  - `parse_find` → `Vec<Found>`: tabs and newlines flattened;
    `verified` only for `publisher.validation == "verified"`;
  - unit tests on the fixture.

  Verify with `cargo test -p idiot-store find`.
- [x] 1.3 Add `src/store/tracks.rs`:
  - the dashboard channel-map request through `send`;
  - `parse_tracks` (tracks, default track, guardrails, nulls → `-`);
  - the public fallback from `info`'s channels, with `default-track`
    when present;
  - refusal mapping shared with `releases`: permission, not a
    collaborator, no credential.

  Unit tests cover the dashboard fixture, the fallback from
  `channel-map.json`, and each refusal. Verify with `cargo test -p
  idiot-store tracks`.
- [x] 1.4 Wire the `find` and `tracks` subcommands in `src/main.rs` and
  `src/cmd/query.rs`:
  - record lines as in design.md;
  - exit 3 when the store doesn't show the snap;
  - `releases` gains trailing `track` and `default-track` lines when it
    is not refused.

  Add tests for the record lines. Verify with `cargo test -p
  idiot-store`, and run `idiot-store find hello` by hand to see `result`
  lines.
- [x] 1.5 Run `make check`, then commit `feat(store): search and tracks
  queries in idiot-store`.

## 2. idiot store search

- [x] 2.1 Add `cmd/store/search` (host command):
  - options: `--category`, `--arch`, `--all-risks`, `--private` (needs a
    credential), `--tsv`, `--json`, `--pick` and `--cred`;
  - refuse a bad term before any call, naming the character;
  - the table at terminal width; the JSON array built from the records;
  - "nothing matched" on stderr with exit 0.

  Verify with `idiot store search hello`, `--tsv | cut -f1,5`, `--json
  | jq length`, `idiot store search 'foo*'` (fails, contacts nothing),
  and `--pick`.
- [x] 2.2 Add `search` to `cmd/store/help`, and update README, the Tasks
  table in `skills/using-idiot/SKILL.md` ("Find a snap") and
  `skills/using-idiot/references/commands.md`. Verify with `idiot store
  help` and by reading the docs.
- [x] 2.3 In `tests/bare-host.d/store`, check that:
  - an anonymous `idiot store search hello --tsv` has a `hello` row with
    a version;
  - `idiot store search 'a*'` fails without network.

  Verify with a bare-host run of the store checks.
- [x] 2.4 Run `make check`, then commit `feat(store): idiot store
  search`.

## 3. idiot store tracks

- [x] 3.1 Add `cmd/store/tracks` (host command):
  - options: `--tsv`, `--json` and `--cred`;
  - the table with the default track first and marked;
  - the partial note on stderr from the `source public <why>` line,
    naming the missing permission and saved credentials that have it,
    with the existing helper used by other store queries;
  - fail on exit 3 with the `idiot store check` hint.

  Verify with `idiot store tracks hello` anonymously (partial note,
  names only) and with a publisher credential if the user runs it.
- [x] 3.2 Add `tracks` to `cmd/store/help`, and update README,
  `SKILL.md` (Tasks table) and `references/commands.md`. Verify with
  `idiot store help`.
- [x] 3.3 In `tests/bare-host.d/store`, check that an anonymous `idiot
  store tracks hello --tsv` prints at least `latest` with `-` fields
  and a partial note on stderr. Verify with a bare-host run.
- [x] 3.4 Run `make check`, then commit `feat(store): idiot store
  tracks`.

## 4. browse: --search and tracks

- [x] 4.1 `cmd/store/browse --search <term>`:
  - the snap list comes from `idiot-store find`, with the same `--arch`;
  - snap names alongside it are refused with the usage line;
  - filters and `--tsv`/`--revisions` are unchanged.

  Verify with `idiot store browse --search hello --tsv | cut -f1 | sort
  -u` against `idiot store search hello --tsv | cut -f1`, and with
  `idiot store browse hello --search world` (usage error, no network).
- [x] 4.2 The opened snap's header names its tracks from the `track` and
  `default-track` lines of the history fetch: default first, `[pattern]`
  when guarded, left out when refused. Verify by opening a published
  snap (the user runs it with their credential), and anonymously by
  checking that the header has no tracks part.
- [x] 4.3 Update browse's help and the README and skill text for
  `--search` and the tracks header. Verify with `idiot store browse
  --help`.
- [x] 4.4 In `tests/bare-host.d/store`, check that an anonymous `idiot
  store browse --search hello --tsv` has rows for `hello`. Verify with a
  bare-host run.
- [x] 4.5 Run `make check`, then commit `feat(store): browse search
  results and show tracks`.

## 5. Before archiving

- [x] 5.1 (Rebased on the main spec after store-metrics and store-components were archived.) Whichever of `store-metrics` (Credential for store queries) and `store-components` (Exploring a store) was archived first, rebase the matching MODIFIED requirement here on the main spec so their additions survive, before `openspec archive`
