## MODIFIED Requirements

### Requirement: Main help
`idiot help` SHALL list every top-level command under a heading that
describes it:
- **Store & environment**: `status`, `profile`, `auth`, `store`, `arch`, `lp`;
- **Assertions & inspection**: `assertion`, `model`, `inspect`;
- **VM & device**: `image`, `vm`;
- **Get sources**: `kernel`, `example`;
- **Setup & tools**: `init`, `prompt`, `run`, `pkg`, `clean`, `doctor`, `version`.

#### Scenario: Every command listed
- **WHEN** the user runs `idiot help`
- **THEN** every command under `cmd/` (and `version`) appears under exactly one heading, `model`, `image` and `pkg` among them
