## MODIFIED Requirements

### Requirement: Creating a credential
`idiot auth add <name>` SHALL create a new store credential without
snapcraft. It SHALL ask on the terminal for the Ubuntu One email and
password (the password never echoed or drawn), and for a one-time
password only when the account requires two-factor authentication.

On a terminal that can hold it, it SHALL ask in the login card (see
terminal-ui, "Inline cards"), which shows the credential's name, its
store, and the values below, each editable before logging in:
- the permissions as a checklist;
- the snaps and channels as comma-separated lists;
- the expiry, as `<N>d` or an ISO 8601 date or date/time.

In the card, the password SHALL be shown only as one dot per character. A
login the store refuses SHALL be said in the card, keeping the email and
clearing the password (or the one-time password) for another try; after
the third refusal, or when the user cancels, it SHALL save nothing and
exit non-zero. Elsewhere (`IDIOT_UI=plain`, or a terminal the card can't
use) it SHALL ask with line prompts as before, and with `--permissions`
and no value it SHALL offer the permissions in a picker.

The credential SHALL carry:
- the permissions given by `--permissions <list>`, or picked interactively
  with `--permissions` and no value, defaulting to `package_access`,
  `package_manage`, `package_metrics`, `package_push`, `package_register`,
  `package_release` and `package_update`;
- the snaps given by `--snaps <list>` and channels given by
  `--channels <list>`, unrestricted by default;
- the expiry given by `--expires` as an ISO 8601 date/time or `<N>d` days
  from now, defaulting to one year from now.
It SHALL refuse a name that already exists, an expiry in the past, or an
unknown permission, before prompting; in the card, an expiry in the past
or one it can't read SHALL be refused where it is typed. It SHALL save
nothing if the login fails, and SHALL never print, draw or log the
password, the one-time password or the credential.

#### Scenario: New credential
- **WHEN** the user runs `idiot auth add work` and enters valid credentials
- **THEN** a credential named `work` is saved with the default permissions, no snap or channel restriction and a one-year expiry, and a confirmation is printed on stderr

#### Scenario: Scoped credential
- **WHEN** the user runs `idiot auth add ci --permissions package_push,package_release --snaps my-gadget --channels edge --expires 30d`
- **THEN** `idiot auth status` for `ci` lists only those two permissions, the `edge` channel, and an expiry 30 days out

#### Scenario: Permission picker
- **WHEN** the user runs `IDIOT_UI=plain idiot auth add ci --permissions` and selects two permissions in the picker
- **THEN** the credential carries exactly those two permissions

#### Scenario: Two-factor account
- **WHEN** the account has two-factor authentication enabled
- **THEN** the user is asked for a one-time password after the password, and the credential is saved once it is accepted

#### Scenario: Failed login
- **WHEN** the store rejects the email or password three times
- **THEN** the store's error message is shown each time, no credential file is created, and the exit status is non-zero

#### Scenario: Existing name
- **WHEN** a credential named `work` exists and the user runs `idiot auth add work`
- **THEN** the command fails telling the user to remove it first, without prompting

#### Scenario: Expiry in the past
- **WHEN** the user runs `idiot auth add ci --expires 2020-01-01`
- **THEN** the command fails before prompting and saves nothing

#### Scenario: snapcraft not installed
- **WHEN** snapcraft is not installed
- **THEN** `idiot auth add` and `idiot auth status` still work

#### Scenario: The login card
- **WHEN** the user runs `idiot auth add work` on an 80×24 terminal
- **THEN** a card titled with the credential's name shows the active store, the default permissions, no snap or channel restriction, an expiry a year out, and the email and password fields

#### Scenario: Another try
- **WHEN** the user types the wrong password in the card and Ubuntu One refuses it
- **THEN** the card says so, the email is still filled in, the password field is empty and has the focus, and nothing is saved yet

#### Scenario: Permissions in the card
- **WHEN** the user unticks `package_register` in the card's checklist and logs in
- **THEN** the credential carries the other six default permissions, and `idiot auth status` lists them

#### Scenario: Expiry typed in the card
- **WHEN** the user types `30d` for the expiry in the card
- **THEN** the card shows the date 30 days out, and the saved credential and its expiry record carry it

#### Scenario: Two-factor in the card
- **WHEN** the account has two-factor authentication enabled and the user logs in from the card
- **THEN** a one-time password field appears only after Ubuntu One asks for it, and the credential is saved once it is accepted

#### Scenario: Plain prompts under script
- **WHEN** the user runs `idiot auth add ci` under `script` with its output going to a file
- **THEN** no card is drawn and `Email:` is asked on a line, as before
