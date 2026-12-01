# Proposal

## Why

`idiot assertion new model` still proposes `base: core24` and the `24/stable`
gadget and kernel tracks, though Ubuntu Core 26 is out and idiot itself is
built on core26. The essentials it proposes aren't checked against the
store either. On armhf it proposes `pi-kernel` in the base's track, but
pi-kernel's armhf tracks end at `22`. So an armhf model fails today with
core24, and would with core26 too.

## What Changes

- **The model writer's default base becomes `core26`.** Ubuntu Core models
  then get `pc`/`pc-kernel` or `pi`/`pi-kernel` in `26/stable`, and classic
  models get `core26` beside `snapd`. A base given with `--set base=…`, a
  template (`--from`, `--from-store`) or an edited draft is kept as now.
- **Essential gadgets and kernels are proposed only where the store has
  them.** Before proposing one, the writer checks that the store has a
  revision for the model's architecture in that channel.
  - When it doesn't, the writer says so on stderr and asks for that snap
    with no default, as for riscv64.
  - Without a terminal, it fails naming the snap and the channels that do
    have a revision, instead of writing a model that can't be built.
- **README examples** use core26.

stdout and the eval file: unchanged.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `assertion-writing`:
  - "Model essentials": the default base is core26, and an essential
    snap is proposed only when its channel has a revision for the
    architecture.
  - "Classic models": the base proposed beside snapd is core26.

## Impact

- `share/assertion.sh`: the `base` header's default; `as_essentials` and
  `as_model_snaps` check each proposed gadget and kernel channel with the
  store lookup they already make (`as_lookup`, `as_channel_field`).
- `tests/bare-host.d/assertion-writer`: the kiosk model sets its base or
  uses 26-track snaps; new checks for the default base and for armhf.
- Docs: README's assertion examples and the using-idiot skill.
- No new dependencies; the store lookup is the one the writer already
  makes for every snap.
