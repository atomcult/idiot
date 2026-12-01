## ADDED Requirements

### Requirement: Store rate limits
When the Snap Store, or the CDN a download is redirected to, answers a
request with `429 Too Many Requests` or `503 Service Unavailable`, idiot
SHALL retry it up to three more times. Before each retry it SHALL wait
what the response's `Retry-After` header asks for (seconds or an HTTP
date), at most 60 seconds, or without one 2, 4 and then 8 seconds. Each
retry SHALL be announced on stderr with how long idiot waits. Nothing
SHALL be written to stdout before the request succeeds. When the last retry
is refused too, the command SHALL fail as for any store error, saying the
store is rate-limiting requests. This SHALL apply to every command that
calls the store: `auth`, `store`, `assertion fetch`, the assertion writer
and `vm install`.

#### Scenario: One 429, then fine
- **WHEN** the store answers `idiot assertion fetch account canonical` with 429 and `Retry-After: 3`, then succeeds
- **THEN** stderr says the store asked idiot to slow down and it's retrying in 3 seconds, and the assertion is printed once

#### Scenario: Still refused
- **WHEN** the store answers four times in a row with 429 and no `Retry-After`
- **THEN** idiot waits 2, 4 and 8 seconds between them, then fails saying the store is rate-limiting requests, with the store-error exit status

#### Scenario: A long Retry-After
- **WHEN** the store answers 429 with `Retry-After: 600`
- **THEN** idiot waits 60 seconds, not 600, before retrying
