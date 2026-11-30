# Design

## Context

Host commands run unconfined from `/snap/<instance>/current`. Bundled tools
are made to run there by `snap/local/patchelf-host`, which points each ELF
file at core24's loader and gives it an RPATH: first `$ORIGIN`-relative into
its own tree, then into `/snap/core24/current`. `tool_path` looks for the
host's copy on `PATH` first and then in `snap_tool_dirs`, which lists the
snap's `host/bin` and then each installed component.

On Ubuntu Core 24 the root filesystem is core24 itself. core24 ships
`gpgv`, `dpkg-deb`, the Ubuntu archive keyring and
`/usr/share/snappy/dpkg.list`, but has no `curl`, `xz` or `patchelf`.
Unprivileged host-side code there can read `/snap/core24/current` and
write the user's home.

The spike (2026-11-30) measured:
- the release pocket stripped to resolver fields is 4.9 MB xz, against
  16.4 MB as published;
- `-updates` and `-security` together are 5.9 MB per fetch, and both are
  needed, since 104 packages in `-security` were newer than in `-updates`;
- six tools, rg, nnn, bat, tmux, vim and nvim, came to 26 debs and 24 MB
  to download.

All six ran with core24 as `/` after `dpkg-deb -x`, relative symlinks and
patchelf-host. vim needed `VIMRUNTIME`.

## Goals / Non-Goals

**Goals:**
- One verified chain: from the store-signed snap or the archive key down
  to every byte unpacked.
- Packages stay current without an idiot release.
- An install that fails leaves what was installed before it working.
- Reuse the component pipeline (patchelf-host, symlink fixing) rather than
  a second way of making binaries run host-side.

**Non-Goals:**
- Running maintainer scripts, starting services, setuid, udev rules,
  `/etc` set-up.
- Series or bases other than noble and core24. idiot's own base is core24
  whatever the device boots, so this covers Core 20, 22 and 24 devices
  alike.
- PPAs and other archives, version pinning, foreign architectures.
- "Which package has command X?": `Contents-*` is larger again. `search`
  matches names and short descriptions.
- A mount namespace that lays the prefix over `/usr` to fix every
  compiled-in path. It's worth trying later, once unprivileged user
  namespaces on Core are known.
- Satisfying a versioned dependency on a newer core24 package (the
  emacs-nox case) by fetching an older build from snapshot. For now it
  fails, as the spec says.

## Decisions

**gpgv and dpkg-deb from the host, not Rust.**
- Both are in core24, so on Core they are on `PATH`, and they are standard
  on Classic.
- `gpgv --keyring /snap/core24/current/usr/share/keyrings/ubuntu-archive-keyring.gpg --output - InRelease`
  writes out only the signed text. Hashes are read from that output, never
  from the file itself, so an unsigned prefix or suffix can't smuggle in
  a hash.
- Keyring: core24's, the same file on every host. It is updated with
  core24, so a host without ubuntu-keyring still works.
- Alternatives:
  - OpenPGP in Rust (rpgp or sequoia) would add a large dependency to do
    what core24 already ships.
  - Unpacking debs in Rust (ar plus tar with xz or zstd) is the same
    story.

**Rust only for what sh can't do.**
- `idiot-helper` gains `pkg-*` subcommands:
  - strip a `Packages` file into idiot's index format;
  - merge the release index with the verified pockets into a cached index;
  - compare Debian versions;
  - resolve a request into a plan (TSV: package, version, pocket,
    filename, sha256, size, asked|dep);
  - search and show.
- It reads xz with a pure-Rust decoder (`lzma-rs`). It stays network-free.
- A new leaf crate, `tools/idiot-fetch`, downloads a URL to a file:
  - it takes an optional `--sha256` and a size cap, writes to `<dest>.part`
    and renames only when the hash matches;
  - exit codes: 0 ok, 1 usage, 2 not found (404/410, which tells the caller
    to fall back to snapshot), 3 network or server error, 4 hash mismatch;
  - it uses `reqwest` with blocking calls and rustls, like idiot-store.
- Alternatives:
  - Adding downloads to idiot-helper would break its no-network rule.
  - Adding them to idiot-store would mix generic downloads into the
    credential-handling binary.
  - Resolving in sh/awk is impractical given version comparison,
    alternatives and Provides.

**The index the snap ships.**
- A `pkg-index` part, after the idiot-helper part, downloads the
  `InRelease` file and the main and universe `Packages.xz` for the build's
  architecture.
