# Tasks

## 1. idiot-store metrics

- [x] 1.1 `store/metrics.rs`: the request (`POST <dashboard>/dev/api/snaps/metrics`, one filter: snap ID, store metric name, start, end) through `query::send`, and a parser for the `metrics[0]` object (status, buckets, series with nullable values and `currently_released`); unit tests against a new fixture `src/testdata/store/metrics-channel.json` (OK, two series, one null day) and `metrics-no-data.json`; verify with `cargo test -p idiot-store metrics`
- [x] 1.2 Refusals: 403 `macaroon-permission-required` → `Permission(package_metrics)` (the permission read from the error list), other 403/404 → `NotCollaborator`, 401 after the refresh → credential rejected (exit 2), anything else → store error (exit 3); unit tests with `metrics-403-permission.json` and a bare 403, as `releases_refusal`'s tests do
- [x] 1.3 `main.rs` + `cmd/metrics.rs`: `idiot-store metrics [--file|env credential] [--store <id>] --metric <store name> --from <date> --to <date> [--json] <snap>`; looks the snap up with `query::info` (not found: exit 3, `<snap>: not found in this store`), checks the dates' format, prints the `status`/`date`/`series` lines (or `refused …`, or the metric object pretty-printed with `--json`); a test of the printed lines from the fixture; doc comment in the `Commands` enum and the module header listing it with the other read-only queries
- [x] 1.4 Ask the user before one live call with their credential: one of their snaps and one they don't own, to confirm the not-collaborator answer the design assumes; adjust 1.2 and its fixture to what the store returns (2026-12-02: a 403 naming package_metrics even when the credential has it, so a permission the credential holds now maps to not-collaborator)
- [x] 1.5 `make check`; commit `feat(store): idiot-store metrics`

## 2. idiot store metrics

- [x] 2.1 `cmd/store/metrics` (`# idiot: host`): argument parsing (`--metric`, `--weekly`, `--from`, `--to`, `--tsv`, `--json`, `--cred`), the short-name → store-name table, date defaults and checks (format, from ≤ to, to ≤ yesterday) before idiot-store runs, `query_cred` (no credential → the package_metrics message); verify by hand that `--metric downloads`, `--from 2026-13-01` and no credential each fail without a network call (`strace -f -e trace=connect` shows none)
- [x] 2.2 Output: `--tsv` long format, `--json` passed through, the terminal table (sorted by latest value, per-series sparkline scaled to its own range, days averaged to fit `tput cols`, dim for not currently released, ASCII levels without a UTF-8 locale), the heading on stderr, `NO DATA` (message, exit 0, empty stdout) and `FAIL` (message, exit 3)
- [x] 2.3 Refusals: `permission package_metrics` with `creds_with_permission` and the `--cred` suggestion or `idiot auth add`, `not-collaborator`, not found → `idiot store check <snap>`
- [x] 2.4 `cmd/store/help` lists `metrics`; `idiot store metrics --help` describes the metrics, `--weekly`, the default range and that new data appears a day later
- [x] 2.5 With the user's go-ahead, run it once against one of their snaps (terminal table, `--tsv | head`, `--json | head`, `--metric country --weekly`) and check the table against `snapcraft metrics` for the same range if snapcraft is installed
- [x] 2.6 README (store section), `skills/using-idiot/SKILL.md` (a Tasks row: "How many devices run a snap"), `skills/using-idiot/references/commands.md` (the command, options and metric names)
- [x] 2.7 `make check`; commit `feat(store): idiot store metrics` and `docs: idiot store metrics`

## 3. bare-host

- [x] 3.1 `tests/bare-host.d/store`: `idiot store metrics --help` exits 0 through the snap's handoff; `idiot store metrics ce-dummy` with no credential fails with the package_metrics message; `--metric downloads` fails listing the names — run with `tests/bare-host` (the user runs it; record the result here)
- [x] 3.2 `make check`; commit `test(bare-host): store metrics`

## 4. Before archiving

- [x] 4.1 (Archived before store-search-tracks: nothing to rebase.) If `store-search-tracks` was archived first, rebase this delta's MODIFIED "Credential for store queries" on the main spec (keep `store search` and `store tracks`) before `openspec archive`
