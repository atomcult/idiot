# Spec Delta

## ADDED Requirements

### Requirement: Control characters in store text
Text the store gives idiot and idiot prints (a snap's name, summary,
title and version, a publisher's or member's display name and username,
a store's name, a channel), on the terminal and in every `--tsv` form,
SHALL have each control character (C0, DEL and C1; tab and newline
already become spaces so a value stays one field) printed in a visible
escaped form (`\x1b` for ESC), never as itself.

#### Scenario: A summary with an escape sequence
- **WHEN** the store's answer to `idiot store search foo` has a summary holding ESC `[31m`
- **THEN** the line printed for that snap shows `\x1b[31m` and holds no ESC byte

#### Scenario: Machine-readable too
- **WHEN** a member's display name holds a BEL character and the user runs `idiot store members --tsv`
- **THEN** that field holds `\x07` and no BEL byte, and the line still has the same number of tab-separated fields

## MODIFIED Requirements

### Requirement: Fetched assertion output
By default `idiot assertion fetch` SHALL print on stdout the summary and
signature status `idiot assertion show` prints for the fetched stream,
with the same model cross-checks on stderr and the same exit status, and
`--no-verify` SHALL skip the signature check as it does there. With
`--raw` it SHALL print the assertion stream, and nothing else, on stdout:
each assertion byte for byte as the store served it, separated by a blank
line as `snap known` prints them, so it can be piped to `snap ack /dev/stdin`
or `idiot assertion show -`. With `-o <file>` it SHALL write that stream
to the file, replacing it only once the whole stream has been fetched,
print nothing on stdout, and say on stderr how many assertions it wrote
and where. When `<file>` is a directory, or its directory doesn't exist,
it SHALL fail before fetching, saying so, and write nothing. `--raw` and
`-o` SHALL NOT both be given. Messages and progress SHALL go to stderr.

#### Scenario: Human-readable
- **WHEN** the user runs `idiot assertion fetch account canonical`
- **THEN** stdout shows `type: account`, account `canonical`, its signing key, and its signature status, as `idiot assertion show` would for the same assertion

#### Scenario: Raw to stdout
- **WHEN** the user runs `idiot assertion fetch --raw account-key BWDEoaqyr25nF5SNCvEv2v7QnM9QsfCc0PBMYD_i2NGSQ32EF2d4D0hqUel3m8ul | head -1`
- **THEN** the line printed is `type: account-key`

#### Scenario: To a file
- **WHEN** the user runs `idiot assertion fetch --chain -o hello.assert snap-revision hello-world 29`
- **THEN** `hello.assert` holds the stream, stdout is empty, and stderr says how many assertions were written to `hello.assert`

#### Scenario: Failed fetch leaves the file alone
- **WHEN** `hello.assert` exists and `idiot assertion fetch -o hello.assert account no-such-account` fails
- **THEN** `hello.assert` is unchanged

#### Scenario: A directory given as the file
- **WHEN** `out/` is a directory and the user runs `idiot assertion fetch -o out account canonical`
- **THEN** the command fails saying `out` is a directory, before asking the store, and nothing is written into `out/`
