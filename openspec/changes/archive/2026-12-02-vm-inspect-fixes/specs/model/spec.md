## MODIFIED Requirements

### Requirement: Picking a model assertion
`idiot model pick [--signed|--unsigned] [--force] [-o <file>|-o -]
[<dir>]` SHALL offer, in fzf with a preview, every `*.model`
(`--signed`), `*.json` (`--unsigned`) or both found in the clones, and
copy the selected file into `<dir>` (default: the current directory)
under its own name, into `<file>` with `-o`, or to stdout with `-o -`; it
SHALL say where it copied the file (on stderr). When the destination file
already exists, it SHALL fail naming it and `--force` before the picker
opens for `-o <file>`, and after the selection for `<dir>`, writing
nothing; `--force` SHALL overwrite it. A copy that fails SHALL fail the
command. Cancelling SHALL write nothing and exit zero. It SHALL fail
when nothing is cloned (pointing at `idiot model update`), when no file
matches, when `<dir>` doesn't exist, and when a directory follows `-o`.

#### Scenario: To stdout
- **WHEN** the user runs `idiot model pick --signed -o - >pc.model` and selects `ubuntu-core-24-amd64-dangerous.model`
- **THEN** `pc.model` holds the assertion (starting `type: model`) and nothing else

#### Scenario: Into a directory
- **WHEN** the user runs `idiot model pick --unsigned ./out` and selects `canonical/ubuntu-core-24-pi-arm64.json`
- **THEN** `./out/ubuntu-core-24-pi-arm64.json` is written

#### Scenario: File exists
- **WHEN** `./pc.model` exists and the user runs `idiot model pick -o pc.model`
- **THEN** the command fails naming `pc.model` and `--force`, no picker opens, and `pc.model` is unchanged

#### Scenario: Same name in the directory
- **WHEN** `./out/ubuntu-core-24-pi-arm64.json` exists and the user runs `idiot model pick ./out` and selects `canonical/ubuntu-core-24-pi-arm64.json`
- **THEN** the command fails naming the file and `--force`, and the file is unchanged

#### Scenario: Overwrite
- **WHEN** `./pc.model` exists and the user runs `idiot model pick --force -o pc.model` and selects a model
- **THEN** `pc.model` holds the selected assertion

#### Scenario: Nothing cloned
- **WHEN** no repository is cloned and the user runs `idiot model pick`
- **THEN** the command fails telling the user to run `idiot model update` first

#### Scenario: Missing directory
- **WHEN** the user runs `idiot model pick ./nodir` and `./nodir` doesn't exist
- **THEN** the command fails saying the destination directory does not exist

#### Scenario: Cancelled
- **WHEN** the user closes the picker without choosing
- **THEN** nothing is written and the command exits zero
