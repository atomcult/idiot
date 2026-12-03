# Design

## Context

Measured on Lauren's machine (hyperfine):

| | time |
|---|---|
| `idiot` (help) through the function, snap, after 699f75f | 66.4 ms |
| `idiot version` through snap | 68.2 ms |
| the snap's `idiot version` run host-side | 5.4 ms |
| `snap run --shell idiot -c true` | 67.7 ms |

`snap run` costs about 63ms per call. A host command goes: function →
`snap run` → confined dispatcher → `run_cmd` sees `# idiot: host` →
`emit_handoff` writes `/snap/<instance>/current/lib/idiot/idiot <words>`
to the eval file → the function evaluates it → host-side dispatcher →
command. The host-side idiot already runs every host command, with the
environment `idiot init` exports (`IDIOT_SNAP`, `IDIOT_DATA_HOME`,
`IDIOT_CACHE_DIR`).

## Goals / Non-Goals

**Goals:**
- Host commands, help, `version`, `prompt` and Tab completion start
  without `snap run`.
- Every command that runs confined today still does.

**Non-Goals:**
- Running confined commands unconfined.
- Changing `/snap/bin/<instance>` used without the function.
- Speeding up `snap run` itself, or the confined commands (still about
  66ms plus a few ms).

## Decisions

- **The dispatcher decides, not the function.** The alternative was a
  table of host commands generated at build and written into the
  function as a `case`. That duplicates alias handling and sub-command
  resolution (`store list` vs `store list --account`), and it needs a
  table per shell kept in step with `cmd/`. Instead the function always
  calls the host-side idiot, and the dispatcher, which already resolves
  aliases and command files and knows `is_host_cmd`, sends confined
  commands to `snap run`. Its cost is the host-side dispatcher's startup
  for confined commands (a few ms, measured at apply). It keeps one
  source of truth.
- **Where the switch happens:** `run_cmd`, which today asks "confined
  and a host command → hand off". On the host side of the snap
  (`IDIOT_SNAP` set, `SNAP` unset, an eval file present) it asks "a
  confined command (not asked for help) → `exec /snap/bin/<instance>`
  with the original words". Help is handled by the dispatcher before
  `run_cmd`, and needs nothing outside idiot's files, so it stays
  host-side. `doctor`'s special case already runs host-side with an eval
  file.
- **The original words:** the dispatcher has shifted words off (leading
  `--color`, an alias rewrite). It re-runs with the words after alias
  resolution (the new command) and keeps `FORCE_COLOR` in the
  environment, so the confined side sees the same command. `snap run`
  passes the environment through, the eval file's path included, and the
  eval file lives in `$XDG_RUNTIME_DIR/snap.<instance>`, which the
  confined side can write.
- **Counting once:** the host side counts (`_counted`) before `run_cmd`
  and then re-runs confined, where `_counted` would count again and
  repeat the integration check and expiry warning. The re-run exports
  `IDIOT_COUNTED=1`, and `_counted` returns at once when it's set. It is
  unset by the dispatcher on entry when not from a re-run, so it can't
  leak from the user's shell: it's only honoured with `SNAP` set.
- **init:** under the snap, `IDIOT_BIN` becomes
  `$(snap_current)/lib/idiot/idiot` (refresh-proof, as handoff lines
  are). It's used by the function and by completion in all three shells.
  `cmd/init` changes, so its checksum (the integration id) changes, and
  open shells get the existing "integration is from another version"
  note until they re-run `idiot init`. Until then their old function
  keeps working the old way.

## Risks / Trade-offs

- [The host-side idiot runs before `snap run` for confined commands] →
  It only reads idiot's own files and resolves which command file
  applies, which is what it already does for host commands. The command
  itself runs confined.
- [A confined command's behaviour depends on running inside the snap's
  environment] → It still does: it runs through `/snap/bin/<instance>`
  exactly as before, only started by the host-side dispatcher instead of
  the function.
- [The snap is removed while a shell has the integration] → The function
  fails to find `/snap/idiot/current/lib/idiot/idiot` (as handoff lines
  already would). `doctor` and a fresh `idiot init` say what to do.
