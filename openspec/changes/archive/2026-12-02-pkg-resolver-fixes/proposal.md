# Proposal

## Why

Reading the resolver (`tools/idiot-helper/src/pkg.rs`) and `pkg_apply`
(`share/pkg.sh`) against the `pkg` spec shows installs that fail, or
silently do less than asked:
- **A new package needing a newer installed dependency fails.**
  `pkg install` resolves the installed packages first, keeping their
  dependencies at the installed version. When the new package then needs
  `libfoo (>= 2.0)` and `libfoo 1.0` is installed, the resolver has
  already chosen 1.0 and reports "conflicting versions of libfoo" instead
  of moving it up. The unit test `install_keeps_others_upgrade_moves_all`
  only uses unversioned dependencies, so it doesn't catch this.
- **Mark-only changes are never saved.** `pkg_apply` returns before
  writing the state when nothing is fetched or dropped. So:
  - `pkg install libfoo`, for a package installed as a dependency, says
    "Already installed and up to date" but leaves it a dependency, and it
    disappears with the package that pulled it in;
  - `pkg remove libfoo`, for a dependency another package needs, exits 3
    with no message;
  - `pkg remove` of a package the user asked for that another one needs
    neither removes it nor marks it a dependency.
- **A rebuilt local `.deb` with the same version is ignored.** The
  resolver fetches only when the version differs. The spec says
  installing another file with the same package name replaces it.
- **`usr/games` commands get no launcher.** The launcher pattern is
  `(usr/)?s?bin`, but `pkg provides` covers `usr/games`, so
  `pkg install cowsay` installs a command `idiot run` can't find.
- **An `a | b` dependency can fail when `b` would work.** For each
  alternative, `pick` falls back to a version the base rules out, and the
  loop stops at the first alternative with any pick. The result is "base
  too old" for `a` even when `b` fits.
- **An interrupted upgrade can leave a package half old, half new.**
  Files are moved into the prefix one at a time, and INT/TERM delete the
  stage. A failure during the move, or before the state is written:
  - leaves some upgraded files in place with the old file lists;
  - leaves a new package's files owned by nothing, so never deleted.

  The spec promises installed packages stay unchanged.
- **Conflicts, Breaks and Replaces are ignored,** and the spec doesn't
  say so. Two packages that ship the same path silently overwrite each
  other.

## What Changes

- **Dependencies move up when a new package needs it.** An installed
  dependency kept at its version is moved to the newest version that
  satisfies everything when a package being installed needs a newer one.
  An error remains only when no single version satisfies every relation;
  it names the relations that disagree.
- **Marks are saved.**
  - `pkg install` of an installed dependency makes it asked for: "libfoo
    is already installed; kept as asked for".
  - `pkg remove` of an asked-for package another installed package needs
    keeps it as a dependency, naming the package that needs it, and
    succeeds.
  - `pkg remove` of a dependency only (nothing asked for it) that another
    package needs fails naming that package, and changes nothing, like
    "not installed".
- **A local `.deb` replaces the installed one** when its SHA256 differs,
  even at the same version.
- **`usr/games` gets launchers,** and so do alternatives links there.
- **Alternatives prefer what fits.** Every alternative of a dependency is
  tried for a version the base doesn't rule out before any falls back to
  one that gives "base too old".
- **An interrupted change finishes on the next command.**
  - Before the first file moves, the new state is written into the stage,
    with a marker that the change has begun.
  - Once that marker exists, INT and TERM are deferred until the move is
    done, and the stage is kept if the command dies anyway.
  - The next idiot pkg command that takes the lock finishes moving,
    writes the state and deletes what nothing owns, saying so, before
    doing its own work.
  - The stage moves from the cache to the package prefix, so `idiot clean
    pkg` can't delete a change that is half done, and every move is a
    rename on one filesystem.
- **Conflicts are documented, overlaps reported.** The spec says
  Conflicts, Breaks and Replaces aren't considered. An install that ships
  a file another installed package owns, with different contents, says so
  on stderr, naming both packages and the file. It is not an error.

Nothing changes on stdout or in the eval file. The plan that
`pkg-resolve` writes gains no columns; its notes (stderr) gain the
"needed by" lines. There are no new runtime dependencies.

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `pkg`:
  - "Installing packages": dependencies move up; marking an installed
    dependency asked; the alternatives rule; interrupted changes; and
    Conflicts/Breaks/Replaces with shared files.
  - "Removing packages": a package another one needs.
  - "Running installed commands": `usr/games`.
  - "Local packages": a rebuilt file at the same version.

## Impact

- `tools/idiot-helper/src/pkg.rs`, in `resolve` and `Universe::pick`:
  - restart with the conflicting dependency unkept;
  - the alternatives pass;
  - SHA256 in the fetch decision;
  - "needed by" notes and errors for remove, which needs each chosen
    package's parent tracked.
  Unit tests for each.
- `share/pkg.sh`:
  - `pkg_apply` saves the state when only marks change, and returns 3
    only when nothing changed at all;
  - the stage moves to `${IDIOT_PKG_DIR}/stage`, with a `commit` marker;
  - new `pkg_finish`, called from `pkg_lock`;
  - `pkg_unlock` keeps a committed stage;
  - `pkg_launchers` covers `usr/games`;
  - the overlap warning.
- `cmd/pkg/install`, `cmd/pkg/remove`, `cmd/pkg/upgrade`: the new
  messages.
- `tests/bare-host.d/pkg`: an interrupted install, a tampered `.deb`,
  installing an installed dependency, removing a needed one, a rebuilt
  local `.deb`, a `usr/games` command.
- README and `skills/using-idiot/references/commands.md`: remove's
  behaviour, and that conflicts aren't checked.
- Builds on `pkg-hardening`'s lock: apply it first.
