# Design: store-metrics

## Context

`idiot store` queries are host commands in sh that call idiot-store (Rust)
for anything that talks to the store, and read its tab-separated lines
(`cmd/store/channels` reading `idiot-store info`, `store browse` reading
`releases` with its `refused …` lines). idiot-store already has:

- `query::info`: the device API's `/v2/snaps/info/<snap>` with the
  `Snap-Device-Store` header and the credential, which gives the snap ID.
- `query::send`: the authenticated request, with the discharge refresh the
  store asks for and the 429/503 retries.
- `explore::releases_refusal`: how a dashboard call refuses (a 403 with
  `macaroon-permission-required` and the missing permission, else a
  403/404 for "not yours").
- `creds_with_permission` in `share/creds.sh`, which names the saved
  credentials that have a permission (read offline).

snapcraft's `metrics` command (the reference for the API) POSTs
`{"filters": [{"snap_id", "metric_name", "start", "end"}]}` to
`<dashboard>/dev/api/snaps/metrics` and reads `{"metrics": [{"status":
"OK"|"FAIL"|"NO DATA", "snap_id", "metric_name", "buckets": [dates],
"series": [{"name", "values": [int|null], "currently_released"}]}]}`. It
finds the snap ID in the account's own snaps, which leaves collaborators'
snaps out.

## Goals / Non-Goals

**Goals:**
- One metric per call, readable at a glance on a terminal and easy to
  script.
- The same credential rules and refusal messages as the other store
  queries.

**Non-Goals:**
- Several metrics or several snaps in one call (the API takes several
  filters; one is enough for the command, and scripts can loop).
- Charts beyond a one-line sparkline, or a full-screen explorer tab for
  metrics. Both can come later on the same `metrics` lines.
- Caching metrics: the data changes daily and a call is quick.

## Decisions

### `--weekly`, not `weekly-*` names

The store has six measures, each daily or weekly (twelve names). A
`--weekly` flag keeps the names to the six things you can measure and
makes the cadence an orthogonal choice, like `--from`/`--to`; `weekly-*`
names would double the list in the help and in the unknown-metric error
for no extra meaning. Mapping (`<m>` with `--weekly` → `weekly_<m>`):

| `--metric`      | store name                            |
|-----------------|----------------------------------------|
| `channel`       | `installed_base_by_channel`            |
| `version`       | `installed_base_by_version`            |
| `os`            | `installed_base_by_operating_system`   |
| `country`       | `installed_base_by_country`            |
| `arch`          | `installed_base_by_architecture`       |
| `device-change` | `daily_device_change` / `weekly_device_change` |

The mapping and validation live in the sh command (so a bad name fails
without starting idiot-store) and idiot-store takes the store's own name,
so it stays a thin client.

### The snap ID from the info lookup

idiot-store `metrics` first calls `query::info` with the credential and
the active store's ID, exactly as `info` does. That works for any snap the
store shows the credential (a collaborator's, a private snap, a brand
store's) instead of only the account's own registered names, which is
where snapcraft's lookup falls short. A `None` (404) maps to the same
"store doesn't show it" exit as `info` (3, with a recognisable message),
and the shell suggests `idiot store check <snap>` as `store channels` does.

### Dates computed in sh, checked in both

The shell computes the defaults (`date -u -d yesterday`, `-d '30 days
ago'`; GNU date on Classic and Core) and validates `--from`/`--to` with a
`YYYY-MM-DD` pattern and `date -d` before anything else runs. idiot-store
re-checks the format (it's a public subcommand) but doesn't compute
defaults: `--from` and `--to` are required there.

### What idiot-store prints

```
status	OK|NO DATA|FAIL
date	<d1>	<d2>	…	<dn>
series	<name>	<released 1|0|->	<v1>	<v2>	…	<vn>   (one per series; - for null)
```

or one `refused permission <p>` / `refused not-collaborator` line (exit
0, as `releases` does) for a refusal the shell explains. `--json` prints
the store's metric object instead (re-serialised by serde_json, pretty),
after the same refusal handling. A 401 that survives the refresh is exit
2 (credential rejected), anything else exit 3, as for every other query.

Wide lines (one value per day) keep the parsing in awk simple: the shell
turns them into the `--tsv` long format (`date series value`) or the
table. Long format is what `sort`, `awk` and spreadsheets want; the wide
form is only the internal protocol.

### Drawing the table in awk

`cmd/store/metrics` draws like `store channels`: `stdout_colors`, then
awk. Each series row: the name (padded to the longest), a sparkline
(`▁▂▃▄▅▆▇█`, scaled to that series' own min..max so the shape of small
series shows; a flat series is all `▄`; a missing day is a space) and the
latest non-null value, right-aligned. Rows are sorted by that latest
value, largest first. When the range is wider than the terminal leaves
room for (`tput cols`, default 80), consecutive days are averaged into
one cell so the sparkline fits. Series the store marks as not currently
released (a closed channel, an old version) are drawn dim.

The heading (`ce-dummy — installed base by channel, daily, 2026-11-01 →
2026-11-30`) goes to stderr so `idiot store metrics ce-dummy > out.txt`
keeps only the table.

### Refusals in sh

`refused permission package_metrics` → the "Credential for store
queries" message: `creds_with_permission package_metrics` names the saved
credentials that have it and suggests `idiot store metrics <snap> --cred
<first>`, else `idiot auth add <name>` (whose default permissions include
`package_metrics`). `refused not-collaborator` → "only <snap>'s publisher
and collaborators can read its metrics". No credential at all is checked
in sh (`query_cred` returns 1) before idiot-store runs.

## Risks / Trade-offs

- [The metrics API answers a snap the account doesn't own with something
  other than 403/404] → checked live on 2026-12-02: for a snap the
  account doesn't publish (`hello-world`) the store answers 403
  `macaroon-permission-required` naming `package_metrics`, even to a
  credential that has it. idiot-store therefore reports a missing
  permission only when the credential's own caveats (read offline) lack
  it, and `not-collaborator` otherwise. The counts matched `snapcraft
  metrics` for the same snap and days.
- [The store limits how long a range may be] → unknown; a store error is
  passed on verbatim (`400: <message>`), which names the limit if there
  is one. No client-side cap is invented.
- [Sparklines need a UTF-8 terminal] → the table is only drawn on a
  terminal; with `LANG`/`LC_ALL` not UTF-8 the sparkline uses ASCII
  levels (` .:-=+*#`). `--tsv`/`--json` never contain them.
- [Country series are long (200+ rows)] → no truncation on a terminal
  beyond what the user's pager does; documented as `| head` in the help.
