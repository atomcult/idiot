# Proposal

## Why

`idiot pkg` only installs from Ubuntu's main and universe. Plenty of the
tools developers want aren't there, or only in old versions:
- newer toolchains and interpreters from a PPA (deadsnakes' Pythons, for
  example);
- vendor tools from a vendor's own apt repository;
- restricted and multiverse packages (firmware tools, non-free utilities).

On Ubuntu Core there's no apt to add them with. So without this, idiot pkg
is the only installer on the device, and it can't reach them.

## What Changes

- **Ubuntu's restricted and multiverse components** join main and
  universe. The shipped index covers all four components of the release
  pocket, and refresh fetches all four for `-updates` and `-security`.
- **New `idiot pkg source` subcommands** for other package sources:
  - **`idiot pkg source add ppa:<owner>/<name>`:**
    - looks the PPA up on Launchpad;
    - downloads its signing key from keyserver.ubuntu.com;
    - shows the key's fingerprint and asks once on the terminal (`--yes`
      for scripts);
    - fetches its index.
  - **`idiot pkg source add <name> <url> <suite> <component>... --key
    <file>`** adds any other apt repository, with the key the user gives,
    as apt's `signed-by` does.
  - **`idiot pkg source list`** prints each source on stdout: name, URL,
    suite, components, fingerprint, and how many installed packages come
    from it.
  - **`idiot pkg source remove <name>`** refuses while packages from that
    source are installed, naming them.
- **Each source's `InRelease` is verified only with that source's own
  key**, and the signer must have the fingerprint recorded when the source
  was added. Ubuntu's key never vouches for a source, nor a source's key
  for Ubuntu.
- **A source provides only what you name from it:**
  - `idiot pkg install ppa:deadsnakes/ppa/python3.13` or
    `idiot pkg install --from <source> <package>...` installs those
    packages from that source.
  - Their dependencies come from Ubuntu when Ubuntu has a version that
    fits, and from the same source only when it doesn't.
  - Adding a source never changes what any other install or upgrade
    picks.
  - `upgrade` keeps each package on the source it was installed from.
- **Reporting:**
  - `pkg list` and `pkg show` say which source a package comes from.
  - `pkg search` searches the sources too, and shows `<source>/<package>`
    for theirs.
  - `refresh` refreshes every source, and a source that fails
    verification is set aside with a message, like the update pockets.
- **Out of scope:**
  - private PPAs and authenticated repositories (credentials);
  - repositories without an `InRelease` (only a detached `Release.gpg`);
  - `deb822` `.sources` file import.

stdout: `pkg source list` prints data. Nothing else changes for stdout or
the eval file.

## Capabilities

### New Capabilities
<!-- none: sources are part of the pkg capability -->

### Modified Capabilities
- `pkg`:
  - "Where packages come from": the four Ubuntu components, plus added
    sources, each verified with its own key.
  - "Listing, searching and showing": sources shown.
  - New: "Package sources" (add, list, remove).
  - New: "Installing from a source" (only what's named, and where its
    dependencies come from).

## Impact

- `cmd/pkg/source/`: `help`, `add`, `list`, `remove`, a group of its own
  under `pkg`.
- `share/pkg.sh`:
  - sources under `${IDIOT_PKG_DIR}/sources/<name>/` (`source`,
    `keyring.gpg`);
  - refresh loops over Ubuntu's pockets and every source;
  - per-source fingerprint check;
  - `<source>/<pkg>` and `--from` parsing.
- `tools/idiot-helper`:
  - `pkg-dearmor` (an ASCII-armoured key to a binary keyring; core26 and
    Core 22/24 have no gpg);
  - `pkg-ppa` (read Launchpad's archive JSON: fingerprint, private,
    status);
  - `pkg-resolve --from <source>=<pkg>`, which applies the source rule;
  - the index's pocket column carries the source name.
- `snap/snapcraft.yaml`: `pkg-index` strips four components. About 0.5 MB
  compressed more in the shipped index.
- Network: api.launchpad.net and keyserver.ubuntu.com, only from `pkg
  source add ppa:…`, plus each source's own URL from refresh and install.
  All of them through idiot-fetch.
- Runtime dependencies: none new; gpgv as now.
- Depends on the core26 change (resolute, every-version resolver, base
  name). Archive core26 first; this change's pkg deltas are written
  against core26's text.
- Docs: README, the using-idiot skill. Tests: `tests/bare-host.d/pkg`, and
  the helper's unit tests.
