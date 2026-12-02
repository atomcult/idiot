## 1. Resolver: kept dependencies, alternatives, rebuilt files

- [x] 1.1 In `tools/idiot-helper/src/pkg.rs` `resolve`, record with each `chosen` entry the relation (and the package) that chose it and whether it was kept. On a relation that `chosen[name]` doesn't satisfy:
  - a kept, unlifted name is added to a `lift` set and the walk restarts from the roots, with `keep_ok` false for lifted names;
  - otherwise it is an error naming both relations.

  Verify: `cargo test -p idiot-helper` with new tests (tool-a installed with libfoo 1.0, install tool-b needing `libfoo (>= 2.0)`: libfoo fetched at 2.0, tool-a kept; tool-a pinning `libfoo (= 1.0)`: an error naming both relations). Existing tests pass unchanged.
- [x] 1.2 Make `Universe::pick` return whether its record is one the base doesn't rule out. Try every alternative of a group for a good pick (kept, picked or provided) before the existing fallback loop. Verify: a unit test where `liba` needs a newer base libc6 and `libb` fits: `liba | libb` picks libb; with only `liba`, the "is needed, the base has" error still comes.
- [x] 1.3 Make `fetch` true when the installed record's SHA256 differs from the chosen one's, as well as its version. Verify: a unit test where an installed local package and a new local record have the same version and different SHA256 (fetched) or the same SHA256 (kept); `local_kept_quietly` still passes.
- [x] 1.4 Run `make check` until it passes, then commit: `fix(pkg): move kept dependencies up, prefer alternatives that fit, replace rebuilt local packages`.

## 2. Marks and remove

- [x] 2.1 In `resolve`'s `Remove` mode, for each named package still in `want`:
  - an asked-for one: a note "<name> is needed by <parent>; kept as a dependency";
  - a dependency-only one: an error "<name> is needed by <parent>".

  Verify: unit tests for both, including that a remove with a needed dependency and another name returns an error and no plan.
- [x] 2.2 In `share/pkg.sh` `pkg_apply`, when nothing is fetched or dropped, compare the plan's name, version and asked mark with `state/installed`:
  - if they differ, write the new `installed` (via `installed.new` and a rename) and return 4;
  - if not, return 3.

  Update the function's header comment. Verify: `idiot pkg install libonig5` with bat installed makes `idiot pkg list` show it asked.
- [x] 2.3 Handle 4 in `cmd/pkg/install` ("<names> already installed; kept as asked for"), `cmd/pkg/remove` (success; the resolver's notes already say why) and `cmd/pkg/upgrade` (as 3). Make `cmd/pkg/remove` print "Nothing to remove." on 3 rather than exiting silently. Verify: `idiot pkg remove libonig5` after asking for it with bat installed exits 0 and says it is needed by bat; `idiot pkg remove libgit2-1.9 tmux` exits 1 naming bat and both stay.
- [x] 2.4 Add to `tests/bare-host.d/pkg`:
  - installing an installed dependency (marked asked, nothing downloaded);
  - removing an asked-for package another needs (kept as a dependency);
  - removing a dependency-only package another needs (fails, nothing removed);
  - installing an installed package at its newest ("Already installed and up to date").

  Verify: bare-host in a `local:` container, or ask the user.
- [x] 2.5 Describe remove's behaviour for needed packages in the README's idiot pkg section and `skills/using-idiot/references/commands.md`. Verify: grep "needed by".
- [x] 2.6 Run `make check` until it passes, then commit: `fix(pkg): save asked marks and explain removing a needed package`.

## 3. Launchers and shared files

- [x] 3.1 In `pkg_launchers`, accept `usr/games/<name>` as well as the bin directories, for files and for alternatives links. Update the function's comment. Verify: `idiot pkg install cowsay && idiot run cowsay hi`.
- [x] 3.2 In `pkg_apply` after step 2, warn on stderr for each staged path owned by an installed package not in this plan's fetch or drop lists whose contents differ (`cmp -s` against `root/`): "<path> is in both <a> and <b>; <b>'s copy is used". Verify: on a snap install, make two local `.deb`s shipping the same path with different contents, and install both; the warning names the path, and removing either leaves the file.
- [x] 3.3 Add a `usr/games` check (cowsay) and the two-local-`.deb` overlap check to `tests/bare-host.d/pkg`, and say in the README's idiot pkg section that Conflicts, Breaks and Replaces aren't checked. Verify: bare-host in a `local:` container, or ask the user; grep the README.
- [x] 3.4 Run `make check` until it passes, then commit: `fix(pkg): launchers for usr/games, and say when two packages ship one file`.

## 4. Finishing an interrupted change

- [ ] 4.1 Move the stage to `${IDIOT_PKG_DIR}/stage` (update the top-of-file layout comment). After step 2 of `pkg_apply`, write the new state (`installed`, `files/<pkg>`, `alt/<pkg>`, the old owned-file list, the drop names) into `stage/state/`, then `stage/commit` via a rename. Then `trap '' INT TERM` and call the new `pkg_finish`. Verify: `make check`; a normal install and remove still work and leave no stage.
- [ ] 4.2 Write `pkg_finish` from steps 3 to 5:
  - move each listed file whose stage copy exists;
  - rename the staged state into `state/`;
  - write `base` and `series`;
  - delete unowned files;
  - rebuild the launchers;
  - remove the stage last.

  It must be safe to run twice. Verify: run it twice on a committed stage (from the source tree); the second run changes nothing.
- [ ] 4.3 Make `pkg_unlock` keep a stage that has `commit`. Make `pkg_lock`, once the lock is held, call `pkg_finish` for a committed stage (saying "Finishing an interrupted idiot pkg change") and delete an uncommitted one. Verify: kill `idiot pkg install vim` with `kill -9` after `stage/commit` appears (poll for it); `idiot pkg list` (no lock) still lists the old state, and the next `idiot pkg install tmux` says it is finishing, then `idiot run vim --version` works.
- [ ] 4.4 Add to `tests/bare-host.d/pkg`:
  - the interrupted install of 4.3;
  - an install interrupted during download (`kill -INT` before `commit`): nothing changes;
  - a tampered `.deb`: edit a package's SHA256 in `merged.idx` and install it: fails naming the file, nothing unpacked;
  - `idiot clean pkg` with a committed stage leaves it.

  Verify: bare-host in a `local:` container, or ask the user.
- [ ] 4.5 Run `make check` until it passes, then commit: `fix(pkg): finish an interrupted change on the next pkg command`.
