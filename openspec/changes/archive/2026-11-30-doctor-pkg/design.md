# Design

## Context

`cmd/doctor` runs its sections in order (`check_integration`,
`check_install`, `check_tools`, `check_vms`, `check_credentials`,
`check_data`). It skips the host-side ones when run confined, prints with
`_ok`/`_warn`/`_fail`, and honours `--quiet`. It must stay offline and
read-only (spec "Doctor report").

What doctor can read in the pkg state:
- `state/installed`: each package's index line, with the pocket or
  `src:<name>`, then `asked` or `dep`;
- `state/series` and `state/base`;
- `state/files/<pkg>`;
- `bin/*`: launchers ending `exec '<target>' "$@"`, or with an interpreter
  first;
- `${IDIOT_PKG_CACHE}/lists/<suite>-security/when` and
  `lists/src-<id>/when`;
- `sources/<id>/source`.

pkg.sh already has the helpers to read these: `pkg_installed_series`,
`pkg_suite`, `pkg_src_names`, `pkg_src_get`.

## Goals / Non-Goals

**Goals:**
- Point at the pkg problems a user can't otherwise see, each with the one
  command that fixes it.
- Stay fast: a few hundred files at most, one loader trace each.

**Non-Goals:**
- Network checks (is a source still reachable, is a newer package out).
  Doctor is offline; `idiot pkg refresh` answers those.
- Repairing anything.

## Decisions

**Which files to trace.**
- Doctor checks each launcher's target: the last `exec` line's quoted
  path, and for an interpreter launcher, the interpreter too.
- For a wrapper script (a non-PIE program run through core26's loader),
  it checks the hidden `.<name>.real` file the wrapper names.
- Shared libraries that only something else loads are covered through the
  programs that load them; plugins loaded later with dlopen aren't. That's
  enough to catch a library that was deleted or can't be resolved.

**How to trace without running anything.**
- Doctor runs the base's own loader, the one each patched file names:
  `${IDIOT_BASE_DIR}<interp>`, with `--list <file>`.
- The loader maps the libraries and prints where each came from, but
  doesn't execute the program. glibc's `ld.so --list` does just that.
- For PIE programs that is their own interpreter. For the hidden `.real`
  copies, which keep their original interpreter path, prefixing that path
  with the base gives the loader the wrapper uses.
- A "not found" line means the command is `✗`. A path outside the prefix
  and `${IDIOT_BASE_DIR}` means the command is `!`.

**Staleness.** `-security` is the pocket whose age matters.
`lists/<suite>-security/when` is the UTC time of the last verified copy;
older than 7 days gives the `!` line. No index at all, because the prefix
was never refreshed or the cache was cleaned, gives the same hint with
"never".

**Counting by source.** `state/installed`'s 12th column: `src:<name>`
counts for that source, anything else for Ubuntu.

**Where it runs.** `check_packages` comes after `check_data`. It's skipped
confined, where `_skipped 'Packages'` is printed only if the prefix has
packages, so the section heading doesn't appear for people who never used
pkg. It's left out entirely for a source install, which has no pkg.

## Risks / Trade-offs

- [`ld.so --list` on a malformed file] → Its non-zero exit makes the
  command `✗` with "can't be loaded". That is a broken command either way.
- [Hundreds of commands make doctor slow] → One `ld.so --list` takes
  milliseconds, so a few hundred files still finish in about a second.
