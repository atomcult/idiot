## ADDED Requirements

### Requirement: Signing from the writer
`idiot assertion new` and `idiot assertion edit` SHALL be able to sign
the draft they write, as `idiot assertion sign` signs it. When signing is
asked for, the writer SHALL:
1. write the JSON draft exactly as without signing;
2. sign that file with the same key choice, store check, `snap sign`
   run and signature report as `idiot assertion sign`.

Ways to ask for it:
- **In the draft sheet,** `s` SHALL write and sign. It SHALL refuse
  while the draft has errors, as `w` does. The sheet SHALL only record
  the choice: the key picker and `snap sign`'s passphrase prompt SHALL
  run on the terminal after the sheet closes, and the sheet SHALL never
  see a key or a passphrase.
- **`--sign`** SHALL do the same without the sheet. `-k <key>` SHALL
  choose the key (otherwise the key is picked as `idiot assertion sign`
  picks it). `--chain` and `--no-chain` SHALL choose whether the account
  and account-key assertions are appended. `-k`, `--chain` and
  `--no-chain` SHALL also apply to `s` in the sheet.
- **`--sign` with `-o -`** SHALL fail before anything is written,
  saying a signed assertion is written to a file.

The footer and `?` SHALL list `s` for every type but a confdb-control,
which the device signs. For a confdb-control, `--sign` SHALL fail saying
so.

A system-user SHALL be signed with `--chain` unless `--no-chain` is
given. Other types SHALL be signed without it unless `--chain` is given.

The signed file SHALL be named and placed as `idiot assertion sign`
names it, beside the draft:
- **From `idiot assertion new`,** an existing signed file SHALL be
  refused.
- **From `idiot assertion edit`,** an existing signed file SHALL be
  replaced, saying so on stderr.

`idiot assertion sign --force` SHALL likewise replace an existing output
file. Without `--force` it SHALL refuse as before.

When signing fails (no keys, a refused passphrase, `snap sign` failing,
or an existing file from `new`), the JSON draft SHALL stay written. The
command SHALL exit non-zero and say how to sign it later: `idiot
assertion sign <draft>`.

After writing a draft without signing, the writer SHALL end with a line
on stderr saying how to sign it (`Sign it with: idiot assertion sign
<draft>`). For a confdb-control it SHALL point to `idiot vm control`
instead.

#### Scenario: Write and sign from the sheet
- **WHEN** the user presses `s` in a system-user's sheet for `alice`, picks key `brand-key`, and types the passphrase
- **THEN** `alice.json` and `alice.assert` are both written, `alice.assert` holds the system-user followed by its account and account-key assertions, and stderr reports the signature

#### Scenario: s refused with errors
- **WHEN** the draft has an error and the user presses `s`
- **THEN** the sheet stays open saying how many errors remain, and nothing is written

#### Scenario: Signing on the command line
- **WHEN** the user runs `idiot assertion new model --sign -k brand-key --no-edit` with every header given
- **THEN** the draft and `<model>.model` are written, and the model has no chain appended

#### Scenario: No chain for a system-user
- **WHEN** the user runs `idiot assertion new system-user --sign --no-chain` and accepts the defaults
- **THEN** `<username>.assert` holds only the system-user

#### Scenario: Signing to stdout refused
- **WHEN** the user runs `idiot assertion new system-user --sign -o -`
- **THEN** the command fails before asking anything, saying a signed assertion is written to a file

#### Scenario: Re-signing after an edit
- **WHEN** `kiosk.json` and `kiosk.model` exist and the user runs `idiot assertion edit kiosk.json` and presses `s`
- **THEN** `kiosk.json` has the raised revision, `kiosk.model` is replaced by the new signature, and stderr says it was replaced

#### Scenario: A signed file in the way of new
- **WHEN** `alice.assert` exists and the user writes a new system-user `alice` with `s`
- **THEN** `alice.json` is written, signing is refused because `alice.assert` exists, and the command exits non-zero naming `idiot assertion sign alice.json --force`

#### Scenario: Passphrase refused
- **WHEN** `snap sign` fails because the passphrase is wrong
- **THEN** the draft stays written, nothing signed is written, and stderr says `idiot assertion sign <draft>` signs it later

#### Scenario: The hint after a plain write
- **WHEN** the user writes a system-user with `w`
- **THEN** stderr ends with `Sign it with: idiot assertion sign alice.json`

#### Scenario: Replacing with sign --force
- **WHEN** `kiosk.model` exists and the user runs `idiot assertion sign kiosk.json --force -k brand-key`
- **THEN** `kiosk.model` is replaced with the new signature
