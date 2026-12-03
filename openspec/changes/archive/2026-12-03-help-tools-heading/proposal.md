## Why

`idiot help` puts seven commands under "Setup & tools", and they do two
different jobs. `init`, `prompt`, `doctor`, `clean` and `version` look
after idiot and the machine. `run` and `pkg` give you tools to use:
between them they answer "how do I get tool X?", from a snap component or
from the Ubuntu archive. Inside the big group those two are easy to miss,
and they are one of the main reasons to install idiot on a Core device.

## What Changes

- The main help gets a new heading, **Tools & packages**, holding `run`
  and `pkg`, placed after **VM & device**.
- **Setup & tools** becomes **Setup & upkeep**: `init`, `prompt`,
  `doctor`, `clean`, `version`. `clean` stays here: four of its five
  targets (LXD build containers, sideloaded snaps, eval files, the
  completion cache) are housekeeping, not tools.
- Nothing else changes. Command names, descriptions and every other
  heading stay as they are.

Only the main help's text on stderr changes. Nothing changes on stdout or
in the eval file, and there are no new runtime dependencies.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-layout`: "Main help" lists the new headings.

## Impact

- Code: `idiot` (`main`'s help).
- Tests: a unit check that `run` and `pkg` are under the new heading.
