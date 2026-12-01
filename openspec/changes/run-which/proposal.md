# Proposal

## Why

With tools coming from four places (the host, the snap, `idiot pkg`, and
seven components), "which `curl` will idiot run?" has no direct answer.
`idiot run --list | grep -w` only covers components, and only by name.

## What Changes

- **`idiot run --which <tool>...`** prints one line per tool on stdout:
  the tool, the path idiot would run, and where it's from.
  - The source is `host`, `snap`, `pkg:<package>` (from `idiot pkg`), or
    `component:<name>`.
  - It lists them in the order `idiot run` and host commands would look,
    and the first line is the one they use.
  - `--all` prints every copy found, not just the first.
  - For a missing tool, the line says so with the component that has it,
    or `-`, and the exit status is 1.

stdout: the new lines. The eval file: unchanged.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `bundled-tools`: "Running bundled tools" gains `--which`.

## Impact

- `cmd/run`: the `--which` form, reusing `snap_tool_dirs`, `tool_path` and
  `tool_component`; the pkg package name from `state/files`.
- README and the using-idiot skill; `tests/bare-host.d/run`.
