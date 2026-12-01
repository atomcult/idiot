# Tasks

## 1. Build and helper

- [ ] 1.1 `idiot-helper pkg-commands <Contents.gz>`: `command\tpackage` lines for `usr/bin`, `usr/sbin`, `bin`, `sbin`, `usr/games` (gzip reading: add `flate2`); unit test with a Contents excerpt
- [ ] 1.2 `pkg-provides <idx> <command>`; `pkg-resolve --commands <idx>`: an unknown `--install` name that is a command names its package first
- [ ] 1.3 `pkg-index` part: fetch `Contents-${arch}.gz` from the pinned snapshot, check it against the verified `Release`'s SHA256, write `commands.idx.xz`
- [ ] 1.4 `make check`; commit `feat(helper): a commands index and pkg-provides`

## 2. idiot pkg

- [ ] 2.1 `cmd/pkg/provides` (host): lines `package\tinstalled|core26|-`; exit 1 with a message when none
- [ ] 2.2 `pkg_resolve` passes `--commands` when the index is there; `cmd/pkg/help` lists `provides`
- [ ] 2.3 `make check`; commit `feat(pkg): idiot pkg provides <command>`

## 3. Docs and tests

- [ ] 3.1 README, the using-idiot skill
- [ ] 3.2 `tests/bare-host.d/pkg`: `provides rg` → ripgrep, `provides fdfind` → fd-find, `install rg` suggests ripgrep, a missing command exits 1
- [ ] 3.3 `make check`; commits `docs: …`, `test(bare-host): …`
