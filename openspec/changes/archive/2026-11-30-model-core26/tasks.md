# Tasks

## 1. The writer

- [x] 1.1 `share/assertion.sh`: the `base` header defaults to `core26`
- [x] 1.2 `as_model_snaps`: before proposing an essential gadget or kernel, `as_lookup` it and check `as_channel_field` for the architecture; without a revision, say so on stderr and ask with no default, or without a terminal fail through `as_not_released`
- [x] 1.3 `make check`; commit `feat(assertion): core26 by default, essentials only where the store has them`

## 2. Docs and tests

- [x] 2.1 README's assertion examples (`core26`, `26/stable`); `skills/using-idiot` if it names the default base
- [x] 2.2 `tests/bare-host.d/assertion-writer`: the kiosk model sets `--set base=core24` (keeping its 24-track snaps) or moves to 26; the classic check expects `core26`; new: an amd64 model with no base gets `core26` and `26/stable`; an armhf `--no-edit` model without a kernel fails naming `pi-kernel`
- [x] 2.3 `make check`; commit `docs: core26 models` and `test(bare-host): core26 models`
- [ ] 2.4 `tests/bare-host` on `local:` after `snapcraft pack` — archived with this open: the bare-host run was still to do
