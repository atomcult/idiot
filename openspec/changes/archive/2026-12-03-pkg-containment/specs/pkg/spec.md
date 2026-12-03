## ADDED Requirements

### Requirement: Packages stay inside the prefix
Whatever a package holds, `idiot pkg` SHALL never create, move, replace or
delete a file outside its prefix's root (`IDIOT_PKG_DIR/root`). Where a
file would go is decided by the tree as the change will leave it: what the
packages being installed ship, over what the root already holds.

An install, upgrade or reinstall SHALL fail before anything is moved into
the prefix, naming the package and the path, and leaving every installed
package as it was, when any of these is true of a package it would install:
- One of its files would sit in a directory that resolves outside the root.
  That covers a symlink with an absolute target, and a relative one that
  climbs out, whether it is the package's own or one already in the root.
- One of its file names holds a newline.
- Its index entry gives a package name that isn't a Debian package name
  (lowercase letters, digits, `+`, `-` and `.`, starting with a letter or
  digit).
- Its index entry gives a `.deb` file name that is empty, starts with a dot,
  or doesn't end in `.deb`.

A symlink inside the root that points outside it SHALL still be installed as
a file, as before: only putting files under it is refused.

When a change (remove, upgrade, reinstall, replacing a local package)
deletes files no package owns any more, it SHALL leave in place each file
whose directory resolves outside the root. It SHALL say which files it left
and why, and still complete.

#### Scenario: A file under a symlinked directory
- **WHEN** the user installs a local `.deb` that ships `usr/lib/x` as a symlink to a directory outside the prefix, and a file `usr/lib/x/payload`
- **THEN** the install fails naming the package and `usr/lib/x/payload`, nothing is written outside the prefix, nothing is installed, and the packages installed before are unchanged

#### Scenario: Through another package's symlink
- **WHEN** an installed package ships `usr/share/y` as a symlink to `../../../..`, and the user installs a local `.deb` with a file `usr/share/y/payload`
- **THEN** the install fails naming the package and the path, and nothing is written outside the prefix

#### Scenario: A newline in a file name
- **WHEN** the user installs a local `.deb` with a file whose name holds a newline
- **THEN** the install fails naming the package, and nothing is installed

#### Scenario: A link that stays inside
- **WHEN** a package ships `usr/bin/vi` as a symlink to `../lib/vim/vi`, and a file under a directory symlink whose target is inside the root
- **THEN** it installs as before

#### Scenario: A link to the host is still a link
- **WHEN** a package ships `usr/lib/ssl/certs` as a symlink to `/etc/ssl/certs`, with no files under it
- **THEN** it installs, and the symlink is in the root

#### Scenario: Removing never deletes through a link
- **WHEN** a file an installed package owned now sits under a directory that resolves outside the root, and the user removes the package
- **THEN** the package is removed, that file outside the root is not deleted, and idiot says it left it
