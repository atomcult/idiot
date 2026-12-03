## ADDED Requirements

### Requirement: A Model Service token at login
When `idiot auth add` logs in with `store_admin` among the permissions,
it SHALL also get a Model Service token for the account at once, while
the login is fresh enough to exchange, and save it as "The Model Service
token" in the store spec describes.

Getting the token SHALL NOT fail the command. If the exchange fails, the
credential SHALL still be saved, with a warning on stderr saying Model
Service lookups will ask for their own login.

A credential without `store_admin` SHALL get no token, and nothing SHALL
be said about it.

#### Scenario: Token with store_admin
- **WHEN** the user runs `idiot auth add ce-admin --permissions store_admin,package_access` and logs in
- **THEN** the credential is saved, and `idiot store models` within the next 24 hours needs no login

#### Scenario: Exchange refused
- **WHEN** the exchange fails during `idiot auth add ce-admin --permissions store_admin`
- **THEN** the credential is still saved, and stderr warns that Model Service lookups will ask for their own login

#### Scenario: No store_admin
- **WHEN** the user runs `idiot auth add work` with the default permissions
- **THEN** no Model Service token is requested
