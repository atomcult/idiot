# Design

## Context

Every `idiot store` query is a host-command sh front end over idiot-store,
which talks to the store and prints tab-separated records. sh turns those
records into tables, TSV or fzf input:

- `info` and `channel-maps` call `/v2/snaps/info` on api.snapcraft.io with
  `Snap-Device-Series: 16`, plus `Snap-Device-Store` when a brand store is
  active.
- `releases` calls the dashboard's `/api/v2/snaps/<name>/releases` and
  prints `refused permission <p>|not-collaborator|no-credential` when the
  credential may not read it.
- Every call goes through `send`, which adds the Authorization header and
  does the `macaroon-needs-refresh` retry, and through the shared
  rate-limit retry.

The two new data sources:

- **Search** is the device API's `GET /v2/snaps/find`, as snapd calls it
  (`store/store.go`, `Find`). Its query is:
  - `q` (the term); `fields`;
  - `architecture`;
  - `channel=stable`, unless `scope=wide` is asked for (snapd then sends
    no channel at all: v2 searches every risk by default, and refuses a
    `scope` parameter, as checked on 2026-12-02);
  - `category`;
  - `confinement` (`strict,classic`);
  - `private=true`, which needs auth.

  The reply is `{"results": [{"name", "snap-id", "snap": {…publisher,
  summary…}, "revision": {"version", "channel", …}}]}`, with `error-list`
  on failure. snapd refuses ``=&|><!(){}[]^"~*?:\/`` in a term before
  sending it, because the server treats those characters specially.
- **Tracks** come from the dashboard's `GET
  /api/v2/snaps/<name>/channel-map`, the endpoint `snapcraft list-tracks`
  uses. Its `snap` object has:
  - `default-track`;
  - `tracks[]` with `name`, `status`, `creation-date` and
    `version-pattern` (the guardrail; snapcraft notes that `pattern` is
    documented but `version-pattern` is what comes back).

  It needs the same publisher or collaborator access as `releases`.

## Goals / Non-Goals

**Goals:**
- Search and tracks through the same idiot-store patterns as the other
  queries: headers, refresh, refusal lines, rate limits and fixtures.
- Search results that feed straight into the existing explorer, with no
  second explorer.

**Non-Goals:**
- Creating tracks or editing guardrails. That is a store-admin write
  with a separate request flow.
- Search ranking, featured snaps, sections or categories listing. The
  `--category` value is passed through, unchecked.
- Caching search results between runs, which would be the same
  no-cache rule browse follows.

## Decisions

1. **Two new idiot-store subcommands, `find` and `tracks`.** They print:

   ```
   find:   result <name> <snap-id> <publisher> <verified|-> <version> <channel> <summary>
   tracks: source <dashboard|public>[ <why: no-credential|permission <p>|not-collaborator>]
           track <name> <status|-> <created|-> <version-pattern|-> <default|->
   ```

   Summaries and versions have tabs and newlines replaced by spaces, so
   each record stays one line.
   - **Why Rust:** it is a new HTTP endpoint with JSON replies. The
     credential handling, the refresh retry and the brand-store headers
     already live in idiot-store, and sh can't parse JSON (there is no
     python3 or jq on the host).
   - **Alternative considered:** extend `info` with a `--find` mode.
     Rejected because the replies and records differ, and one command
     per record type matches the rest of idiot-store.

2. **The tracks fallback lives in idiot-store, not sh.** `tracks` tries
   the dashboard first, with a credential. On a refusal, or with no
   credential, it calls `/v2/snaps/info` as `info` does, collects the
   distinct track part of each channel, and prints `source public <why>`.
   - That way one call yields one answer, and `--json` can say which
     source it used.
   - The default track in the fallback is taken from the info reply's
     `default-track` when the store sends it (see Open Questions).
     Otherwise `latest` is marked default only when it is present and no
     other track is named as the default.

3. **The sh commands are thin, like `store channels`:**
   - `cmd/store/search` validates the term's characters before calling
     idiot-store, so a bad term contacts nothing.
   - It sorts nothing. The store's ranking is kept.
   - It formats the table with awk at `$(tput cols)` width, or 100
     without a terminal.
   - `--json` is built in sh from the TSV records with a small escaping
     awk, the same approach as the other `--json` outputs. That lets the
     record format stay the only contract with idiot-store.
   - `--pick` uses `pick` from `share/fzf.sh`, the same as `store snaps
     --pick`.

4. **`browse --search <term>` replaces the snap list's source and
   nothing else.** The names it explores come from `find`'s `result`
   lines, then go through the same `channel-maps` fetch as named snaps.
   - Filters, previews, `--tsv` and `--revisions` behave as they do for
     named snaps.
   - This is the decided answer to "should search open fzf": `store
     search` prints by default, `--pick` picks a name, and the full
     explorer is `browse --search`. That reuses the explorer instead of
     building a second one.

5. **The opened snap's tracks come with the history fetch.** `releases`
   gains trailing `track …` and `default-track <name>` lines, read from
   the channel-map endpoint in the same process.
   - The opened snap's history fetch already happens once, and the
     refusal already covers both endpoints, so browse adds no new call
     site or cache file.
   - The header becomes, for example, `ce-dummy: channel map, then
     revisions · tracks: latest, 2.0 [2.0.*]`.
   - When the history is refused, the tracks line is left out. The
     public channel names already show in the rows.
   - **Alternative considered:** a separate `tracks` call per opened
     snap. Rejected: it is an extra request, an extra cache file and the
     same permission.

6. **Credentials are handled as today.** The credential file is read by
   idiot-store from `--file` (`query_cred`). Nothing credential-derived
   appears in argv, stdout or the records, and nothing is written to
   disk except browse's existing per-run temp dir, which is mode 0700
   and removed on exit.

## Risks / Trade-offs

- **[Risk]** The find endpoint's field names for publisher verification
  (`publisher.validation`: `verified` or `starred`) may differ between
  store versions. **Mitigation:** treat anything but `verified` as `-`,
  and cover it with a fixture captured from the real store during
  implementation.
- **[Risk]** A brand store's search may not include global snaps,
  depending on the store's inclusion settings. **Mitigation:** the
  output is whatever the store returns with that store's header. The
  spec says "the snaps the active store shows", so nothing promises the
  global catalogue.
- **[Trade-off]** The public fallback for tracks can't show empty
  tracks, guardrails or status. **Mitigation:** the partial note on
  stderr says why, and names the permission or `--cred` that would show
  everything.
- **[Risk]** Search is rate-limited like any other call. **Mitigation:**
  it is one request per run; browse fetches search results once and then
  reuses the existing bounded channel-map fan-out.

## Open Questions

Answered on 2026-12-02 (anonymous requests): every `/v2/snaps/info`
answer carries `default-track` whatever `fields` asks for, null when the
snap has none (`hello`, `pc-kernel`) and set otherwise (`node`: `24`,
`lxd`: `6`). The public fallback uses it, and `latest` only when it is
null. Fixture: `info-default-track.json`.

Checked with the user's credential on 2026-12-02: the dashboard's
channel map for `helix` (one track, `latest`) has `default-track: null`
and the track's `status: default`. A null default-track now falls back
to the track whose status is `default`, then `latest`. None of the
user's snaps has a second track or a guardrail, so those are covered by
the synthetic fixture only.

- Does `/v2/snaps/info` return `default-track` for an anonymous caller,
  and which `fields` value asks for it? This only affects how well the
  public fallback marks the default track. The first idiot-store task
  checks it against the real store and records a fixture either way.
