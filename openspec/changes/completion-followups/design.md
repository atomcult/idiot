# Design

## Context

`complete_words` in `share/complete.sh` walks the words and calls
`complete_values <command path> <key> <first positional>`. The key is an
option (`--cred`) or a position (`#1`). The word being completed isn't
passed: `_cp_filter` filters by it afterwards, and sorts (`sort -u`). So
the order of the cache files never reaches the shells. bash's
`complete -F` (no `-o nosort`), zsh's `compadd` (no `-V`) and fish all
sort again anyway.

`share/snapcache.sh` writes `snaps` and `channels/<snap>` per store with
`_snapcache_put` (temp file, then `mv`) under `umask 077`. The writers
never fail or print.

The store commands see components here:
- `store channels`: `idiot-store info --components` on every run.
  `component <channel> <arch> <snap rev> <name> …` lines, name in `$5`.
- `store browse`: `idiot-store channel-maps`, saved per snap as
  `map.<snap>`. `component <snap> <channel> <arch> <snap rev> <name> …`
  lines, name in `$6`.
- `store check <snap> <comp>`: `idiot-store probe --component`. It prints
  `components <a,b,…>` (`-` for none), the names across the whole
  channel map.

`store check` without a component, `store tracks` and `store metrics` see
no components.

## Goals / Non-Goals

**Goals:**
- Component completion without any new store call.
- A bounded cache that follows what the user works with.

**Non-Goals:**
- Components per channel or architecture: completion offers any
  component the snap has.
- Fetching a list of store categories for `store search --category`: it
  isn't known offline.
- Completing `store browse --status`: the store's revision statuses
  aren't a closed list idiot keeps.

## Decisions

**`complete_values` gets the word being completed as `$4`.**
Two cases need it:
- `store check:#1` with a `+` in the word: offer
  `<snap>+<component>` lines.
- Comma lists: keep the part up to the last comma as a prefix, and drop
  the items already in it.

`_cp_filter` still filters and sorts the result. This is simpler than a
second special case in `complete_words`, and keeps all values in one
table.

**Components go in `components/<snap>`, replaced on every answer.**
They sit beside `channels/<snap>`, with the same validation (the
snap-name awk in `_snapcache_names`, since snapd's component names follow
the same rule). Each of the three sources sees the snap's full component
list, so replacing is right. An empty answer removes the file, so a
component that was dropped doesn't keep completing.
`snapcache_set_components <snap>` doesn't add the snap to `snaps`: the
same commands record it there already.

**The cache keeps the most recent names first.**
`snapcache_add_snaps` writes:
1. the new names, in the order given;
2. then the old file;
3. de-duplicated keeping the first copy (`awk '!s[$0]++'`);
4. cut with `head -n 5000`.

A name seen again moves to the front. For pruning, the writer compares
the old list with the kept one. It removes `channels/<name>` and
`components/<name>` for each name that dropped off. Readers don't sort,
because `_cp_filter` does.

An existing cache is in alphabetical order. The first write after the
upgrade puts the new names in front of it, so nothing needs migrating.

**Comma lists are hard-coded beside the other fixed lists.**
`auth add --permissions` reads `STORE_PERMISSIONS` (`include creds.sh`,
its first column). `profile save --fields` reads `PROFILE_FIELDS`
(`include profiles.sh`). `prompt --format` uses the fields `cmd/prompt`
lists: they're in a command file, which completion can't source. So they
are copied, and a bare-host check compares them with `idiot prompt
--help`'s Fields. `store browse --arch` reads `STORE_ARCHES`. The kernel
lists come from `share/kernels/series` and `share/kernels/flavours`
(first column, skipping `#` lines).

## Risks / Trade-offs

- [A copied list drifts from its command (`prompt`'s fields, `members`'
  roles, `browse`'s confinements)] → Bare-host checks compare each with
  the command's own help or error text.
- [Pruning reads the old list once more on each write] → At most 5000
  short lines, on a host-side store command that has just made a
  network call.
- [bash splits words at `COMP_WORDBREAKS`] → Neither `+` nor `,` is in
  bash's default set, so `ce-kernel+w` and `a,b` reach `__complete` as
  one word. A user who adds them gets the shell's usual behaviour for
  any word break.
