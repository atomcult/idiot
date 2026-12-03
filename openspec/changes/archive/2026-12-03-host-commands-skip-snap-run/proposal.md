# Proposal

## Why

Under the snap, every call through the shell function goes through
`snap run`, which costs about 63ms before any of idiot runs (`idiot
version`: 68ms through snap, 5.4ms on the host). For a host command,
about half of all commands, that pass only writes a handoff line, and the
function then runs the command on the host anyway. So each `image build`,
`vm`, `assertion new` or `inspect` pays 63ms for nothing. Each Tab press
pays it too (`__complete`), along with help, `version` and `prompt`.

## What Changes

- Under the snap, the function `idiot init` defines, and its Tab
  completion, run the host-side idiot (`/snap/<instance>/current/lib/
  idiot/idiot`) instead of `/snap/bin/<instance>`.
- The host-side dispatcher decides what runs where:
  - on the host, at once: host commands, help (bare `idiot` and any
    command's), `version`, `prompt`, `__complete`, and aliases resolved
    before deciding;
  - through `snap run`, so confined as now: every other command (the
    state-only ones: `auth use/list/remove`, `store use/add`, `arch set`,
    `profile …`, `lp …`, `model add/list/remove`, …), with the same words
    and environment (the eval file included). The confined run is counted
    once, and its integration check and expiry warning happen once.
- A command that is confined in one form and host in another (`store
  list --account`) still goes through `snap run` and hands its host form
  over as now.
- `/snap/bin/<instance>` run without the function behaves as today.
- Unchanged: what any command does, prints or exports; what runs
  confined; refresh behaviour (`/snap/<instance>/current`).

stdout and the eval file: unchanged (the eval file has the same
contents; it's written by the host side for host commands, as today
after a handoff). No new runtime dependencies.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `shell-integration`: "Host commands" (host-side dispatch first; only
  confined commands use `snap run`) and "Shell wrapper generation" (the
  function and its completion call the host-side idiot under the snap).

## Impact

- `cmd/init`: under the snap, `IDIOT_BIN` is the host-side idiot, for
  the function and for completion in bash, zsh and fish. The integration
  id changes, so open shells are told to re-run `idiot init`.
- `idiot` (dispatcher) and `share/common.sh` `run_cmd`: on the host side
  of the snap (`IDIOT_SNAP` set, `SNAP` unset), a confined command
  re-runs through `/snap/bin/<instance>` with a marker so it isn't
  counted twice.
- Tests: `tests/unit/` (init output, dispatch decision with a stub `snap
  run`), `tests/bare-host.d/` (host and confined commands from the
  function, timing sanity), docs (CLAUDE.md's confined/host section, the
  using-idiot skill).
