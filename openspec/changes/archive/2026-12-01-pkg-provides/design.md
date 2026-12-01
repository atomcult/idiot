# Design

## Context

The archive publishes a `Contents-<arch>.gz` per suite. It lists every path
in every package (`<path> <section>/<pkg>[,…]`) and is signed through the
suite's `Release`. For resolute amd64 it is 57 MB compressed (925 MB
plain); `-updates` and `-security` add 32 MB and 30 MB.

Keeping only command paths (`usr/bin`, `usr/sbin`, `bin`, `sbin`,
`usr/games`) as `<command>\t<pkg>` gave 51,197 lines and 289 KB of xz on
2026-11-30. That's smaller than the gap between two release-index builds.
Spot checks: `rg` → ripgrep, `fdfind` → fd-find, `batcat` → bat, `nvim` →
neovim, `hx` → hx.

## Goals / Non-Goals

**Goals:** answer "which package has command X" offline, at near-zero
size, and turn a command name given to `install` into a useful hint.

**Non-Goals:**
- Arbitrary paths (libraries, data files): that would need the full
  Contents.
- Sources: PPAs rarely publish Contents.
- Commands new in `-updates` or `-security`: rare enough to leave out.

## Decisions

**Built with the release index, in the same part.**
- `pkg-index` fetches `Contents-<arch>.gz` for the build arch from the same
  snapshot.ubuntu.com timestamp. It checks the file against the SHA256 that
  the gpgv-verified `Release` gives, then extracts the command lines with
  idiot-helper. sh would do, but idiot-helper already reads the index
  formats.
- The output is sorted, deduplicated and xz'd: `commands.idx.xz`, with
  lines of `command\tpackage`.
- A command several packages ship gets one line per package
  (`bat` → bacula-console-qt; `batcat` → bat).

**Lookups in idiot-helper.**
- `pkg-provides <idx> <command>` prints the packages.
- `pkg-resolve --commands <idx>`: when an `--install` name is unknown, the
  resolver looks it up as a command first. The error then reads "`rg` is a
  command in ripgrep (idiot pkg install ripgrep)", followed by the existing
  close-name suggestions.

**Marks.** `cmd/pkg/provides` adds `installed` (in `state/installed`) or
`core26` (in the base list) to each line. It runs idiot-helper, which only
runs host-side, so `provides` is a host command like `search`.

## Risks / Trade-offs

- [The build downloads 57 MB more] → Only at snap build time, from the
  same pinned snapshot; the device never does.
- [A command moved between packages in an update] → The hint names the
  release pocket's package; installing it still works if it's there, and
  `provides` says what it knew.
