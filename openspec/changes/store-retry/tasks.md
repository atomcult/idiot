# Tasks

## 1. idiot-store

- [ ] 1.1 `store::send(rb)`: clone the request (`try_clone`), retry 429/503 up to 3 times, wait `Retry-After` (seconds or an HTTP date, at most 60 s) or 2/4/8 s, announce each on stderr; the sleep goes through a function the tests replace
- [ ] 1.2 Every `.send()` in `store/*.rs` (store calls, SSO, and the CDN in `download.rs`) through it
- [ ] 1.3 A rate-limited `StoreError::Store` message instead of "unknown error"; unit tests: Retry-After seconds and date, the cap, the backoff, giving up after three
- [ ] 1.4 `make check`; commit `feat(store): retry when the store rate-limits`

## 2. Tests

- [ ] 2.1 bare-host: nothing new to add (the 429s it hit are what this fixes); note it in the bare-host run
