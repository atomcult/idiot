# Proposal

## Why

Tab completion has a few gaps left over from the first version:
- `store check <snap>+` offers nothing, though `store channels` already
  gets the snap's component names from the store on every run.
- Some options with a fixed set of values offer nothing, or offer file
  names: `store members --role <TAB>` lists the files in the current
  directory.
- The snap cache keeps the first 5000 names in alphabetical order. Once a
  store has that many, a newly seen `zz-…` name is never recorded, and
  an `aa-…` name seen once years ago is never dropped.

Separately, the spec's "What completes" requirement has grown to one long
block (`openspec validate --strict` notes every requirement in the spec
is over 500 characters), which makes it hard to change one part of it.

## What Changes

- **The spec is split, with no change in behaviour:**
  - "What completes" becomes subcommands and options; the fallback
    rules; values from saved state; fixed values; and the snap cache's
    snaps and channels.
  - "The snap cache" becomes what is recorded; where (per store, only
    what the store answered); and how (best-effort, private, read-only
    for completion).
  - Every existing scenario moves to exactly one of them, unchanged.
    It is a REMOVED plus ADDED delta: a MODIFIED requirement can't drop
    scenarios.
- **Components complete:**
  - `store check <snap>+<TAB>` offers `<snap>+<component>` for the
    components recorded for that snap, and `store check <snap> <TAB>`
    offers the component names. Today the second position offers
    files.
  - `store channels`, `store browse` and `store check` (with a
    component) record the snap's component names, next to its
    channels. The answer replaces what was recorded, so a snap whose
    components are gone has none recorded.
- **Fixed values complete:**
  - `store members --role`: `admin`, `review`, `view`, `access` (today:
    files).
  - `store browse --confinement`: `strict`, `classic`, `devmode`.
  - `store browse --type`: `app`, `base`, `gadget`, `kernel`, `snapd`,
    `os`.
  - `kernel --series`, `kernel --flavour` and the kernel's second word
    (its flavour): the bundled series and flavour lists (today: files
    for `--series` and the second word).
  - `inspect state --name`: the VMs, as the spec already says for
    `--name` (today: files).
- **Comma-separated lists complete their last item:**
  `auth add --permissions` (the permissions idiot knows),
  `profile save --fields`, `prompt --format` and `store browse --arch`.
  `--permissions package_access,pack<TAB>` offers
  `package_access,package_manage` and the others starting `pack`, leaving
  out items already in the list.
- **Values idiot can't know offer nothing, not files:**
  `store browse --name` and `--search`, `prompt --separator`, `example
  --tag` and `--subdir`, `assertion new --from-store`, `vm --ssh-port`.
- **The snap cache keeps the most recently seen names:** a name the store
  answered with goes to the front of the list, and the oldest drop off
  past 5000. The channels and components recorded for a dropped snap
  are removed with it. Completion output stays sorted.

`idiot __complete` prints different candidates in the cases above. That
is the only stdout change. No other command's stdout changes, and nothing
changes in the eval file. There are no new runtime dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `shell-completion`:
  - "What completes" and "The snap cache" are removed and split, with no
    change in behaviour, into "Subcommands and options", "Files, and
    values idiot can't know", "Values from idiot's state", "Fixed
    values", "Snaps and channels", "What the snap cache records", "Where
    the snap cache records" and "Recording is best-effort and private".
    Each old scenario is in exactly one of them. Each new requirement is
    under 500 characters.
  - New behaviour: "Fixed store and kernel values", "Comma-separated
    values", "Components", "A snap's channels and components in the
    cache" and "The snap cache's size"; the `inspect state --name` and
    "values idiot can't know" scenarios.

## Impact

- `share/complete.sh`: `complete_values` gets the word being completed
  (for `<snap>+` and comma lists), the new fixed lists, the components,
  and more names in the "nothing" list.
- `share/snapcache.sh`: `snapcache_set_components`,
  `snapcache_components`, and the new order and pruning in
  `snapcache_add_snaps`.
- `cmd/store/channels`, `cmd/store/browse`, `cmd/store/check`: record
  components.
- `tests/bare-host.d/complete`: the new values, the components, the
  eviction order, and a host-side `store channels` filling the cache
  that the confined `__complete` reads.
- `README.md` and `skills/using-idiot/references/commands.md`: what
  completes.
- `openspec/specs/shell-completion/spec.md`: its placeholder Purpose.
