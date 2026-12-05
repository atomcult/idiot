# Spec Delta

## ADDED Requirements

### Requirement: A definition's keys checked as ubuntu-image checks them
`idiot image check` SHALL report as an error whatever ubuntu-image itself
refuses in a definition's keys, at the key's path: a value of the wrong
type; a value outside a key's fixed set (`rootfs.pocket` and
`customization.pocket`, a user's `password-type`, a rootfs tarball's
`compression`); a missing required field of a list entry or of the chosen
root filesystem source (a seed's `urls` and `names`, a tarball's `url`); a
PPA name that isn't `owner/name`; a private PPA (one with `auth`) without
a `fingerprint`; a tarball `sha256sum` that isn't 64 hexadecimal digits;
and a `manual` path that must be absolute and isn't. It SHALL report a key
the schema doesn't have as a warning at any depth, and SHALL NOT be
stricter than ubuntu-image about a key ubuntu-image accepts.

#### Scenario: A private PPA without a fingerprint
- **WHEN** a definition has an extra PPA with `auth` and no `fingerprint`
- **THEN** `idiot image check` reports an error at that PPA saying a private PPA needs its key's fingerprint, and exits non-zero

#### Scenario: A pocket outside the set
- **WHEN** a definition has `customization.pocket: backports`
- **THEN** `idiot image check` reports an error at `customization.pocket` naming the pockets it takes

#### Scenario: A seed without names
- **WHEN** a definition's root filesystem is a seed with `urls` and no `names`
- **THEN** `idiot image check` reports an error at `rootfs.seed.names`

#### Scenario: An unknown key below the top
- **WHEN** an fstab entry has a key `colour`
- **THEN** `idiot image check` reports a warning at that key and still passes
