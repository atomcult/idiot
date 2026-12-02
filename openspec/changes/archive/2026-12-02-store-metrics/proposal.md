# Proposal: store-metrics

## Why

Every credential `idiot auth add` makes already asks for `package_metrics`,
but nothing in idiot reads metrics: publishers still need `snapcraft
metrics` (or the web dashboard) to see how many devices run a snap, on
which channels and versions. That is the one store question idiot can't
answer today, and on Ubuntu Core (no snapcraft) there is no way to ask it
at all.

## What Changes

- New host command `idiot store metrics <snap> [--metric <name>] [--weekly]
  [--from YYYY-MM-DD] [--to YYYY-MM-DD] [--tsv | --json] [--cred <name>]`.
  It asks the store's metrics API for one metric of `<snap>` over a date
  range, as the publisher or a collaborator.
- Short metric names: `channel` (default), `version`, `os`, `country`,
  `arch` (installed base by each) and `device-change` (devices that added
  or removed the snap). `--weekly` asks for the weekly variant of any of
  them. The default range is the 30 days ending yesterday (the newest data
  the store has).
- On a terminal: a table with one row per series (a channel, a version, …),
  sorted by its latest value, each with a sparkline of the range and the
  latest value; the snap, metric and range in a heading on stderr.
  `--tsv` prints one `date series value` line per data point on stdout,
  `--json` the store's metric object, for scripts.
- The snap is looked up by name (the device info call idiot-store already
  makes), so it works for collaborators too, not only for the account's
  own snaps, and in a brand store.
- A credential without `package_metrics` gets a message naming the
  permission and the saved credentials that have it (or how to make one
  with `idiot auth add`); a snap the account doesn't publish or collaborate
  on, a range with no data, and a metric the store failed to compute each
  get their own message.
- idiot-store gains a `metrics` subcommand that prints tab-separated lines
  for the shell to draw (or the JSON object with `--json`).

stdout: `idiot store metrics` writes the requested data there (the table,
TSV or JSON) and nothing else; messages stay on stderr. Nothing new is
queued in the eval file: the command is a host command and changes no
environment variable.

Dependencies: none new. idiot-store already has the HTTP client, the
credential handling and serde_json; the shell side uses awk, which every
host has. The snap stages nothing new.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `store`: a new requirement for `idiot store metrics`, and `store
  metrics` joins the queries the "Credential for store queries"
  requirement covers (active credential or `--cred`, missing permissions
  named, host command).

## Impact

- `cmd/store/metrics` (new), `cmd/store/help`.
- `tools/idiot-store`: `main.rs` (the `metrics` subcommand and its
  arguments), a new `store/metrics.rs` (request, response parsing,
  refusals) and `cmd/metrics.rs` (the lines it prints), a fixture under
  `src/testdata/store/`.
- Docs: README, `skills/using-idiot/SKILL.md` (Tasks table),
  `skills/using-idiot/references/commands.md`.
- `tests/bare-host.d/store`: the command's help and its refusal without a
  credential (no live metrics call: bare-host has no publisher
  credential).