- It fetches them from snapshot.ubuntu.com at a timestamp fixed in
  snapcraft.yaml (`20261130T000000Z`, see below; snapshot serves every arch, ports included, under `/ubuntu`), so a
  rebuild is reproducible.
- It verifies them with gpgv against the build machine's keyring.
- It strips them with `idiot-helper pkg-strip`. The stripped index keeps
  each package's name, version, architecture, Depends, Pre-Depends,
  Provides, Filename, SHA256, Size, component and short description.
- It writes the result to `lib/idiot/share/pkg/release.idx.xz` with a
  `source` file (archive URL, snapshot URL, timestamp).
- The short description is new compared with the spike. It costs an
  estimated 1–2 MB, and `search` needs it.

**Live pockets, fetched only when changed.**
- The cache is `${IDIOT_CACHE_DIR}/pkg/lists/<pocket>/`.
- `refresh` fetches `InRelease` for `noble-updates` and `noble-security` to
  a temporary file and verifies it. It downloads a `Packages.xz` only when
  the hash in the signed text differs from the copy it has verified
  already. That copy is replaced only once the new one checks out.
- After a refresh, idiot-helper writes the merged index,
  `${IDIOT_CACHE_DIR}/pkg/merged.idx`, keyed by the hashes of its inputs.
  Every later resolve reads that one file instead of decompressing about
  90 MB.
- If a refresh fails, the verified copies stay and idiot says it is using
  them.

**Downloads: archive first, then snapshot.**
- A pool path is the same on both.
- archive.ubuntu.com served the spike's files in about 0.1 s, while
  snapshot.ubuntu.com took 8 s for a 69 KB file and once hung.
- Exit code 2 (gone) from idiot-fetch triggers the snapshot URL, using the
  shipped timestamp for release files and the refresh time for pocket
  files. Any other failure fails the install.

**Prefix layout** (`${IDIOT_DATA_HOME}/pkg/`):
- `root/`: unpacked files;
- `bin/`: one launcher per command;
- `state/installed`: TSV of package, version, pocket, asked|dep;
- `state/files/<package>`: the files it owns;
- `state/base`: the core24 revision it was resolved against;
- `lock`: taken with `mkdir` for the length of any change.

**Install order, for the failure guarantee.**
1. Resolve, and print the plan.
2. Download every `.deb` into `${IDIOT_CACHE_DIR}/pkg/debs/`.
3. Unpack each into `stage/`, which mirrors `root/`. Then:
   - fix symlinks as component-build does;
   - read alternatives from `dpkg-deb -e`;
   - run patchelf-host over `stage/`.

   RPATHs are `$ORIGIN`-relative, so they stay valid when the files move.
4. Move the files into `root/` one `mv` at a time; a rename is atomic per
   file.
5. Write the state, regenerate `bin/`, and delete the debs.

Nothing in `root/` changes until step 4, so a failure in steps 1–3 leaves
everything as it was. An interruption during step 4 leaves state
unchanged, and the next install puts the same files back.

**patchelf at runtime.**
- `patchelf-host` is shipped as `lib/idiot/libexec/patchelf-host`. Its
  patchelf comes from `PATCHELF`, defaulting to `/usr/bin/patchelf` as
  now, so the build and `pkg install` use one script.
- The snap stages patchelf in `host/bin`, patched like fzf. patchelf
  isn't in core24, and it's 100 KB.
- The symlink fix moves out of component-build into a shared
  `snap/local/relink`, also shipped.

**Launchers, not symlinks.**
- `bin/<cmd>` is a short sh script that sets the command's environment
  and then execs `root/<path>`.
- `PYTHONPATH` is set when `root/usr/lib/python3/dist-packages` exists,
  and `PERL5LIB` when `root/usr/share/perl5` or `root/usr/lib/<triplet>/perl5`
  does.
- The known-variable table is `share/pkg-env`, with lines of
  `<package> <VAR> <value>` and `${root}` expanded. The first entries:
  - `vim-runtime VIMRUNTIME ${root}/usr/share/vim/vim91`;
  - `git GIT_EXEC_PATH ${root}/usr/lib/git-core`;
  - `libmagic-mgc MAGIC ${root}/usr/lib/file/magic.mgc`, as
    `snap/local/wrap/file` already does for the debug component.

  A row applies only to commands of that package and of packages that
  depend on it directly. GIT_EXEC_PATH must not reach a host git started
  by some other tool.
