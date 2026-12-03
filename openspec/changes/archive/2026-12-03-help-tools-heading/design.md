## Context

The main help is written out in `idiot`'s `main` as `help_heading` and
`help_command` calls, one block per heading. The "Main help" requirement
in `command-layout` names each heading and its commands. No other help,
doc or test names the headings; the bare-host `help` check only counts
that each command appears once.

## Goals / Non-Goals

**Goals:**
- `run` and `pkg` under their own heading, after **VM & device**.
- The rest of the old group renamed to say what it is now.

**Non-Goals:**
- Changing command descriptions, other headings, or any subcommand's help.
- A Tools heading in subcommand help or completion.

## Decisions

**"Tools & packages" after "VM & device".** The tools are mostly used on
devices and images, so they sit next to that work rather than at the end
with setup. "Packages" names what `pkg` adds, so a user looking for "how
do I install X" finds it.

**`clean` stays with setup, renamed "Setup & upkeep".** Only `clean pkg`
is about tools; its other targets are housekeeping. "Setup & tools" would
be wrong once the tools leave, and "upkeep" covers `doctor` and `clean`.
Order within it: `init`, `prompt`, `doctor`, `clean`, `version` (set up,
check, tidy, then the version last, as now).

**Test in `tests/unit/help.sh`.** A check reads `idiot help` and finds
the commands between the "Tools & packages:" heading and the next blank
line, which must be exactly `run` and `pkg`, with "VM & device:" just
before. It runs from the checkout, so it catches the change offline.

## Risks / Trade-offs

- Someone used to finding `run` under setup looks there first → the new
  heading is right above it and shorter, so it is easy to spot.
