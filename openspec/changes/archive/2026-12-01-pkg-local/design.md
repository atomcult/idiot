# Design

## Context

idiot pkg resolves from `merged.idx` (index lines with a pocket column)
with idiot-helper, then downloads each plan line's file by its pocket:
- the archive or snapshot for Ubuntu;
- the source's URL for `src:<name>`.

A source's packages already follow the rule this change needs: named
packages from that source, and their dependencies from Ubuntu first.

## Goals / Non-Goals

**Goals:** a `.deb` file and a static binary each take one step, and each
stays out of the way of everything else.

**Non-Goals:**
- Verifying a local `.deb`: there's no signature to check, and the user
  chose the file.
- Running maintainer scripts, as for every package.
- Patching or managing the user's own directory.

## Decisions

**A local file is a one-off source called `local`.**
- `cmd/pkg/install` turns each local argument into one index line:
  Package, Version, Architecture, Depends, Pre-Depends, Provides and the
  short Description from `dpkg-deb -f`, with the Filename set to the file's
  absolute path, its SHA256 and size, and the pocket `src:local`.
- That line is appended to a temporary copy of the merged index, which is
  used only for this resolve, and the name is passed as
  `--from local=<pkg>`.
- The resolver then applies the source rule unchanged: the package from
  the file, its dependencies Ubuntu first, then nothing else, since
  "local" has nothing else.
- `pkg source add` refuses the name `local`, as it already refuses
  `ubuntu`.

**Download step.** A `src:local` plan line copies its Filename into the deb
cache (`cp`), rather than fetching, then checks the SHA256 like any other.
So a file changed between resolve and copy is caught.

**Upgrade.** `pkg-resolve` keeps an installed `src:local` package's record
(it has no candidates anywhere) without the "no longer has" note. Its
dependencies resolve normally, so `pkg upgrade` updates them.

**Architecture check.** `dpkg-deb -f <file> Architecture` must be the snap's
arch or `all`; `dpkg-deb -I` failing means "not a package".

**The user's directory.** `snap_tool_dirs` (host-side) lists
`${IDIOT_DATA_HOME}/bin` before `${IDIOT_PKG_DIR}/bin`. `run --shell`, `run
--which` and `tool_path` get it for free. Nothing creates the directory;
the README says to `mkdir` it.

## Risks / Trade-offs

- [A local `.deb` depends on a package only its vendor's repository has]
  → The resolve fails before anything is installed, naming the missing
  dependency. The vendor's repo can be added with `pkg source add`.
- [A static binary isn't static] → It runs with the host's libraries like
  any host program. On Core that may fail, and `run --which` shows where
  it came from.
