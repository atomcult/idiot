# clean Specification

## Purpose

Removing development leftovers: LXD containers in snapcraft's `snapcraft`
project, snaps installed from local files (sideloaded, `x<N>` revisions),
and the `idiot pkg` download cache.

## Requirements

### Requirement: Confirmed removal
`idiot clean [containers|snaps|pkg] [-n] [-y]` SHALL remove LXD containers
in snapcraft's project (`containers`), sideloaded snaps (`snaps`), the
`idiot pkg` download cache (`pkg`: fetched update indexes, the merged
index and any leftover `.deb`s, never installed packages), or, with none
of those words, all three. It SHALL list everything it is about to remove,
the pkg cache with its size, and ask for confirmation on the terminal
before removing anything; only an explicit yes SHALL proceed. `-y`/`--yes`
SHALL skip the question. `-n`/`--dry-run` SHALL list without asking or
removing. When there is nothing to remove it SHALL say so and exit zero.
An unknown word SHALL fail naming it, and `idiot clean help` SHALL show the
usage. While an `idiot pkg` command is changing packages, `clean` SHALL
leave the pkg cache alone and say why.

#### Scenario: Confirmation declined
- **WHEN** the user runs `idiot clean snaps` and answers anything but yes
- **THEN** nothing is removed and the exit status is zero

#### Scenario: Non-interactive
- **WHEN** the user runs `idiot clean --yes`
- **THEN** the containers, the sideloaded snaps and the pkg cache are removed without a question

#### Scenario: Dry run
- **WHEN** the user runs `idiot clean containers --dry-run`
- **THEN** the containers are listed and none is deleted

#### Scenario: Old name
- **WHEN** the user runs `idiot clean all -n`
- **THEN** stderr notes that it is now `idiot clean`, and the containers, the sideloaded snaps and the pkg cache are listed and none is removed

#### Scenario: Pkg cache
- **WHEN** the user has installed packages with `idiot pkg` and runs `idiot clean pkg --yes`
- **THEN** the cache is gone, the installed commands still run, and the next `idiot pkg install` fetches the update indexes again

#### Scenario: Pkg busy
- **WHEN** `idiot pkg install` is running and the user runs `idiot clean pkg --yes`
- **THEN** the cache is left alone and `clean` says an `idiot pkg` command is running

### Requirement: Removal errors are visible
If removing a container or snap fails, the command SHALL show the underlying
error, continue with the remaining items, and exit non-zero at the end.

#### Scenario: snap remove needs root
- **WHEN** `snap remove` is refused for lack of privileges
- **THEN** the refusal is shown for that snap, the others are still attempted, and the exit status is non-zero
