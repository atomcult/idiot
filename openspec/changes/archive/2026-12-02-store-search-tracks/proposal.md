# Proposal

## Why

idiot can show a snap you already know about (`store channels`, `store
browse <snap>`), but it can't find one. `store snaps` lists only a brand
store's own snaps, not the global catalogue the brand store also serves.
It also can't show a snap's tracks: what exists, which track is the
default, and the version pattern each track's guardrail allows. Tracks
show up only indirectly, as channel names, and a track with nothing
released in it doesn't show up at all. Today both answers need snapcraft
(`snapcraft list-tracks`) or the web dashboard.

## What Changes

- **New `idiot store search <term>`** (host command). It searches what
  the active store shows, using the same `Snap-Device-Store` header as
  the other queries, so a brand store's own snaps are included. Each
  result has:
  - name, publisher (✓ when verified) and summary;
  - the latest version and the channel it comes from (stable by
    default; `--all-risks` searches every risk).

  Options:
  - `--category <c>`, `--arch <arch>` (default: the target arch) and
    `--private` (the credential's private snaps);
  - `--tsv`, `--json` and `--pick`.

  On a terminal it prints an aligned table. `--pick` chooses a result in
  fzf and prints its name.
- **New `idiot store tracks <snap>`** (host command). It lists the
  snap's tracks: name, status, creation date, version-pattern guardrail
  and whether it is the default track.
  - It reads the dashboard's channel map when the credential may (the
    publisher or a collaborator, `package_access`).
  - Otherwise it falls back to the tracks named in the public channel
    map, and says so on stderr. That fallback has names only, with `-`
    for everything else.
  - Options: `--tsv` and `--json`.
- **`idiot store browse --search <term>`** explores the search results
  instead of the store's own snap list. It has the same filters and
  `--tsv` as the rest of browse.
- **The browse explorer shows tracks.** When a snap is opened, its
  header line names its tracks (default first, guardrails in brackets).
  They are fetched once, together with the revision history, and only
  when the credential may read them.
- **idiot-store gets two read-only subcommands:**
  - `find`: `result …` lines, or `refused …`;
  - `tracks`: a `source dashboard|public` line, then `track …` lines,
    or `refused …`.
  Both send the same headers and do the same refresh-and-retry as the
  other queries.
- **What they write:**
  - stdout carries only the data asked for: the table, the TSV or JSON
    rows, or the picked name.
  - Messages, the fallback note and errors go to stderr.
  - Nothing is queued in the eval file.
- **Runtime dependencies:** nothing new. The commands use idiot-store,
  already in the snap's `helpers` part, and fzf, already bundled, for
  `--pick` and browse.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `store`:
  - adds two requirements: "Searching the store" and "A snap's tracks";
  - "Credential for store queries" now covers `store search` and
    `store tracks`;
  - "Exploring a store" gains `--search`, including with `--tsv`, and
    the tracks line in an opened snap.

## Impact

- **New commands:** `cmd/store/search`, `cmd/store/tracks`.
- **Changed:** `cmd/store/browse` (`--search`, the tracks header) and
  `cmd/store/help`.
- **idiot-store:**
  - new `src/store/find.rs` and `src/store/tracks.rs`, with fixtures in
    `src/testdata/`;
  - new `find` and `tracks` subcommands in `src/main.rs` and
    `src/cmd/query.rs`.
- **Docs:** README; `skills/using-idiot/SKILL.md` (Tasks table) and
  `references/commands.md`.
- **Tests:** `tests/bare-host.d/store` (anonymous search and public
  tracks against the real store).
- **Doctor:** nothing new to check. The commands need only idiot-store,
  which doctor already checks.
