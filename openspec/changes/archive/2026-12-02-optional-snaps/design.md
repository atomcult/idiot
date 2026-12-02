## Context

The writer keeps the draft as records (`share/assertion.sh`: `as_put`,
`as_set_snap_field`). Three functions settle a snap's fields from the
store:
- `as_model_snap`, for a model snap;
- `as_vs_snap`, for a validation-set snap being added;
- `as_refresh_snap`, for a snap already in the draft when editing.

`as_model_snap` and `as_vs_snap` drop the snap and rebuild it, so today
they write `presence required` every time.

In sheet mode, the sheet edits the draft JSON and returns it with a
`snap <name> <channel> <new|changed>` line for each snap left to look up.
`as_sheet_fill` then calls those same functions. So anything the sheet
puts in the draft is overwritten by the lookup unless the functions
preserve it.

`as_essentials` prints `role name channel` lines, and
`as_model_essentials` proposes each one. Its optional-role form
(`gadget?`) is for classic models and has no default, which is not what
console-conf needs.

## Goals / Non-Goals

**Goals:**
- One presence syntax on `--snap` for both types.
- The sheet's choice of presence survives the store lookup.
- console-conf proposed the way Canonical's reference models list it.

**Non-Goals:**
- `modes` on model snaps, which stays editor-only.
- Components' presence.
- Changing an existing model when editing: console-conf is never added
  there.

## Decisions

**Presence after a comma, not a new option.**
`--snap <name>[=<channel>][,<presence>]` keeps one snap's settings in one
argument, the way `--snap` already works.
- A comma can't appear in a channel.
- `required`, `optional` and `invalid` can't be a bare channel: a bare
  risk is only `stable`, `candidate`, `beta` or `edge`, and anything else
  needs a `/`.
- So `=optional` with no comma is unambiguous.

The alternatives were `--optional <name>`, which splits one snap across
two options and needs ordering rules, and a `?` suffix, which the shell
globs.

**The lookup functions take the presence as an argument.**
`as_model_snap`, `as_vs_snap` and `as_refresh_snap` get a presence
argument: empty means "keep what the draft has, or the default".
- `as_given_snaps` passes what `--snap` gave.
- `as_sheet_fill` passes the presence the sheet returned. It reads that
  from the draft records before the snap is rebuilt.

The sheet's result line format doesn't change, so the shell and sheet
change independently.

**The essential-snap check runs before any lookup.**
- `snapd` and the base are recognised by name.
- The gadget and the kernel are recognised by `type`, which is known
  only after a lookup. For a snap being added, it is caught when the
  type arrives, before the record is written.
- `as_essentials`' default names (`pc`, `pi-kernel`…) are caught early,
  so the common mistake fails before the store is contacted.

**console-conf as a separate essentials line,** marked so it is optional
with a default: `extra console-conf 24/stable optional`.
`as_model_essentials` handles `extra` lines like a gadget, with the same
lookup and the same "no revision for the architecture" check. But:
- in plain mode, it accepts `none`;
- without a terminal, a missing revision is a note, not a failure;
- it skips the line under `--no-snap`, or when the model came from
  `--from`, `--from-store` or `edit`.

The track comes from the base, like the gadget's, because console-conf
publishes `24/` and `26/` tracks. `latest/stable` lags behind: it is
revision 79, the same as `24/stable`.

**`p` in the sheet edits the draft directly.**
Presence is not a store value, so unlike `id`, `type` and `revision` the
sheet sets it itself. `invalid` also removes `revision` from the draft
row. Going back to `required` leaves the snap with no revision ("any
revision"), which snapd accepts. The user can pick a channel to pin it.

## Risks / Trade-offs

- **console-conf may lack a revision for a niche architecture or a new
  base track.**
  → It is left out with a note on stderr. It is optional, so the model
  stays valid.
- **Scripts relying on new models having no console-conf will see it
  appear.**
  → `--no-snap console-conf`. It is called out in the README and the
  skill.
- **An essential gadget or kernel not under its default name** (a
  custom gadget) is only recognised after the lookup.
  → The writer still refuses it, before writing. `idiot assertion check`
  has the same rule as a backstop.
