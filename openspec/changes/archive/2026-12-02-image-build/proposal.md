# Proposal

## Why

idiot takes a model from nothing to signed:
- `assertion new model`, then `assertion sign`;
- and it boots images with `vm boot`.

The step in between, a bootable image from the signed model, is still a
separate tool with its own flags: `ubuntu-image snap`. Its store access
also has to match the shell's (brand store, credential), which idiot
already holds. Without that step there is no idiot-only path from a
model to a running device. The bare-host checks of the ssh-based vm
commands (`vm-system-user`) also need an image of the user's own brand,
since only that brand can sign the system user.

## What Changes

- **New group `idiot image`, with `idiot image build <file.model>`.** It
  is a host command that runs the host's `ubuntu-image snap` on a
  signed model and writes a disk image that `idiot vm boot` takes.
  - `-o <file>` names the image. The default is `<model>.img` in the
    current directory, from the model's `model` header. A gadget with
    several volumes gives `<model>-<volume>.img` for each, and `-o` is
    refused.
  - It never overwrites a file. It says where it wrote and how to boot
    it (`idiot vm boot <file>`).
  - `--snap <name>[=<channel>]` and `--snap <file>.snap` add snaps.
    `--channel <channel>` sets the default channel.
    `--validation enforce|ignore` controls the model's validation sets.
    These are passed to `ubuntu-image` as its own `--snap`, `--channel`
    and `--validation`.
  - **Store access is the shell's.** `UBUNTU_STORE_ID` and
    `UBUNTU_STORE_AUTH` reach `ubuntu-image` (snapd's image code reads
    both). `--cred <name>` uses a saved credential instead, in
    `ubuntu-image`'s environment only, never in argv.
  - It refuses, before running `ubuntu-image`:
    - an unsigned JSON draft (the error names `idiot assertion sign`);
    - a file that holds no model;
    - a classic model (`classic: true`), whose images `ubuntu-image`
      builds from an image definition and with root.
- **`--user <file>` (dangerous models only)** writes a signed
  system-user into the image's seed as
  `systems/<label>/auto-import.assert`. snapd's early seed loading
  imports it at first boot, with no extra drive. Other grades are
  refused, and the error points at `idiot vm boot --user`. The
  system-user is checked against the model as `vm-system-user`
  specifies.
- **The `ubuntu-image` runtime dependency.** It is a classic snap, so
  idiot (strictly confined, no interfaces) can't stage or bundle it.
  `image build` is a host command and `require`s it. The hint is
  `snap install ubuntu-image --classic`. `--user` also needs `sfdisk`
  and `mcopy` (host, or the `core` component), as `inspect image` does.

Nothing changes in the eval file. `image build` prints nothing on stdout.

## Capabilities

### New Capabilities

- `image-building`: `idiot image build`: building a bootable Ubuntu Core
  image from a signed model with `ubuntu-image`, under the shell's store
  and credential, and seeding a system user into a dangerous image.

### Modified Capabilities

- `command-layout`: adds "Image group" (building images is `idiot image`;
  inspecting them stays `idiot inspect image`).

## Impact

- New `cmd/image/` (`help`, `build`), dispatched like `cmd/inspect/`.
- `idiot`'s main help lists `image`. The "Main help" requirement in
  `command-layout` names every top-level command, so it needs a
  follow-up modification. Its "every command listed" scenario already
  holds once help lists `image`.
- `share/complete.sh`: `image build` and its options (model files,
  `--cred` names, `--validation` values).
- `tests/bare-host.d/image` (new): refusals offline, and with network a
  build of a public signed model when `ubuntu-image` can be installed in
  the container.
- README, `skills/using-idiot/` (model to image to VM).
- Follow-ups, not in this change:
  - `assertion sign` suggesting `idiot image build` after signing a
    model (modifies `assertion-writing`);
  - `idiot doctor` noting a missing `ubuntu-image` (modifies `doctor`).
