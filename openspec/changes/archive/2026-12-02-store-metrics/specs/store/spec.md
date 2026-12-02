## MODIFIED Requirements

### Requirement: Credential for store queries
`idiot store check`, `idiot store channels`, `idiot store list --account`,
`idiot store snaps`, `idiot store browse` and `idiot store metrics` SHALL
use the active credential, or the saved credential named by `--cred <name>`
for that call only, without changing any environment variable. They SHALL
fail with `credentials '<name>' not found` for an unknown name. A query
that needs a permission the credential lacks SHALL say which permission is
missing and name the saved credentials that have it (read offline from
each credential), or say that none does and how to create one (`idiot auth
add <name> --permissions …`). No query SHALL print, log or pass on a
command line any part of a credential, and all SHALL be host commands.

#### Scenario: Another credential for one call
- **WHEN** credential `work` is active and the user runs `idiot store snaps --cred ce-admin`
- **THEN** the query uses `ce-admin`, and afterwards `work` is still the active credential

#### Scenario: Missing permission named
- **WHEN** the active credential lacks `store_admin`, saved credential `ce-admin` has it, and the user runs `idiot store snaps` as an admin of the active store
- **THEN** stderr says the full list needs `store_admin` and suggests `idiot store snaps --cred ce-admin`

#### Scenario: Unknown credential
- **WHEN** the user runs `idiot store list --account --cred nope` and no credential `nope` is saved
- **THEN** the command fails with `credentials 'nope' not found` and contacts nothing

#### Scenario: Browsing with another credential
- **WHEN** credential `work` is active and the user runs `idiot store browse --cred ce-admin --tsv`
- **THEN** the snap list and channel maps are read with `ce-admin`, and afterwards `work` is still the active credential

#### Scenario: Metrics with another credential
- **WHEN** credential `work` is active and the user runs `idiot store metrics ce-dummy --cred publisher`
- **THEN** the metrics are read with `publisher`, and afterwards `work` is still the active credential

## ADDED Requirements

### Requirement: Store metrics
`idiot store metrics <snap>` SHALL print one metric of `<snap>` from the
active store's metrics, as the credential's account sees it (the
publisher or a collaborator). `--metric <name>` SHALL pick the metric:
`channel` (the default), `version`, `os`, `country` or `arch` for the
installed base by each, or `device-change` for the devices that added or
removed the snap; `--weekly` SHALL ask for the weekly variant of any of
them instead of the daily one. Any other name SHALL fail listing the valid
ones, before contacting the store. `--from <YYYY-MM-DD>` and `--to
<YYYY-MM-DD>` SHALL bound the range, by default the 30 days ending
yesterday; a malformed date, a `--from` after `--to` or a `--to` after
yesterday SHALL fail before contacting the store. The snap SHALL be found
by name in the active store (sending its ID, as snapd does), so a
collaborator's or a brand store's snap works the same as the account's
own.

On a terminal it SHALL print on stdout one row per series (a channel, a
version, a country, …), sorted by the series' latest value, largest
first: the series name, a sparkline of its values over the range and its
latest value; the snap, metric and range SHALL be a heading on stderr.
`--tsv` SHALL instead print one tab-separated line per data point (date,
series, value; `-` for a day with no value) and `--json` the store's
metric object (status, metric name, dates and series), both without
colour. Nothing SHALL be written to stdout before the store has answered.

The command SHALL need a credential: without one it SHALL fail saying
metrics need a credential with `package_metrics` and how to get one. A
credential without `package_metrics` SHALL fail as the "Credential for
store queries" requirement says for a missing permission. A snap the store
doesn't show SHALL fail suggesting `idiot store check <snap>`; a snap the
account neither publishes nor collaborates on SHALL fail saying only its
publisher and collaborators can read its metrics. When the store has no
data for the range it SHALL say so (new snaps' metrics appear a day or so
later) and exit 0 with nothing on stdout; when the store reports that it
failed to compute the metric it SHALL say so and exit with the store-error
status.

#### Scenario: Installed base by channel
- **WHEN** the active credential publishes `ce-dummy` and the user runs `idiot store metrics ce-dummy` on a terminal
- **THEN** stdout has one row per channel with a sparkline over the last 30 days and the latest device count, the largest channel first, and stderr names the snap, the metric and the range

#### Scenario: Weekly versions over a range
- **WHEN** the user runs `idiot store metrics ce-dummy --metric version --weekly --from 2026-09-01 --to 2026-11-29`
- **THEN** the store is asked for the weekly installed base by version over that range, and each row is a version

#### Scenario: Machine-readable
- **WHEN** the user runs `idiot store metrics ce-dummy --tsv | sort -k3 -n`
- **THEN** every line is a date, a series name and a value separated by tabs, with no colour and no heading

#### Scenario: Unknown metric
- **WHEN** the user runs `idiot store metrics ce-dummy --metric downloads`
- **THEN** the command fails listing `channel`, `version`, `os`, `country`, `arch` and `device-change`, and contacts nothing

#### Scenario: Missing permission
- **WHEN** the active credential lacks `package_metrics`, saved credential `publisher` has it, and the user runs `idiot store metrics ce-dummy`
- **THEN** stderr says metrics need `package_metrics` and suggests `idiot store metrics ce-dummy --cred publisher`

#### Scenario: Not the publisher
- **WHEN** the account neither publishes nor collaborates on `hello-world`
- **THEN** `idiot store metrics hello-world` fails saying only its publisher and collaborators can read its metrics

#### Scenario: No data yet
- **WHEN** `new-snap` was registered today and the store answers with no data
- **THEN** stderr says the store has no metrics for that range yet, stdout is empty and the command exits 0

#### Scenario: No credential
- **WHEN** no credential is active and the user runs `idiot store metrics ce-dummy`
- **THEN** the command fails saying metrics need a credential with `package_metrics` (`idiot auth add <name>` or `idiot auth use <name>`), and contacts nothing
