# Design

## Context

`pkg_apply` (share/pkg.sh) works in two halves around a commit point:

1. Fetch each `.deb`, then unpack it with `dpkg-deb -x` into
   `IDIOT_PKG_DIR/stage/<name>/files`. Run `relink`, which makes absolute
   links relative when their target is in the tree, then patch the ELF files
   and write `<name>/list` (`find . ! -type d`, one path per line).
2. Write `stage/commit`. Then `pkg_finish` moves each listed file into
   `root/` (`mkdir -p` its directory, then `mv -f`), writes the state, and
   deletes `state/old` minus what's still owned (`rm -f root/<f>`, then
   `rmdir` up the tree).

Everything after the commit point must be safe to run again after an
interruption. So a refusal has to happen before it, or never.

The paths in a list never contain `..`: they come from `find` in the staged
tree. The risk is in how `root/<f>`'s directory resolves:

- through a symlink the package itself ships (moved in earlier in the same
  loop);
- through one an installed package left in `root/`;
- through a newline that splits one name into two list entries.

## Goals / Non-Goals

**Goals:**
- Nothing pkg moves, replaces or deletes lands outside `root/`, whatever is
  in a `.deb` or an index.
- Refusals happen before the commit point, so an install that is refused
  changes nothing.
- No per-file fork in sh: packages have thousands of files.

**Non-Goals:**
- Not trusting what dpkg-deb's tar does inside the stage directory. The
  bare-host test checks that extraction itself doesn't write through a
  symlink. If it ever does, extraction gets its own change. (Checked:
  GNU tar puts a placeholder where a link to outside goes, so a file
  under it fails with "Not a directory"; dpkg-deb -x fails, and the
  install stops at "couldn't unpack" with nothing written outside.)
- Not sandboxing what installed programs do when run (`idiot run`).
- Not checking Conflicts/Replaces (unchanged).

## Decisions

### A Rust check, `idiot-helper pkg-contain`

```
idiot-helper pkg-contain install <root> <stage> <name>...
idiot-helper pkg-contain remove  <root>   (paths on stdin)
```

- **install:** for each named package in order, walk its staged `files`
  tree directly (reading names from the file system, not from `list`).
  - A name holding a newline is refused.
  - Each file's directory is resolved one component at a time against a
    virtual tree: an entry staged by any of the named packages wins
    (the last one moved, as `pkg_finish` does), else what `root/` has.
  - A symlink is followed lexically inside the virtual root. A target is
    refused if it is absolute and not inside `root/`, if it climbs above
    the root, or if it is a loop (more than 40 hops).
  - Prints `package<TAB>path<TAB>reason` lines and exits 1 if any were
    refused, 0 if all are clean.
- **remove:** for each path on stdin, resolve its directory against
  `root/` as it is. Paths that resolve inside are printed on stdout (to
  delete); the others go to stderr as `path<TAB>reason`.

**Why Rust, not sh:** the check is a symlink-resolving walk over every file
of every package. In sh that is a `realpath` or `cd … && pwd -P` fork per
file, and it can't model the not-yet-moved stage over root. idiot-helper
already holds pkg's index, resolver and alternatives code, has no network or
credentials, and is in the snap. It's the same kind of leaf: sh still owns
the flow and the messages.

**Alternatives considered:**
- Checking with `realpath` at move time in `pkg_finish`. Rejected: it's
  after the commit point, so a refusal would leave a half-moved change, and
  it costs a fork per file.
- `mv` with `--no-dereference`-style options. Rejected: `mv` already doesn't
  follow the last component; the danger is the directories above it, which
  no `mv` option controls.
- Rejecting every symlinked directory. Rejected: Ubuntu packages ship
  relative directory links inside the tree (merged-/usr style,
  `/usr/lib/jvm/default-java`).

### `mv -fT`, and only directories are checked

`pkg_finish` moved each file with `mv -f`. That follows a link already at
the destination when it points to a directory: reinstalling a package
whose `usr/lib/ssl/certs -> /etc/ssl/certs` is already in `root/` would
move the new link into `/etc/ssl/certs`. `mv -fT` replaces the link
itself, so a file's own name never resolves anywhere, and `pkg-contain`
checks only the directories above it. (GNU coreutils `mv`, which both
classic and Core have.)

### Names from the index, checked in sh

The package names and `.deb` file names in `pkg_apply`'s get list are
checked with `pkg_name_ok` and `pkg_deb_name_ok` (`case`) (Debian policy: `[a-z0-9][a-z0-9+.-]*`; a `.deb`
basename not starting with `.` and ending `.deb`) before anything is
fetched. They become directory and file names under `stage/`, `state/`
and `debs/`, so this has to hold before any of those exist.

### Removal: skip and say, never fail

In `pkg_finish` step 5, `comm -23` output goes through
`pkg-contain remove` first. Deleting stops at what resolves inside root.
What's skipped is reported after the change (a `!` line per file, up to
ten, then a count) and the change still completes.

**Why not fail?** Step 5 runs after the commit point. Failing there would
wedge every later pkg command, since `pkg_lock` re-runs `pkg_finish`, over
a file idiot was never going to touch anyway.

### Stage-time check placement

`pkg-contain install` runs after step 2 (unpack, relink, patch, list) and
before the commit point. It runs after relink because relink changes which
links are absolute. On refusal, sh removes the stage (as other pre-commit
failures do) and dies naming the first refused package and path, plus the
count of any others.

## Risks / Trade-offs

- **[Risk]** A legitimate package ships files under an absolute directory
  link to the host. → It is refused with a clear message, which is the safe
  failure. The bare-host check installs the usual packages (bat, vim, tmux,
  python3.x from deadsnakes, ripgrep) to catch it. If a real package needs
  this, relink could learn to point such links into the root.
- **[Risk]** pkg-contain's virtual tree disagrees with what `pkg_finish`
  actually builds, for example over the order of packages shipping the same
  path. → Both take the names in `state/names` order, and the unit tests
  cover a path two packages ship.
- **[Trade-off]** A second walk of the staged files. → The walk reads only
  directory entries and symlink targets, so it should be well under the
  unpack time. The bare-host pkg check times an install of bat before and
  after.
- **[Risk]** The prefix's root is itself a symlink (a user's choice of
  `IDIOT_PKG_DIR`). → The root is canonicalised once, and "inside" is
  measured from there.
