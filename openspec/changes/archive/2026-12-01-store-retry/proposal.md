# Proposal

## Why

The Snap Store answers `429 Too Many Requests` when it's called a lot in a
short time. The last bare-host run lost three checks to it. A user scripting
`idiot assertion new` or `idiot vm install` hits the same wall: idiot-store
gives up on the first 429 with "store error: 429 Too Many Requests: unknown
error".

## What Changes

- **idiot-store retries a request the store or its CDN refuses with 429 or
  503:**
  - up to three more times;
  - waiting what the response's `Retry-After` asks for (seconds or an HTTP
    date), at most 60 seconds;
  - without a `Retry-After`, waiting 2, 4 and then 8 seconds.
- **It says so on stderr** each time: the store asked idiot to slow down,
  and it's retrying in N seconds.
- **When the retries run out,** it fails as now, with a message that names
  the rate limit rather than "unknown error".
- **Everything that calls the store benefits:** `auth`, `store`,
  `assertion fetch`, the assertion writer's lookups, and `vm install`
  downloads.

stdout and the eval file: unchanged.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `store`: new requirement "Store rate limits".

## Impact

- `tools/idiot-store/src/store/mod.rs`: a `send` helper (clone the request,
  retry on 429 or 503, parse `Retry-After`) that every module's request goes
  through instead of `RequestBuilder::send`.
- `tools/idiot-store/src/error.rs`: a rate-limited message.
- Unit tests with a fake clock (no sleeping in tests).
- No new dependencies (the HTTP date parser is small enough to write).
