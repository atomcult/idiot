# Design

## Context

**How idiot reads a snap today.** idiot-store asks the device API's
`/v2/snaps/info/<snap>` for a fixed list of fields:
- `INFO_FIELDS` in `src/store/query.rs`, for `info` and `probe`, which
  `store channels`, `store check` and `share/assertion.sh` use;
- `MAP_FIELDS` in `src/store/explore.rs`, for `channel-maps`, which
  `store browse` uses.

It prints tab-separated lines that sh filters by their first field
(`channel`, `snap`, `release`, …). Neither list includes `resources`, so
idiot never sees a revision's components.

**Where snapd gets components** (the upstream snapd source, `store/`):
- `store.go:319`:
  `InfoFields = StructFields(storeSnap, "snap-yaml", "integrity")`. That
  is every `storeSnap` field except those two, and `storeSnap`
  (`details_v2.go:61`) has `Resources []storeResource
  json:"resources"`. So snapd's own info call asks for `resources`.
- `details_v2.go:121-126`: `storeInfoChannelSnap` embeds `storeSnap`, so
  every channel-map entry of an info answer has the requested fields,
  `resources` included.
- snapd reads them only from the first entry, and only when `snap-yaml`
  is absent (`details_v2.go:364-366`, `addComponents`). That is a choice
  of snapd's, not a limit of the API.
- The install and refresh path: `store_action.go:52-54`
  (`RefreshOptions.IncludeResources`) and `:571-575` add `resources` to
  the `/v2/snaps/refresh` action's fields. The results are copied into
  `SnapResourceResult` (`:735-751`).
- `store/tooling/tooling.go:214,418` (image building and `snap
  download`) passes `IncludeResources: true`.
- **The answer:** components come from both. The refresh action is what
  snapd installs from. The info endpoint answers for every channel at once
  when asked for `resources`.
- **A resource** (`details_v2.go:81-89`): `download` (`url`, `size`,
  `sha3-384`), `type` (`component/<kind>`, for example
  `component/kernel-modules`), `name`, `revision`, `version`, `created-at`
  and `description`.

**The assertions.** `src/store/assertion.rs` already knows the two
component assertions, so `idiot assertion fetch` can get them today:
- `snap-resource-revision`: snap-id, resource-name and
  resource-sha3-384, optionally with provenance;
- `snap-resource-pair`: snap-id, resource-name, resource-revision and
  snap-revision, optionally with provenance.

## Goals / Non-Goals

**Goals:**
- One request per snap still gives every channel's components: no
  per-channel calls.
- Every stdout format that exists today is unchanged, byte for byte.
- `store check` answers "why won't `snap install snap+comp` work" with
  the same evidence snapd would need.

**Non-Goals:**
- Downloading components, or side-loading them (`--chain` for a
  component, or `vm install snap+comp`). That is a natural follow-up, not
  this change.
- Components in the revision history (`--revisions`, rows for revisions
  not released). The dashboard releases data idiot reads has no
  resources that we know of.
- Checking assertion signatures. `store check` asks only whether the
  store serves the assertions; `idiot assertion show` verifies them.
- Selecting components by name in `assertion fetch` (`assertion fetch
  snap-resource-pair <snap> <comp>`). That could be a later convenience.

## Decisions

**1. Components come from the info endpoint, with the refresh action as
a fallback.**
- *Why:* info with `resources` added gives every channel and
  architecture in one call, and is the call idiot already makes. The
  refresh action needs one request per architecture (it is sent with a
  `Snap-Device-Architecture` header) and an install action per channel.
- *The open fact:* snapd only shows that the field is requested and that
  every entry can carry it, not that the store fills it for every entry.
  So the first task records a live, anonymous answer for a public snap
  with components (for example the `idiot` snap, or a kernel snap with
  components) and commits it as a fixture.
- *The fallback:* if entries other than the first come back without
  `resources`, idiot-store gets them with one `/v2/snaps/refresh` POST
  per architecture. That POST has an `install` action per channel and
  `fields: ["resources", "revision"]`, snapd's own install path.
- *Recorded 2026-12-02:* the anonymous info answer for `pc-kernel`
  (204 channel-map entries) carried `resources` on all 48 entries whose
  revisions have components, not only the first, so the fallback isn't
  needed. The fixture is `info-components.json`.
- *Either way:* the lines idiot-store prints, and so everything in sh,
  stay the same.

**2. Components are asked for only when they are wanted.**
- `info` gets a `--components` flag that adds `resources` to its fields.
  `store channels` passes it under `--components` or to print the hint,
  and `store check` passes it when given a component.
