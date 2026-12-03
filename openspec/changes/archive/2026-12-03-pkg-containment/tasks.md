# Tasks

## 1. idiot-helper pkg-contain

- [x] 1.1 Add `pkg-contain install <root> <stage> <name>...` to idiot-helper (src/pkg, listed in main.rs's usage). It walks each package's staged `files` tree, refuses names holding a newline, and resolves each file's directory one component at a time over the virtual tree (later-named packages' staged entries, then earlier ones, then `root/`). It follows symlinks lexically inside the canonicalised root, refusing absolute targets outside it, climbs above it, and loops (>40 hops). It prints `package<TAB>path<TAB>reason` and exits 1 when anything is refused. Verify: `cargo test` cases for a dir symlink to `/tmp`, a relative `../../..` link (own package, and one already in root), a link inside root, a file-only symlink to `/etc/ssl/certs`, a newline name, two packages shipping one path, and a loop.
- [x] 1.2 Add `pkg-contain remove <root>`: paths on stdin, the ones whose directory resolves inside root on stdout, the rest on stderr as `path<TAB>reason`; never fails on a missing path. Verify: `cargo test` with a root holding an escaping dir link and a normal file.
- [x] 1.3 `make check` passes; commit `feat(helper): pkg-contain checks paths stay inside the prefix`.

## 2. pkg uses it

- [x] 2.1 In `pkg_apply`, before anything is fetched, check every get-list package name (`[a-z0-9][a-z0-9+.-]*`) and `.deb` basename (not empty, not starting with `.`, ending `.deb`), dying with "nothing was installed" otherwise. Verify: a unit test sourcing pkg.sh with a crafted plan, or bare-host 3.2.
- [x] 2.2 After step 2 (list written) and before the commit point, run `pkg-contain install "${root}" "${stage}" <names in state order>`. On refusal, remove the stage and die naming the first package and path (plus "and N more"), with "nothing was installed". Verify: bare-host 3.1.
- [x] 2.3 In `pkg_finish` step 5, pass the `comm -23` output through `pkg-contain remove`, delete only what it prints, and report the skipped files after the change: a `!` line each, up to ten, then a count. The change still completes. Verify: bare-host 3.3.
- [x] 2.4 Update skills/using-idiot `references/commands.md` (pkg install/remove: refuses a package that reaches outside the prefix; removal skips such files) and the CLAUDE.md idiot-helper line (pkg-contain). `make check` passes; commit `fix(pkg): nothing moves or goes outside the prefix`.

## 3. bare-host checks

- [x] 3.1 In `tests/bare-host.d/pkg`, build local `.deb`s with `dpkg-deb -b`:
  - (a) `usr/lib/x -> <victim dir>` plus `usr/lib/x/payload`;
  - (b) a first package with `usr/share/y -> ../../../..`, installed, then a second with `usr/share/y/payload`;
  - (c) a file name with a newline.

  Each install fails naming the package. The victim dir and the filesystem outside the prefix are untouched, and earlier packages still run. Also check that `dpkg-deb -x` itself doesn't write through (a)'s link: the victim is untouched after the stage exists.
- [x] 3.2 A crafted plan or index entry with a bad package name, or a `.deb` named `..`, is refused before fetching (if reachable from bare-host through a source; otherwise covered by 2.1's unit test).
- [x] 3.3 With a package installed, swap one of its directories in root for a link to a victim directory holding a same-named file, then `idiot pkg remove` it. The removal completes, says it left the file, and the victim file is still there.
- [x] 3.4 The usual installs (bat, vim, tmux, ripgrep, a deadsnakes python) still succeed. Time `idiot pkg install bat` before and after; the check adds well under the unpack time.
  - Timing: pkg-contain over a 10,884-file tree takes 28 ms (release build), negligible next to unpacking.
  - bat, vim, tmux, ripgrep: pass (bare-host on 8c265bd and f885e54). The deadsnakes python is not yet seen: Launchpad answered 503 for the PPA's InRelease on f885e54 (source add fails before any install), and the 8c265bd run found no python in it. Closed as external (Launchpad), at the user's call.
- [x] 3.5 In `tests/bare-host.d/vm`, while the VM runs, `ss -ltn` shows its ssh port (and a `--port` forward) on 127.0.0.1 only. Commit `test(bare-host): pkg containment; vm forwards on loopback`.

## 4. Finish

- [x] 4.1 `make check`, `make test` and `openspec validate --all` pass; full bare-host run passes (network flakes noted); commit the tasks as done.
  - make check, make test (cargo and 345 unit) and openspec validate --all pass. Bare-host on f885e54: 820 passed, 6 failed, all six from the deadsnakes PPA's InRelease answering 503; every containment check passes. With --boot on 8c265bd the vm checks pass, forwards on 127.0.0.1.