- A script whose `#!` interpreter, or `#!/usr/bin/env` name, exists under
  `root/` runs as `exec <root interpreter> <script>`. perl isn't in core24,
  so without this every perl script (cloc, …) fails with "not found".
- Every install, remove or upgrade rewrites `bin/`, even one that changes
  nothing, so launchers follow the running idiot's rules.
- Alternatives:
  - A symlink can't set environment.
  - One shared wrapper keyed on `$0` would make every command depend on
    one file. The generated scripts are trivial and can be inspected.

**Alternatives from postinst.**
- idiot greps the `update-alternatives --install <link> <name> <path> <prio>`
  lines, joining continuation lines. Lines with a shell variable in them
  are skipped.
- A link under a bin directory becomes a launcher named after it, for the
  highest-priority installed path.
- In the spike this would have given `vim`. Packages that build the call
  from variables lose the alias but keep their real command.

**Lookup order.** Host-side, `snap_tool_dirs` gives:
1. `${IDIOT_SNAP}/host/bin`;
2. `${IDIOT_DATA_HOME}/pkg/bin`;
3. the component directories.

`tool_path` still tries the host's `PATH` first. `run --shell` prepends the
same list. `idiot run` keeps its own order (bundled before host) and finds
pkg commands the same way.

**Base drift.**
- `state/base` records core24's revision.
- When the current revision differs, every `pkg` command says so once and
  suggests `idiot pkg upgrade`, which re-resolves.
- Something core24 dropped then gets fetched, and something it gained
  stops being fetched.

**Confined or host.**
- `install`, `upgrade`, `refresh` and `show` carry `# idiot: host`: they
  need the network, gpgv, dpkg-deb and patchelf, and `show` reads core24's
  `dpkg.list`.
- `search` and `remove` touch only idiot's state but run idiot-helper,
  which (patched for core24 like every libexec binary) only runs host-side,
  so by CLAUDE.md's rule they are host commands too. `list` is plain sh
  over `state/installed` and runs confined.
- From a source install there's no shipped index or patched patchelf, so
  every subcommand fails early with "comes with the snap".

## Risks / Trade-offs

- [A package reads data from a compiled-in `/usr/...` path that isn't
  known] → It runs but misbehaves. A new row in `share/pkg-env` fixes it.
  The mount-namespace idea is the general fix, and is deferred.
- [Python and Perl tools need the interpreter's own version] → core24's
  python3 is 3.12, the same as noble's. Perl isn't in core24, so it comes
  from the archive with `PERL5LIB`. Both are untested beyond the spike's
  vim.
- [Resolving and merging on a slow armhf or riscv64 device] → The merged
  index is built once per refresh. Resolving is then one pass over a TSV.
  Time it in the bare-host run.
- [Upgrade replaces a library a running command has mapped] → `mv` over
  the old file leaves the running process with the old inode, as dpkg
  does.
- [Two packages ship the same path] → The one installed last wins. File
  ownership is a count over `state/files`, so removal keeps a file until
  no package owns it.
- [The snapshot service changes or goes away] → It's only a fallback.
  While noble is supported, the archive has every file a current index
  names.
- [A user adds `pkg/bin` to their own PATH ahead of the system] → Their
  choice. idiot never changes PATH, and the docs show adding it at the end.

## Migration Plan

Nothing to migrate. The feature is new and its state lives only under
`pkg/`. `make purge` and removing the snap delete it with the rest of the
data directory. Rollback: a snap revert leaves `pkg/` in place, and an older
idiot ignores it.

**Snapshot pin: `20261130T000000Z`.**
- The spike fetched and verified noble's `InRelease` and `Packages.xz`
  from this timestamp.
- The release pocket hasn't changed since noble was released, so any later
  date gives the same index. Pinning one only fixes the snapshot URLs the
  fallback uses.
- Moving the pin is a one-line change in snapcraft.yaml, but there's no
  reason to move it within noble.

**`idiot clean pkg`.**
- It lists `${IDIOT_CACHE_DIR}/pkg` (lists, `merged.idx`, `debs/`) with its
  size (`du -sh`), and removes it on a yes. Plain `idiot clean` includes it.
- It checks the pkg `lock` first and leaves the cache alone while it's
  held.
- `root/`, `bin/` and `state/` are under the data directory, not the cache,
  so installed commands keep running.
- The next install or upgrade refetches about 6 MB and rebuilds the merged
  index. Until then, `pkg search` falls back to the shipped release index
  alone.
- Under the snap, clean is already a host command, and the pkg target
  needs nothing more. That can be added
  without touching this design.
