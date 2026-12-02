## MODIFIED Requirements

### Requirement: Signing an assertion
`idiot assertion sign <file.json> [-k <key>] [--chain] [-o <file>|-o -]`
SHALL run `check` and then sign the assertion with `snap sign`, passing the
key's name with `-k` and `--chain` when given.

Choosing the key:
- Without `-k`, on a terminal, it SHALL pick the key from the keys `snap
  keys` lists, preselecting a key registered to the assertion's
  `authority-id`.
- Without a terminal, it SHALL use snap's `default` key.
- With no keys, it SHALL fail saying how to create one (`snap create-key
  <name>`) and register it (`idiot auth keys register <name>`).

Before signing, it SHALL look up the key's account-key in the store, as
`idiot auth keys` does. It SHALL warn on stderr, and still sign, when:
- the key isn't registered (pointing at `idiot auth keys register <key>`);
- the key is registered to another account than `authority-id`;
- the store can't be reached.

It SHALL write the signed assertion:
- to `-o <file>`, or to stdout with `-o -`;
- by default beside the input, as `<name>.model` for a model and
  `<name>.assert` otherwise;

refusing to overwrite an existing file. A system-user's file SHALL be mode
0600. It SHALL then report the signed assertion's signature status on
stderr, as `idiot assertion show --remote` determines it. For a validation
set written to a file, it SHALL end with a line on stderr suggesting
`idiot assertion push <file>`; for a model written to a file, with a line
suggesting `idiot image build <file>`. It SHALL exit
non-zero, writing nothing, when `check` finds an error or `snap sign`
fails. It SHALL never read, copy, export or print a private key or
passphrase, and SHALL leave the passphrase prompt to `snap sign`. It SHALL
be a host command.

#### Scenario: Signed and verified
- **WHEN** the user runs `idiot assertion sign kiosk.json -k brand-key` and `brand-key` is registered to the model's `authority-id`
- **THEN** `kiosk.model` holds the signed model (starting `type: model`), and stderr reports it `verified`

#### Scenario: Key for another account
- **WHEN** the chosen key is registered to account `xyz789` and the model's `authority-id` is `abcDEF123`
- **THEN** stderr warns that the key belongs to `xyz789`, not `abcDEF123`, before `snap sign` runs

#### Scenario: Unregistered key
- **WHEN** the chosen key `scratch` isn't registered to any account
- **THEN** stderr warns that it isn't registered and suggests `idiot auth keys register scratch`, and the assertion is still signed

#### Scenario: Invalid draft
- **WHEN** the user signs a draft that `check` reports an error for
- **THEN** the errors are printed, `snap sign` isn't run, and nothing is written

#### Scenario: No keys
- **WHEN** `snap keys` lists no keys and the user runs `idiot assertion sign kiosk.json`
- **THEN** the command fails explaining `snap create-key` and `idiot auth keys register`

#### Scenario: To stdout
- **WHEN** the user runs `idiot assertion sign kiosk.json -k brand-key -o - | idiot assertion show -`
- **THEN** stdout carries only the signed assertion, and the inspection summarises it

#### Scenario: Push suggested
- **WHEN** the user signs the validation-set draft `base-set-4.json` and `base-set-4.assert` is written
- **THEN** stderr ends with a line suggesting `idiot assertion push base-set-4.assert`

#### Scenario: Image build suggested
- **WHEN** the user signs the model draft `kiosk.json` and `kiosk.model` is written
- **THEN** stderr ends with a line suggesting `idiot image build kiosk.model`

#### Scenario: No suggestion on stdout
- **WHEN** the user signs a model with `-o -`
- **THEN** stderr has no `idiot image build` line
