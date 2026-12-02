# Store response fixtures

Synthetic responses with the shapes the Snap Store returned on 2026-11-26
(`account.json`, `info.json`: recorded live, then rewritten with made-up
stores, snaps, accounts, IDs and URLs) or documents (`store-snaps.json`,
`store-snaps-403.json`, `store-members.json`: from the dashboard's v2
stores reference; the members' names and addresses are made up). No field
holds real account data.

`channel-map.json`, `channel-map-base.json` (v2 info with `channel-maps`'
fields, shaped like the live anonymous answer for `hello` and `core22`)
and `releases.json` (the dashboard's `/api/v2/snaps/<name>/releases`, from
its v2 snaps reference and snapcraft's model; it mixes both spellings of
`created_at`, `build_url` and the hash on purpose) are synthetic too, until
real answers are recorded with the user.

`releases-ce-dummy.json`, `channel-map-ce-dummy.json` and
`releases-404.json` were recorded live on 2026-11-27 with the user's
go-ahead; the publisher's account ID, username and display name and the
snap ID were replaced with made-up values.

`info-hello-world.json` is the public channel map of `hello-world`, as
the store served it anonymously on 2026-11-27.

`info-pc-kernel.json` is a real, anonymous response for the public
`pc-kernel` snap (`/v2/snaps/info/pc-kernel?fields=download,revision,version,created-at,architectures,type`,
recorded 2026-11-27), trimmed to its `24` track. It holds no account data.

`metrics-channel.json`, `metrics-no-data.json` and
`metrics-403-permission.json` are synthetic: the shape of
`POST /dev/api/snaps/metrics` answers as snapcraft's `MetricsResponse`
model reads them (status, snap_id, metric_name, buckets, series with
nullable values and currently_released), with a made-up snap ID.

`validation-sets.json`, `validation-sets-all.json`, `confdb-schemas.json`,
`validation-sets-403.json`, `validation-set-published.json` and
`validation-set-rejected.json` are synthetic: the dashboard's
`/api/v2/validation-sets` and `/api/v2/confdb-schemas` answers
(`{"assertions": [{"headers", "body"}]}`) as snapcraft's store client reads
them, with made-up accounts and IDs; sequences and revisions appear both as
strings and as numbers on purpose.

`info-components.json` is a real, anonymous response for the public
`pc-kernel` snap (`/v2/snaps/info/pc-kernel?fields=revision,version,download,resources`,
recorded 2026-12-02), trimmed to four entries (latest/stable amd64, with no
components, and 26.04/stable amd64 and arm64 and 26.10/edge amd64) and to
three components each. Every entry of the full answer that has components
carried its own `resources`, not only the first. It holds no account data.

`account-keys.json` is synthetic: the `/dev/api/account` reply's
`account_id` and `account-keys` (name, public-key-sha3-384, optional
since), as snapcraft's keys tests shape them, with made-up IDs and
fingerprints. snapcraft reads the list as both `account-keys` and
`account_keys`; the live `account.json` has `account-keys`.

`find-hello.json` is a real, anonymous `/v2/snaps/find?q=hello` answer
(recorded 2026-12-02), trimmed to three verified publishers' results and
two others. `info-default-track.json` is the public `node` snap's info
answer, trimmed to four amd64 channels; info answers always carry
`default-track` (null when the snap has none). `channel-map-tracks.json`
is synthetic: the dashboard's `/api/v2/snaps/<name>/channel-map` as
snapcraft's channel-map schema reads it, with ce-dummy's names, a
guardrailed track and an empty one.
