# Tasks

## 1. Components in idiot-store's info and channel-maps

- [x] 1.1 Record a fixture: with the user's go-ahead, make an anonymous `/v2/snaps/info/<snap>?fields=revision,version,download,resources` request for a public snap with components in more than one channel (the `idiot` snap if public, else a kernel snap with components). Trim it as `info-pc-kernel.json` was and save it as `src/testdata/store/info-components.json`, with a line in the fixtures README. Verify, by reading the fixture, whether channel-map entries other than the first carry `resources`. Note the answer in design.md Decision 1, and say whether the fallback is needed.
- [x] 1.2 (Not needed: every entry carried its resources.) If 1.1 shows entries without `resources`: record a `/v2/snaps/refresh` answer (an install action per channel, with `resources`) as `refresh-components.json`, and plan 1.3 on it instead. Verify the fixture holds every channel's resources.
- [x] 1.3 Parse `resources` into a `Component` list per `Channel` (name, kind without the `component/` prefix, revision, version, created-at, size, sha3-384) in `src/store/query.rs`. Verify with a unit test over `info-components.json` that checks two channels' components and an entry with none.
- [x] 1.4 Add `info --components` (adds `resources` to the fields and prints a `component` line per channel component, as in design Decision 3), and add `resources` to `MAP_FIELDS` with `component` lines in `channel-maps`. Verify with unit tests of the line formats (`-` for empty fields). Verify that `info` without the flag prints byte-for-byte what it did, by a test against the existing `info.json`.
- [x] 1.5 Grep every reader of `info` and `channel-maps` output (`cmd/store/*`, `share/assertion.sh`, anything else the grep finds) and confirm each one selects by its first field, so `component` lines are ignored. Verify by listing the readers in the commit message.
- [x] 1.6 Run `make check`, then commit: `feat(store): read snap components from the channel map`.

## 2. `idiot store channels --components`

- [x] 2.1 Add `--components` to `cmd/store/channels`. The terminal view (design Decision 4) has one row per channel with the snap revision and one column per component holding "revision version", `-` where a channel has none, for the target architecture or `--arch`. Under `--tsv`, one row per channel, architecture and component: channel, arch, snap revision, name, kind, revision, version, created. A snap with no components fails with "<snap> has no components". Verify with the user against the live store, and check that the awk output for a saved `info --components` output of the fixture is right.
- [x] 2.2 Without `--components`, print a stderr hint when components exist ("<snap> has components: a, b — idiot store channels <snap> --components"), leaving stdout untouched. Verify that `idiot store channels <snap> --tsv 2>/dev/null` matches the output before the change, for a snap with and without components.
- [x] 2.3 Update the help, README (the store channels example), `skills/using-idiot/references/commands.md` and the SKILL.md tasks table (the "What's in a store" row). Verify that the help's TSV column list matches the output.
- [x] 2.4 Run `make check`, then commit: `feat(store): channels --components`.

## 3. `idiot store check` for a component

- [x] 3.1 Add `probe --component <name>` in idiot-store: the component's lines, the other channels with it, the snap's components, the download status anonymously and with the credential, and whether `snap-resource-revision` (by the resource's SHA3-384 in base64url) and `snap-resource-pair` (snap-id, name, component revision, snap revision) are served, all as in design Decision 6. Verify with unit tests over the fixture and a recorded or synthetic pair of assertions. One of those tests pins the hex-to-base64url key encoding.
- [x] 3.2 Accept `<snap> <component>` and `<snap>+<component>` in `cmd/store/check`, reject a third word and an empty component, and update the usage line. Verify in `tests/bare-host.d/store`, offline: the usage errors, and that `idiot store check a+b --cred nope` fails on the credential, not the parsing.
- [x] 3.3 Turn the probe lines into the report: `✓`/`✗` lines for the component's release, download and the two assertions, plus conclusions for released elsewhere (naming the channels), unknown (naming the snap's components, or "has no components"), not downloadable, and an assertion missing ("snapd would refuse to install it"). The component is checked only after the snap passes. Verify against the live store with the user, for one component that is available and one that isn't.
- [x] 3.4 Update the help, README (the store check section), `references/commands.md` and SKILL.md. Verify that the documented `store check snap+comp` example runs as written.
- [x] 3.5 Run `make check`, then commit: `feat(store): check a snap's component`.

## 4. Components in `idiot store browse`

- [x] 4.1 Add `_component_rows` and, in `_preview_snap`, a channel × component grid for the target architecture under the channel grid, shown only when the snap has components. Verify by running the preview entry point (`browse __preview snap …`) on a cached map built from the fixture: a snap with components shows the grid, and `ce-dummy` doesn't.
- [x] 4.2 In `_preview_row`, add a "components" block for channel rows (name, kind, revision, version, size). Verify the same way for a `latest/edge` row.
- [x] 4.3 Add `--tsv --components` (snap, channel, arch, snap revision, name, kind, revision, version) through the channel-row filters, and refuse it with `--revisions` before contacting the store. Verify in `tests/bare-host.d/store`, offline, that the combination is refused. Verify against the live store with the user that `--tsv` alone is unchanged.
- [x] 4.4 Update browse's help, the README's browse section and `references/commands.md`. Verify that the help lists the new TSV columns in order.
- [x] 4.5 Run `make check`, then commit: `feat(store): components in store browse`.

## 5. Integration

- [x] 5.1 Run `tests/bare-host` with the snap (`--image local:8257342f834e`, and the 26.04 default), and verify that every store check passes, the new offline ones included.
- [x] 5.2 With the user, against the live store, run `idiot store channels idiot --components`, `idiot store check idiot+vm --channel edge` and `idiot store browse idiot` on a terminal. Verify that for one channel they show the same component revisions as the raw info answer for that snap.
  - Done anonymously on 2026-12-02: channels, check (idiot+vm in edge, pc-kernel+nouveau-ko in 26.04/stable) and the browse previews (run through `__preview`, not an fzf session) match the raw info answer (idiot latest/edge amd64: every component at revision 9).

## 6. Before archiving

- [x] 6.1 (Archived before store-search-tracks: nothing to rebase.) If `store-search-tracks` was archived first, rebase this delta's MODIFIED "Exploring a store" on the main spec (keep `browse --search` and the tracks line) before `openspec archive`
