## MODIFIED Requirements

### Requirement: Subcommands and options
At each position the candidates SHALL be:
- after `idiot`, or after a group (`auth`, `store`, `vm`, …), that
  group's subcommands, from the commands that exist under `cmd/`;
- for a word starting with `-`, the options the command's own help
  lists (its `help_option` lines), long and short;
- for a command with a shorter form (`idiot vm [options] <image>` for
  `idiot vm boot`), once a word other than a subcommand follows it or the
  word being completed starts with `-`: the options and values of the
  subcommand the shorter form stands for, as its help says;
- after an option whose help shows a value (`--cred <name>`), that
  option's values;
- otherwise the command's positional values. For the first positional
  word, completion's own values for that command come first; without
  any, the fixed values the command's help lists (its `help_command`
  rows that aren't subcommands). A command's subcommands are the rows
  under a `Subcommands:` heading or, on a page whose usage names
  `<subcommand>`, the rows under its labelled blocks.

#### Scenario: Options from the help
- **WHEN** it runs `idiot __complete store metrics ce-dummy --we`
- **THEN** stdout is `--weekly`

#### Scenario: A first word from the help
- **WHEN** it runs `idiot __complete init ''`
- **THEN** stdout is `bash`, `fish` and `zsh`, the shells `idiot init --help` lists

#### Scenario: The shorter form's options
- **WHEN** it runs `idiot __complete vm --mem`
- **THEN** stdout is `--memory`, an option `idiot vm boot --help` lists

#### Scenario: Subcommands from labelled blocks
- **WHEN** it runs `idiot __complete vm s`
- **THEN** stdout is `scp`, `snapshot`, `ssh` and `stop`
