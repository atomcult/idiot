## ADDED Requirements

### Requirement: Renewed credentials are kept
When the store asks for a credential's discharge to be renewed and
Ubuntu SSO gives a new one, idiot SHALL save the renewed credential to
the saved credential file it was read from, so later commands don't
renew again. The saved file SHALL:
- change only in its discharge macaroon;
- be replaced atomically, by writing a new file in the same directory
  and renaming it over the old one, so a reader never sees a partial
  credential, and two commands renewing at once leave one whole
  credential;
- keep its modification time, so a cached account status stays current.

A saved file SHALL NOT be written when no renewal happened, when the
renewal failed, or when the credential in use didn't come from it.

The active credential (`UBUNTU_STORE_AUTH`) SHALL be matched with the
saved file `IDIOT_ACTIVE_CRED` names. When that file holds the same root
macaroon, idiot SHALL use the file's credential for the request, and
save a renewal to it. When it holds a different root macaroon, or there
is no such file, idiot SHALL use `UBUNTU_STORE_AUTH` as it is and SHALL
NOT read or write any saved file.

No part of a credential SHALL be printed, logged, or passed on a command
line while doing so.

#### Scenario: A renewal saved
- **WHEN** saved credential `work`'s discharge has lapsed and the user runs `idiot store list --cred work`
- **THEN** the listing succeeds, `work`'s file holds the renewed discharge with mode 0600 and its old modification time, and a second `idiot store list --cred work` doesn't contact Ubuntu SSO

#### Scenario: The active credential
- **WHEN** `idiot auth use work` was run, `work`'s discharge has lapsed, and the user runs `idiot store list`
- **THEN** the renewed credential is saved to `work`'s file, and the next `idiot store list` in that shell uses it without contacting Ubuntu SSO

#### Scenario: Set by hand
- **WHEN** `IDIOT_ACTIVE_CRED` is `work` but `UBUNTU_STORE_AUTH` holds another account's credential, and the store asks for a renewal
- **THEN** the renewal is used for that command only, and `work`'s file isn't read or changed

#### Scenario: A failed renewal
- **WHEN** the store asks for a renewal and Ubuntu SSO refuses it
- **THEN** the command reports the credential rejected and the saved file is unchanged

#### Scenario: The account cache stays current
- **WHEN** `work`'s account was cached, then a command renews and saves `work`'s credential, and the user runs `idiot auth list --tsv`
- **THEN** `work`'s line has its account with an empty fifth field (not `stale`)