- For the hint, `store channels` always passes `--components`. The extra
  bytes are small next to the snap's own download objects, and the
  alternative is a second request.
- `share/assertion.sh` keeps calling `info` without it.
- `channel-maps` (browse) always asks: the previews need the components,
  and browse fetches each snap once per run.

**3. The `component` line format.**
- `info --components`:
  `component\t<channel>\t<arch>\t<snap-rev>\t<name>\t<kind>\t<rev>\t<version>\t<created-at>`.
- `channel-maps`: the same after the snap name, plus
  `\t<size>\t<sha3-384>` (the row preview shows the size).
- `<kind>` is the type without its `component/` prefix, and empty fields
  become `-`, as in the other lines.
- Every sh reader already selects lines with `$1 == "channel"` (or
  `snap`, `release`, …), so the extra lines are ignored wherever they
  aren't wanted. The tasks include a grep of every reader to confirm
  that.

**4. `store channels`: a `--components` flag, not rows added by
default.**
- *Why:* components multiply the rows by channel × architecture ×
  component. A kernel snap with a dozen components would bury the channel
  map, which is what `store channels` is for. And the existing five-column
  `--tsv` is relied on by scripts and the skill.
- *Discovery:* the stderr hint tells users the components are there.
- The terminal view under `--components` pivots to channel × component
  for one architecture, since one architecture is what a component
  question is about. The TSV view keeps every architecture.
- *Rejected:*
  - a components block under the grid by default: it changes the default
    output, and is noisy for kernels;
  - a separate `store components` command: it would duplicate
    `channels`' options and lookups.

**5. `store check`: the component is a second word, and `snap+comp` is
accepted too.**
- `snap+comp` is what users type into `snap install`, so pasting it
  should work. Two words are what the rest of idiot's argument style
  reads naturally.
- The component checks run only after the snap's release and download
  checks pass. A component can't be installed without its snap, and
  saying so first keeps the conclusion about the real cause.

**6. `probe --component <name>` does the work in idiot-store.**
- It extends the existing probe lines:
  - `component found <name> <rev> <version> <kind>`, or `component
    missing <name>`;
  - `component-in <channel>`, once per other channel that has the
    component for that architecture;
  - `components <name>,<name>…`, the snap's components anywhere;
  - `component-download anon|auth <status>`, the download status only,
    from the resource's `download.url`, as with `download_status`;
  - `assertion snap-resource-revision found|missing` and `assertion
    snap-resource-pair found|missing`.
- The assertions are fetched by primary key through the existing
  assertion code. `snap-resource-revision` uses the resource's
  `sha3-384`, base64url-encoded as the store's assertion keys are.
- sh turns those lines into the `✓`/`✗` report, as it does for the snap.
- *Why the assertions are checked at all:* snapd fetches both before it
  installs a component from the store. A missing pair is exactly the case
  where the store "has" the component but `snap install` fails. Two GETs
  are cheap, and they need no new permission.

**7. browse.**
- `_channel_rows` and the existing TSV stay as they are.
- A new `_component_rows` reads the `component` lines.
- The snap preview adds a compact channel × component grid for the target
  architecture under the channel grid, only when there are any.
- `_preview_row` adds a "components" block for channel rows.
- `--tsv --components` prints `_component_rows` through the
  channel-row filters (`--arch`, `--channel`, …).

## Risks / Trade-offs

- **[The store fills `resources` only for the first entry.]** Decision 1's
  first task records a live fixture before any code depends on it. The
  fallback (the refresh action per architecture) is designed and keeps the
  same line format, so the sh side doesn't change.
- **[Larger browse answers.]** Each resource adds a download object to
  every entry. browse already fetches four snaps at a time, and the
  components only matter for snaps that have them. This is acceptable,
  and the tasks note the answer sizes for the fixture snap.
- **[Assertion keys.]** `snap-resource-revision`'s key is the resource's
  SHA3-384, base64url-encoded as other `*-sha3-384` keys are. A fixture
  test pins the encoding against a recorded assertion.
- **[A store that doesn't support components.]** A dedicated store may
  not serve the component assertions. Then the report shows `✗` lines
  for them and the check exits 1. That is what snapd would hit, so it is
  the right answer, not a false alarm.

## Migration Plan

Nothing to migrate: new flags and new line types only. A rollback
removes the flags. Any script using `--components` would break, but no
existing output changes.

## Open Questions

- Which public snap makes the best permanent fixture. The `idiot` snap
  itself is best if it is public with components in a channel by then;
  otherwise a kernel snap with components. The fixture is trimmed the way
  `info-pc-kernel.json` was.
