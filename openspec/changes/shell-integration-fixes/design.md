## Context

Every writer to the eval file goes through `share/common.sh`:
- `emit_export` writes `export VAR=<value>`;
- `emit_unset` writes `unset VAR` or `set --erase VAR` (no value);
- `emit_handoff` writes one quoted command line.

All values go through `shell_quote`, which closes the quote around each
`'` (`'\''`). That is right for sh, and fish reads `'\''` the same way
(outside quotes `\'` is a literal `'`). The difference is the backslash:
inside fish's single quotes `\\` is one backslash and `\'` is a quote. A
lone `\` before any other character is kept in both.

`cmd/init` uses `shell_quote` for three things fish reads: the
`set -gx` exports, and the command path in the `idiot` function and in
`__idiot_complete`.

The wrapper deletes the eval file and runs the handed-off line without
`IDIOT_EVAL_FILE` in its environment. That is how the dispatcher's
`doctor` branch tells the confined run from the host-side run.

## Goals / Non-Goals

**Goals:**
- One place that knows how each shell reads a quoted word.
- Counting and the expiry warning happen once per command the user typed.

**Non-Goals:**
- Changing how bash or zsh output is quoted.
- Clearing other variables a snap shell may carry into a source
  integration (`IDIOT_ACTIVE_CRED`, `UBUNTU_STORE_*`): they name state,
  and the source install says so when that state isn't there.
- `FORCE_COLOR` from a leading `idiot --color run …` still reaches the
  tool. That is the user asking for colour.

## Decisions

**A fish quoter, chosen by the reading shell.** `fish_quote` wraps the
value in `'…'` and escapes `\` as `\\` and `'` as `\'` (one `sed`, the
backslash first). `eval_quote` picks `fish_quote` when `IDIOT_SHELL` is
`fish` and `shell_quote` otherwise. `emit_export` and `emit_handoff` call
`eval_quote`; `shell_quote` keeps its other callers, all of which build sh
code (`require`'s functions, pkg launchers, `sh -c` snippets). `cmd/init`
picks the quoter from its argument, not `IDIOT_SHELL`, because the shell
loading it may not have one yet.
- The alternative was fish's double quotes. They expand `$`, so they need
  more escaping, not less.

**The source integration clears the snap's, guarded by `IDIOT_SNAP`.**
Its bash and zsh code gets
`if [ -n "${IDIOT_SNAP:-}" ]; then unset IDIOT_SNAP IDIOT_DATA_HOME IDIOT_CACHE_DIR; fi`,
and its fish code the `set -q IDIOT_SNAP; and set -e -g …` equivalent. The
test runs when the integration is loaded, not when `idiot init` prints it,
so an `rc` file that caches the output still does the right thing.
- Unsetting `IDIOT_DATA_HOME` unconditionally was the alternative. It
  would drop a value the user set on purpose for a source install.

**Count only under the wrapper.** `_counted` returns at once unless
`IDIOT_EVAL_FILE` is a writable file: the same test the `doctor` branch
uses, which then becomes a plain `_counted doctor`. The confined run has
the file and counts. The host-side run has none and doesn't. The expiry
warning sits in `_counted`, so it follows. It was already shown once in
practice, because the confined side's daily stamp suppresses it host-side,
but now it isn't even looked at twice.
- A side effect: a script that runs the idiot executable directly, with
  `IDIOT_SHELL` inherited but no wrapper, is no longer counted. The count
  only picks a logo, so that's acceptable.
- The alternative was a marker on the handoff line (an environment
  variable or an internal option). That changes the line's shape in both
  shells' syntax for no gain over a test that is already there.

**`--color` only before the command.** The pre-scan loop becomes the same
"while the first word is `--color`" loop `main` uses to strip it, so the
two can't disagree.

## Risks / Trade-offs

- [A fish user's existing eval line with a backslash changes meaning] →
  Only values that were wrong before (those with `\\` or `\'`, or ending
  in `\`) change. They now round-trip.
- [The snap and source integrations disagree in one shell's history] →
  Whichever was loaded last wins, as the user would expect.
