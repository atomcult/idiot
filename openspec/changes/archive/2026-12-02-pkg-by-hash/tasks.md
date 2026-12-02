## 1. Fetch indexes by hash

- [x] 1.1 In `pkg_fetch_list` (`share/pkg.sh`), after the replay check, read `Acquire-By-Hash: yes` from the verified `${_pf_new}/Release` (a top-level field; Ubuntu's comes after the checksum lists)
- [x] 1.2 For each component that needs downloading: when by-hash is on and `_pf_want` is 64 hex digits, fetch `<comp>/binary-<arch>/by-hash/SHA256/<hash>` with `--sha256`; on `idiot-fetch` exit 2 only, fetch the plain path once with the same `--sha256`; otherwise the plain path as today
- [x] 1.3 Update `pkg_fetch_list`'s header comment to say how an index is fetched
- [x] 1.4 `make check`; commit `fix(pkg): fetch package indexes by hash`

## 2. Verify

- [x] 2.1 In a copy of the tree with a logging `idiot-fetch` in `libexec/` (it records each URL, then runs the real one): `idiot pkg refresh` with an empty cache requests every `resolute-updates` and `resolute-security` component by `by-hash/SHA256/<hash>`, and a second refresh downloads only the `InRelease` files
- [x] 2.2 With the stub answering 2 for by-hash URLs: the plain path is fetched next, and the refresh succeeds
- [x] 2.3 With the stub answering 4 for a by-hash URL: no plain-path retry, and the suite is dropped with the usual message
- [x] 2.4 `pkg_series_lists` (`inspect snap --packages`) and `pkg source add` (a PPA) also request by hash
- [x] 2.5 bare-host run (`snapcraft pack`, then `tests/bare-host --image local:… idiot_*.snap`) passes, `pkg` included (the user ran it: all pass)
- [x] 2.6 `make check`; commit `docs(openspec): pkg-by-hash verified`
