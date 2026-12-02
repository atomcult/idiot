## MODIFIED Requirements

### Requirement: Subcommands and options
At each position the candidates SHALL be:
- after `idiot`, or after a group (`auth`, `store`, `vm`, …), that
  group's subcommands, from the commands that exist under `cmd/`;
- for a word starting with `-`, the options the command's own help
  lists (its `help_option` lines), long and short;
- after an option whose help shows a value (`--cred <name>`), that
  option's values;
- otherwise the command's positional values. For the first positional
  word, completion's own values for that command come first; without
  any, the fixed values the command's help lists (its `help_command`
  rows outside a Subcommands heading).

#### Scenario: Options from the help
- **WHEN** it runs `idiot __complete store metrics ce-dummy --we`
- **THEN** stdout is `--weekly`

#### Scenario: A first word from the help
- **WHEN** it runs `idiot __complete init ''`
- **THEN** stdout is `bash`, `fish` and `zsh`, the shells `idiot init --help` lists


### Requirement: Fixed store and kernel values
These SHALL offer their fixed set of values, never files:
- `store members --role`: `admin`, `review`, `view` and `access`;
- `store browse --confinement`: `strict`, `classic` and `devmode`;
- `store browse --type`: `app`, `base`, `gadget`, `kernel`, `snapd` and
  `os`;
- `kernel --series` and the kernel's first word: every series idiot
  ships, not only those its help shows;
- `kernel --flavour` and the kernel's second word: the flavours idiot
  ships.

#### Scenario: A member's role
- **WHEN** it runs `idiot __complete store members --role ''`
- **THEN** stdout is `access`, `admin`, `review` and `view` (not `:files`)

#### Scenario: A kernel flavour
- **WHEN** it runs `idiot __complete kernel noble ra`
- **THEN** stdout is the shipped flavours starting `ra`, among them `raspi`

#### Scenario: An older kernel series
- **WHEN** it runs `idiot __complete kernel bi`
- **THEN** stdout is `bionic`, though `idiot kernel --help` shows only the newest series

