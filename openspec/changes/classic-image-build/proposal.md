# Proposal

## Why

idiot writes and signs classic models (`idiot assertion new model
--classic`) but can't build anything from them: `idiot image build`
refuses a classic model, because a classic image is built from an
`ubuntu-image` image definition, not from a model alone. Someone working
on a classic (or hybrid) device has to leave idiot for the build, and
loses the store and credential handling `image build` gives a Core build.

This is the first of four planned changes for classic images (build,
then inspect, boot, and writing definitions). The later ones need an
image this change produces.

## What Changes

- `idiot image build` takes a classic image definition (`<file>.yaml`) as
  well as a signed model. It tells them apart by content.
- A classic build runs `ubuntu-image classic` **as root through `sudo`**,
  which idiot calls itself. This is the first idiot command that runs a
  build as root. Before sudo is called, idiot lists what the definition
  will run as root and asks for confirmation (`--yes` skips the question).
- A Core build (from a model) is unchanged: it still runs as the user.
- New command `idiot image check <file>.yaml`: checks a definition
  without building. It reports structural mistakes, files the definition
  names that don't exist, a model that doesn't fit the definition, and
  the same "runs as root" list. No root, no network.
- After a classic build the artifacts belong to the user, and the
  root-owned work directory is removed. A work directory that still has
  something mounted in it is left alone and named.
- The store credential reaches `ubuntu-image` through the environment
  only (`--cred` works as for a Core build); it is never on a command
  line, including sudo's.
- The classic-model refusal now names the way forward: a definition with
  `model-assertion`.

Neither command writes to stdout or queues anything in the eval file.

Not in this change: reading a classic image (`inspect image`), booting
one (`vm boot`), and writing a definition (`image define`).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `image-building`: `image build` accepts a classic image definition and
  runs that build as root through sudo; new requirements for checking a
  definition, the root confirmation, the credential under sudo, and
  cleaning up a root-owned build. The existing model-build requirement
  changes only in which files it refuses and what the classic-model
  refusal says.

## Impact

- **Code:** `cmd/image/build`, new `cmd/image/check`, `cmd/image/help`,
  a new `share/imagedef.sh`, `share/complete.sh`, `cmd/doctor` (sudo for
  a classic build), `tools/idiot-helper` (a new `definition` subcommand
  that reads YAML).
- **Dependencies:** a YAML parser crate in `tools/idiot-helper`. It is
  compiled into the helper, so the snap stages nothing new, but the
  helper grows; the size is measured in the tasks. `sudo` and the
  `ubuntu-image` snap are host tools, as today; the snap can't bundle
  either.
- **Docs:** `README.md`, `skills/using-idiot` (commands reference),
  `CLAUDE.md` (project layout).
- **Spec purpose:** `image-building`'s Purpose says Ubuntu Core only; it
  is reworded when the change is applied.
- **Security:** a definition can run arbitrary commands as root
  (`customization.manual.execute`, a gadget built from git, PPAs). The
  confirmation and `image check` are how idiot shows that before it
  happens.
