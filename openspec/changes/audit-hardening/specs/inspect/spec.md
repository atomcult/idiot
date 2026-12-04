# Spec Delta

## ADDED Requirements

### Requirement: Control characters in an assertion's text
Wherever idiot prints an assertion's headers or body for a person to read
(`idiot assertion show`, the summary `idiot assertion fetch` prints, the
lines `idiot assertion push` shows before asking, and the problems
`idiot assertion check` and the writer report), a control character in
that text (C0 other than tab and newline, DEL, and C1) SHALL be printed
in a visible escaped form (`\x1b` for ESC) and never as itself, so the
text can't move the cursor, change colours, set the terminal's title or
overwrite another line. Outputs that are the assertion byte for byte
(`idiot assertion fetch --raw` and `-o`) SHALL be unchanged.

#### Scenario: An escape sequence in a header
- **WHEN** `evil.assert` is a model assertion whose `display-name` holds ESC `[2J` and the user runs `idiot assertion show evil.assert`
- **THEN** the output shows `\x1b[2J` in the display name, holds no ESC byte, and the `signature:` line is where it is for any other file

#### Scenario: Before publishing
- **WHEN** a signed assertion's `name` header holds ESC `]0;x` BEL and the user runs `idiot assertion push` on it
- **THEN** the line shown before the question has `\x1b]0;x\x07` in it and no ESC or BEL byte

#### Scenario: A problem that quotes the value
- **WHEN** a draft's `model` holds a control character and the user runs `idiot assertion check` on it
- **THEN** the problem reported quotes the value with the character escaped

#### Scenario: Raw stays raw
- **WHEN** the store serves an assertion and the user runs `idiot assertion fetch --raw` for it
- **THEN** stdout is the assertion byte for byte
