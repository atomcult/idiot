## MODIFIED Requirements

### Requirement: Old command names
Each renamed command SHALL keep running under its old name:

| Old | New |
|---|---|
| `store assertion` | `assertion fetch` |
| `inspect assertion` | `assertion show` |
| `assertion pick` | `model pick` |
| `assertion repos list`, `add`, `remove`, `update` | `model list`, `add`, `remove`, `update` |
| `assertion repos` | `model` |
| `auth login` | `auth use` |
| `auth logout` | `auth unset` |
| `vm console-log [<name>]` | `vm logs --console [--name <name>]` |
| `clean all` | `clean` |
| `store roles` | `store list --account` |
| `inspect changes` | `inspect state --local --view changes` |

An old name SHALL print one line on stderr naming the new form, then behave
exactly as the new command with the same arguments: the same stdout, eval
file contents, exit status and host handoff. Old names SHALL NOT be listed
in any help, and SHALL be counted as the new command (status capability,
usage level). Asking an old name for help SHALL show the new command's
help after the note.

#### Scenario: Alias with a note
- **WHEN** the user runs `idiot auth login work`
- **THEN** stderr says `auth login` is now `idiot auth use`, and `work` is activated exactly as `idiot auth use work` activates it

#### Scenario: Stdout unchanged
- **WHEN** the user runs `idiot assertion pick --signed -o - >pc.model` and selects a model
- **THEN** `pc.model` holds only the assertion, and the note is on stderr

#### Scenario: Group alias
- **WHEN** the user runs `idiot assertion repos update`
- **THEN** stderr notes it is now `idiot model update`, and every repository is updated

#### Scenario: Hidden from help
- **WHEN** the user runs `idiot help`, `idiot assertion help`, `idiot store help` or `idiot auth help`
- **THEN** none of `assertion pick`, `assertion repos`, `store assertion`, `store roles`, `auth login` or `auth logout` is listed, and `idiot inspect help` doesn't list `changes`

#### Scenario: Changes in the explorer
- **WHEN** the user runs `idiot inspect changes` on a terminal
- **THEN** stderr notes it is now `idiot inspect state --local --view changes`, and the state explorer opens on this machine's state at the Changes tab
