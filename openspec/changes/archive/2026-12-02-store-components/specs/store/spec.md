## MODIFIED Requirements

### Requirement: Checking a snap's availability
`idiot store check <snap>` SHALL determine whether the credential can
download `<snap>` from the active store (`UBUNTU_STORE_ID`, else the global
store) for the target architecture (`UBUNTU_STORE_ARCH`, else the host's)
and channel (`--channel <channel>`, default `stable`). It SHALL look the
snap up as snapd does (sending the store ID), try the download both
anonymously and with the credential, reading only the response status and
never the snap itself, and read the account's roles in the active store.
It SHALL also check the credential offline (expired, missing
`package_access`, base64 padding snapd can't read, paired with another
store). It SHALL print a report on stderr: one line per check (`✓` fine,
`!` worth knowing, `✗` the problem) followed by a conclusion naming the
cause and what to do. It SHALL exit 0 when the credential can download the
snap and 1 otherwise. Without an active credential it SHALL check anonymous
access only, and say so.

`idiot store check <snap> <component>` and `idiot store check
<snap>+<component>` SHALL check a component of the snap as well. After the
snap's own checks pass, it SHALL check:
- that the component is released with the snap's revision in that channel
  and architecture (with its revision and version);
- that it can be downloaded, anonymously and with the credential, reading
  only the response status;
- that the store serves the `snap-resource-revision` and
  `snap-resource-pair` assertions snapd needs to install that component
  revision with that snap revision.

When the component is missing, the conclusion SHALL name the channels with
that component for the target architecture or, failing that, the
components the snap has anywhere (or that it has none). It SHALL exit 0
only when both the snap and the component can be downloaded and both
assertions exist. Nothing SHALL be downloaded and nothing SHALL be written
to stdout.

#### Scenario: Downloadable
- **WHEN** the active credential can download `ce-dummy` from the active store for the target architecture
- **THEN** the report ends with a `✓` conclusion and the command exits 0

#### Scenario: Not a member of the store
- **WHEN** `ce-team-test` is active, the snap can't be found or downloaded, and the account has no role in `ce-team-test`
- **THEN** the conclusion says the account isn't a member of `ce-team-test`, to ask a store admin to add it, and the command exits 1

#### Scenario: Not released for the target
- **WHEN** the snap exists in the store but has no revision for `arm64` in `latest/stable`
- **THEN** the conclusion says so and lists the channels that do have an `arm64` revision

#### Scenario: Credential snapd can't read
- **WHEN** the active credential has base64 padding
- **THEN** the report has a `✗` line saying snapd would download anonymously, and suggests `idiot auth use <name>`

#### Scenario: Only anonymous access
- **WHEN** no credential is active and the snap is public
- **THEN** the report says only anonymous access was checked and the command exits 0

#### Scenario: Component available
- **WHEN** the user runs `idiot store check idiot+vm --channel edge` and `latest/edge` has a `vm` component for the target architecture, both assertions exist, and it can be downloaded
- **THEN** the report has `✓` lines naming the `vm` component's revision and version, its download and its assertions, and the command exits 0

#### Scenario: Component only in other channels
- **WHEN** the user runs `idiot store check idiot vm` and `latest/stable` has no `vm` component for the target architecture but `latest/edge` and `latest/beta` do
- **THEN** the conclusion says `vm` isn't released with the snap in `latest/stable` and names `latest/edge` and `latest/beta`, and the command exits 1

#### Scenario: Unknown component
- **WHEN** the user runs `idiot store check idiot nope` and no channel has a `nope` component
- **THEN** the conclusion lists the components the snap does have, and the command exits 1

#### Scenario: Missing pair assertion
- **WHEN** the component is released but the store has no `snap-resource-pair` for that component revision and snap revision
- **THEN** the report has a `✗` line saying snapd would refuse to install it, and the command exits 1

#### Scenario: Snap not downloadable
- **WHEN** the user runs `idiot store check ce-dummy+extra` and the snap itself isn't released for the target architecture
- **THEN** the conclusion is about the snap, as without a component, and the component isn't checked

### Requirement: Channel map
`idiot store channels <snap>` SHALL print on stdout the snap's channel map
in the active store, as the credential sees it: one row per channel
(`<track>/<risk>`, and branch when present) with each architecture's
revision and version. The target architecture (`UBUNTU_STORE_ARCH`, else
the host's) SHALL be highlighted on a terminal, and `--arch <arch>` SHALL
show only that architecture. `--tsv` SHALL print one tab-separated row per
channel and architecture: channel, architecture, revision, version,
release time. A snap the store doesn't show SHALL fail with a message
suggesting `idiot store check <snap>`.

`--components` SHALL show the snap's components instead:
- on a terminal, for the target architecture (or `--arch`): one row per
  channel with the snap's revision and one column per component holding
  the component's revision and version, `-` where that channel's revision
  has none;
- with `--tsv`: one row per channel, architecture and component, with the
  channel, architecture, snap revision, component name, component type
  (for example `kernel-modules`), component revision, component version
  and component creation time, for every architecture unless `--arch`
  is given.

Without `--components`, stdout SHALL be exactly what it was before
components existed, and, when the snap has components, stderr SHALL name
them and suggest `--components`. A snap with no components SHALL fail
under `--components`, saying it has none.

#### Scenario: Channel map with the target highlighted
- **WHEN** `UBUNTU_STORE_ARCH` is `arm64` and the user runs `idiot store channels ce-dummy`
- **THEN** stdout lists each channel's revisions per architecture with the `arm64` column highlighted

#### Scenario: Machine-readable map
- **WHEN** the user runs `idiot store channels ce-dummy --tsv | grep arm64`
- **THEN** each line is a channel, `arm64`, a revision, a version and a time, separated by tabs, with no colour

#### Scenario: Snap not visible
- **WHEN** the store doesn't show `nope` to the credential
- **THEN** the command fails with a message suggesting `idiot store check nope`

#### Scenario: Components per channel
- **WHEN** the user runs `idiot store channels idiot --components` on an amd64 host
- **THEN** stdout has one row per channel with the amd64 snap revision and a column per component (`core`, `vm`, …) with its revision and version, `-` where a channel's revision lacks it

#### Scenario: Machine-readable components
- **WHEN** the user runs `idiot store channels idiot --components --tsv --arch arm64`
- **THEN** each line is a channel, `arm64`, the snap revision, a component name, its type, its revision, its version and its creation time, separated by tabs, with no colour

#### Scenario: The default map is unchanged
- **WHEN** the user runs `idiot store channels idiot --tsv` for a snap with components
- **THEN** stdout has the same five columns as for a snap without components, and stderr names the components and suggests `--components`

#### Scenario: No components
- **WHEN** the user runs `idiot store channels ce-dummy --components` and no revision in its channel map has components
- **THEN** the command fails saying `ce-dummy` has no components

### Requirement: Exploring a store
`idiot store browse [<snap>...]` SHALL open an fzf explorer of the active
store's snaps. Without snap names, the list SHALL be the one `idiot store
snaps` prints for the same store and credential, with the same
partial-list note on stderr. With snap names, it SHALL explore those
snaps instead, read as the credential sees them (anonymously without
one). The preview of a highlighted snap SHALL show its publisher,
visibility and type and its channel map, one row per channel with each
architecture's revision and version, the target architecture
(`UBUNTU_STORE_ARCH`, else the host's) highlighted, and, when any of its
revisions has components, the component names with each channel's
component revisions for the target architecture. Enter on a snap SHALL
open it: one row per channel and architecture of its channel map, then
one row per revision when the revision history is available. The preview
of a row SHALL show the revision's version, architectures, base,
confinement, grade, epoch, size, SHA3-384 and, with the history, its
upload time, status and every release of it, and for a channel row, the
components released with that revision in that channel (name, type,
revision, version and size). Escape in an opened snap SHALL go back to
the snap list, and Escape in the snap list SHALL exit 0 printing
nothing. Enter on a row SHALL print on stdout the snap name, channel (`-`
for a revision row), architecture (comma-separated for a revision row)
and revision, tab-separated, and exit 0. A snap the store doesn't show
SHALL be listed as not visible, with a preview suggesting `idiot store
check <snap>`. Each snap's data SHALL be fetched from the store at most
once per run, and nothing fetched SHALL be kept after the command exits.

#### Scenario: Picking a revision
- **WHEN** the user runs `idiot store browse`, opens `ce-dummy`, and presses Enter on its `latest/edge` `arm64` row, revision 4
- **THEN** stdout is `ce-dummy`, `latest/edge`, `arm64` and `4`, tab-separated, and the command exits 0

#### Scenario: Back to the list
- **WHEN** the user opens a snap and presses Escape
- **THEN** the snap list is shown again with the same query

#### Scenario: Cancelled
- **WHEN** the user presses Escape in the snap list
- **THEN** nothing is printed on stdout and the command exits 0

#### Scenario: Named snaps
- **WHEN** no credential is active and the user runs `idiot store browse hello core22`
- **THEN** the explorer lists `hello` and `core22` with their public channel maps

#### Scenario: Snap not visible
- **WHEN** the user runs `idiot store browse nope` and the store doesn't show `nope`
- **THEN** `nope` is listed as not visible and its preview suggests `idiot store check nope`

#### Scenario: Partial list noted
- **WHEN** the account is a viewer of the active store and runs `idiot store browse`
- **THEN** the list holds only the snaps it publishes or collaborates on there, and stderr says the list is partial as `idiot store snaps` does

#### Scenario: Components in the previews
- **WHEN** the user runs `idiot store browse idiot`, highlights `idiot`, then opens it and highlights its `latest/edge` `amd64` row
- **THEN** the snap preview lists its components with each channel's amd64 component revisions, and the row preview lists the components released with that revision with their type, revision, version and size

#### Scenario: Snap without components
- **WHEN** the user highlights `ce-dummy`, which has no components
- **THEN** its preview is the same as before, with no components section

### Requirement: Machine-readable exploration
`idiot store browse --tsv` SHALL print the filtered rows on stdout
instead of opening fzf, tab-separated with no colour: one row per snap,
channel and architecture (snap, channel, architecture, revision, version,
release time, type, base or `-`, confinement, publisher, `private` or
`public`), or with `--revisions` one row per revision (snap, revision,
version, architectures comma-separated, status, upload time, channels
comma-separated or `-`, base or `-`, confinement, grade), or with
`--components` one row per snap, channel, architecture and component
(snap, channel, architecture, snap revision, component name, component
type, component revision, component version), filtered by the same
channel-row filters. `--components` and `--revisions` SHALL NOT be
combined. Snaps the store doesn't show and refused histories SHALL be
reported on stderr only. Progress while fetching SHALL go to stderr.
Without a terminal on stdin and stderr, and without `--tsv`, the command
SHALL fail before contacting the store, saying to pass `--tsv`.

#### Scenario: Channel rows
- **WHEN** the user runs `idiot store browse ce-dummy --tsv | cut -f2,3,4`
- **THEN** each line is a channel, an architecture and a revision of `ce-dummy`'s channel map

#### Scenario: Revision rows
- **WHEN** the account publishes `ce-dummy` and the user runs `idiot store browse ce-dummy --revisions --tsv`
- **THEN** each line is one revision of `ce-dummy`, released or not, with its status and channels

#### Scenario: Component rows
- **WHEN** the user runs `idiot store browse idiot --tsv --components --channel edge`
- **THEN** each line is `idiot`, a `latest/edge` channel, an architecture, the snap revision and one component's name, type, revision and version

#### Scenario: Components with revisions refused
- **WHEN** the user runs `idiot store browse idiot --tsv --components --revisions`
- **THEN** the command fails saying the two don't go together, and contacts nothing

#### Scenario: No terminal
- **WHEN** the user runs `idiot store browse </dev/null`, without `--tsv`
- **THEN** the command fails saying to pass `--tsv`, and contacts nothing
