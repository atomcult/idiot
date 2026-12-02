## ADDED Requirements

### Requirement: Searching the store
`idiot store search <term>` SHALL search the snaps the active store shows
(the global catalogue and, in a brand store, its own snaps) as the
credential sees them, anonymously without one. By default only the stable
risk SHALL be searched; `--all-risks` SHALL search every risk. `--category
<c>` SHALL limit the results to a store category, `--arch <arch>` SHALL
search for that architecture (default `UBUNTU_STORE_ARCH`, else the
host's), and `--private` SHALL search only the credential's private snaps,
failing without a credential. On a terminal, stdout SHALL be one aligned
row per result: name, version, publisher (with `✓` when the store verifies
the publisher) and summary, truncated to the terminal's width. `--tsv`
SHALL print, tab-separated with no colour: name, snap ID, publisher's
username, `verified` or `-`, version, channel, summary. `--json` SHALL print
one JSON array of objects with the same fields. `--pick` SHALL open the
results in fzf and print the chosen snap's name. A term containing a
character the store refuses (any of `` =&|><!(){}[]^"~*?:\/ ``) SHALL fail
before contacting the store, naming the character. No results SHALL print
nothing on stdout, say so on stderr and exit 0.

#### Scenario: Searching a brand store
- **WHEN** the active store is a brand store holding `acme-agent` and the user runs `idiot store search acme`
- **THEN** stdout lists `acme-agent` with its version, publisher and summary, together with any global snaps that match

#### Scenario: Machine-readable results
- **WHEN** the user runs `idiot store search hello --tsv | cut -f1,5`
- **THEN** each line is a snap name and its stable version, tab-separated, with no colour

#### Scenario: Picking a result
- **WHEN** the user runs `idiot store search hello --pick` and chooses `hello-world`
- **THEN** stdout is `hello-world` and the command exits 0

#### Scenario: Bad term
- **WHEN** the user runs `idiot store search 'foo*'`
- **THEN** the command fails saying the store doesn't accept `*` in a search, and contacts nothing

#### Scenario: Nothing found
- **WHEN** no snap matches `zzzqqq`
- **THEN** stdout is empty, stderr says nothing matched in the active store, and the command exits 0

### Requirement: A snap's tracks
`idiot store tracks <snap>` SHALL list the snap's tracks in the active
store. When the credential may read the snap's channel map on the
dashboard (its publisher or a collaborator, with `package_access`), each
track SHALL show its name, status, creation date, version-pattern
guardrail (`-` when none) and whether it is the default track, including
tracks with nothing released. Otherwise the tracks SHALL be those named in
the channel map the store shows the credential (anonymously without one),
with status, creation date and guardrail shown as `-`, and stderr SHALL
say the list is partial and why: no credential, a missing permission
(named as for other store queries), or not a collaborator. On a terminal
stdout SHALL be one aligned row per track, the default track first and
marked. `--tsv` SHALL print, tab-separated with no colour: track, status,
creation time, version pattern, `default` or `-`. `--json` SHALL print one
JSON object with `source` (`dashboard` or `public`) and `tracks`, an
array of objects with the same fields (`null` where unknown). A snap the
store doesn't show SHALL fail with a message suggesting `idiot store check
<snap>`.

#### Scenario: Publisher's view
- **WHEN** the account publishes `ce-dummy`, which has tracks `latest` (default) and `2.0` with guardrail `2.0.*`, and the user runs `idiot store tracks ce-dummy`
- **THEN** stdout lists `latest` first, marked default, then `2.0` with its status, creation date and `2.0.*`

#### Scenario: An empty track is listed
- **WHEN** the publisher's snap has a track `3.0` with no revision released in it
- **THEN** `idiot store tracks` lists `3.0` too

#### Scenario: Anonymous view
- **WHEN** no credential is active and the user runs `idiot store tracks hello --tsv`
- **THEN** each line is a track seen in `hello`'s public channel map followed by `-` fields, and stderr says the list is partial because no credential is active

#### Scenario: Snap not visible
- **WHEN** the store doesn't show `nope` to the credential
- **THEN** the command fails with a message suggesting `idiot store check nope`

## MODIFIED Requirements

### Requirement: Credential for store queries
`idiot store check`, `idiot store channels`, `idiot store list --account`,
`idiot store snaps`, `idiot store browse`, `idiot store metrics`, `idiot
store search` and `idiot store tracks` SHALL use the active credential, or the saved credential named by `--cred <name>`
for that call only, without changing any environment variable. They SHALL
fail with `credentials '<name>' not found` for an unknown name. A query
that needs a permission the credential lacks SHALL say which permission is
missing and name the saved credentials that have it (read offline from
each credential), or say that none does and how to create one (`idiot auth
add <name> --permissions …`). No query SHALL print, log or pass on a
command line any part of a credential, and all SHALL be host commands.

#### Scenario: Another credential for one call
- **WHEN** credential `work` is active and the user runs `idiot store snaps --cred ce-admin`
- **THEN** the query uses `ce-admin`, and afterwards `work` is still the active credential

#### Scenario: Missing permission named
- **WHEN** the active credential lacks `store_admin`, saved credential `ce-admin` has it, and the user runs `idiot store snaps` as an admin of the active store
- **THEN** stderr says the full list needs `store_admin` and suggests `idiot store snaps --cred ce-admin`

#### Scenario: Unknown credential
- **WHEN** the user runs `idiot store list --account --cred nope` and no credential `nope` is saved
- **THEN** the command fails with `credentials 'nope' not found` and contacts nothing

#### Scenario: Browsing with another credential
- **WHEN** credential `work` is active and the user runs `idiot store browse --cred ce-admin --tsv`
- **THEN** the snap list and channel maps are read with `ce-admin`, and afterwards `work` is still the active credential

#### Scenario: Metrics with another credential
- **WHEN** credential `work` is active and the user runs `idiot store metrics ce-dummy --cred publisher`
- **THEN** the metrics are read with `publisher`, and afterwards `work` is still the active credential

#### Scenario: Tracks with another credential
- **WHEN** credential `work` is active, `ce-pub` publishes `ce-dummy`, and the user runs `idiot store tracks ce-dummy --cred ce-pub`
- **THEN** the dashboard's tracks are read with `ce-pub`, and afterwards `work` is still the active credential

### Requirement: Exploring a store
`idiot store browse [<snap>...]` SHALL open an fzf explorer of the active
store's snaps. Without snap names, the list SHALL be the one `idiot store
snaps` prints for the same store and credential, with the same
partial-list note on stderr. With snap names, it SHALL explore those
snaps instead, read as the credential sees them (anonymously without
one). With `--search <term>`, it SHALL explore the snaps `idiot store
search <term>` finds for the same store, credential and architecture
instead, and SHALL refuse snap names alongside it. The preview of a highlighted snap SHALL show its publisher,
visibility and type and its channel map, one row per channel with each
architecture's revision and version, the target architecture
(`UBUNTU_STORE_ARCH`, else the host's) highlighted, and, when any of its
revisions has components, the component names with each channel's
component revisions for the target architecture. Enter on a snap SHALL
open it: one row per channel and architecture of its channel map, then
one row per revision when the revision history is available. When the
credential may read the snap's tracks on the dashboard, the opened snap's
header SHALL name its tracks, the default first, each with its guardrail
in brackets when it has one. The preview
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

#### Scenario: Exploring search results
- **WHEN** the user runs `idiot store browse --search hello --tsv | cut -f1 | sort -u`
- **THEN** each line is a snap `idiot store search hello --tsv` lists

#### Scenario: Search and names together
- **WHEN** the user runs `idiot store browse hello --search world`
- **THEN** the command fails with the usage line and contacts nothing

#### Scenario: Tracks in an opened snap
- **WHEN** the account publishes `ce-dummy`, with tracks `latest` (default) and `2.0` guarded by `2.0.*`, and opens it in the explorer
- **THEN** the opened snap's header names `latest` then `2.0 [2.0.*]`
