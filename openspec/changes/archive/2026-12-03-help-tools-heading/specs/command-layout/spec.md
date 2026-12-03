## MODIFIED Requirements

### Requirement: Main help
`idiot help` SHALL list every top-level command under a heading that
describes it:
- **Store & environment**: `status`, `profile`, `auth`, `store`, `arch`, `lp`;
- **Assertions & inspection**: `assertion`, `inspect`;
- **VM & device**: `image`, `vm`;
- **Tools & packages**: `run`, `pkg`;
- **Get sources**: `kernel`, `example`, `model`;
- **Setup & upkeep**: `init`, `prompt`, `doctor`, `clean`, `version`.

The headings SHALL appear in that order.

#### Scenario: Every command listed
- **WHEN** the user runs `idiot help`
- **THEN** every command under `cmd/` (and `version`) appears under exactly one heading, `model`, `image` and `pkg` among them

#### Scenario: Tools together
- **WHEN** the user runs `idiot help`
- **THEN** `run` and `pkg` are the only commands under **Tools & packages**, which comes right after **VM & device**, and `clean` is under **Setup & upkeep**
