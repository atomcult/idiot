## Why

`idiot pkg` downloads each `Packages.xz` from its plain path
(`dists/<suite>/<component>/binary-<arch>/Packages.xz`) after reading the
SHA256 the `InRelease` gives for it. The Ubuntu archive republishes
`-updates` and `-security` many times a day. If it republishes between
those two downloads, the plain path already holds the new file, its hash
doesn't match the `InRelease` idiot verified, and idiot rightly drops the
whole suite. A bare-host run on 2026-12-02 hit exactly this:
`resolute-updates` was dropped, resolving against the release pocket
alone failed (`vim-common (= …4.9) is needed, core26 has …4.10`), and 20
`pkg` checks failed. apt avoids this race by fetching an index by its
hash, from `…/by-hash/SHA256/<hash>`, whose contents never change, when
the `InRelease` says `Acquire-By-Hash: yes`. The Ubuntu archive, ports and
Launchpad PPAs all say so.

## What Changes

- `pkg_fetch_list` (`share/pkg.sh`) fetches each component's
  `Packages.xz` from `dists/<suite>/<component>/binary-<arch>/by-hash/SHA256/<sha256>`
  when the verified `InRelease` has `Acquire-By-Hash: yes`, and from the
  plain path otherwise. The SHA256 check is unchanged: the file must still
  match the hash in the `InRelease`.
- If the by-hash URL isn't found (a mirror that doesn't keep the
  by-hash files the `InRelease` promises), it falls back to the plain path
  once, with the same check.
- This covers every caller: `idiot pkg refresh`, `install` and `upgrade`
  (Ubuntu's pockets and package sources), `pkg source add`'s first fetch,
  and `inspect snap --packages`' series lists.
- No command's stdout or eval-file output changes, and there's no new
  runtime dependency.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `pkg`: "Where packages come from" says how an index is fetched: by hash
  when the `InRelease` offers it, so a republish during a refresh doesn't
  drop the suite.

## Impact

- `share/pkg.sh` (`pkg_fetch_list`): the only code change.
- `tests/bare-host.d/pkg` is unchanged. It exercises the real archive,
  and a by-hash fetch is what makes it immune to this race.
- A local check with a logging `idiot-fetch` stub confirms the URLs used.
