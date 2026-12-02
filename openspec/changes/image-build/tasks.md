## 1. Check ubuntu-image

- [x] 1.1 As a normal user (not root), run `ubuntu-image snap -O <dir>` on a signed core24 model with `pc` and on an arm64 model (for example a Pi model). Note whether it succeeds without root, and that the output is `<volume>.img`. Record the result in design.md. If root is needed, revise the spec (sudo with preserved store variables) before section 2. Verify: the note in design.md (ask the user if no store access).

## 2. `idiot image build`

- [x] 2.1 Add `cmd/image/help` and `cmd/image/build` (`# idiot: host`), following the cmd/ file structure.
  - Parse the model, `--snap`, `--channel`, `--validation`, `--cred` and `-o`.
  - Refuse a missing file, a JSON draft, a non-model, a classic model and an existing output.
  - `require ubuntu-image "snap install ubuntu-image --classic"`.

  Verify: `idiot image build --help`, and the refusals in 2.5.
- [x] 2.2 Run `ubuntu-image snap -O <tmp>/out -w <tmp>/work` in a `mktemp -d` that a trap removes.
  - Pass `--snap`, `--channel` and `--validation` through.
  - With `--cred`, use `query_cred` and set `UBUNTU_STORE_AUTH` from the file in the child's environment only.
  - Warn when the model's `store` isn't `UBUNTU_STORE_ID`.
  - Move `<volume>.img` to `-o`/`<model>.img`, or each to `<model>-<volume>.img` (refusing `-o` then), never over an existing file.
  - Say where it wrote, and name `idiot vm boot`.

  Verify: build a public signed model in 2.5, and that the credential is never in argv: the test runs a stub `ubuntu-image` that writes its argv and its `UBUNTU_STORE_AUTH` length to a file.
- [x] 2.3 Add `image` to the main help under "VM & device" (next to `vm`), so the existing "every command listed" check still passes. Add `image build` to `share/complete.sh`: model files, `--cred` names, `--validation` values. Verify: `idiot help`, and the `complete` bare-host check.
- [x] 2.4 Write `idiot image help`, listing `build` and naming `idiot inspect image` and `idiot vm boot`. Verify: `idiot image help`.
- [x] 2.5 Add `tests/bare-host.d/image`. Offline, with a stub `ubuntu-image` on PATH:
  - the draft, the non-model (a validation set), the classic model (`brand.model`) and an existing output are refused;
  - argv passthrough works;
  - `--cred` reaches only the environment;
  - the multi-volume naming is right (the stub writes two `.img`);
  - a stub failure leaves no image or temporary directory.

  With network, if `snap install ubuntu-image --classic` works in the container: build Canonical's `ubuntu-core-24-amd64` model (fetched with `idiot assertion fetch`), and check that `idiot inspect image` reads the result. List the check in `tests/bare-host`'s header. Verify: bare-host in a `local:` container, or ask the user.
- [x] 2.6 Document `idiot image build` in the README and `skills/using-idiot/` (model → sign → image build → vm boot), with the `ubuntu-image` prerequisite. Verify: grep.
- [x] 2.7 Run `make check` until it passes, then commit: `feat(image): build an Ubuntu Core image from a signed model`.

## 3. `--user` for dangerous images

This section needs `vm-system-user`'s system-user check.

- [ ] 3.1 Move `vm_user_check` from `share/vm.sh` to `share/sysuser.sh`, included by `cmd/vm` and `cmd/image/build`. Verify: `make check`, and `vm-user`'s bare-host checks still pass.
- [ ] 3.2 Add `--user <file>` to `cmd/image/build`:
  - refuse it for a non-dangerous model, naming `idiot vm boot --user`;
  - check the file against the model before `ubuntu-image` runs;
  - after the build, find `ubuntu-seed` and the label with `image_partitions` and `image_read_model`, and `mcopy` the file to `::/systems/<label>/auto-import.assert`;
  - `require`/`missing_tool` `sfdisk` and `mcopy` (component `core`).

  Verify: 3.3.
- [ ] 3.3 In `tests/bare-host.d/image`, with the stub writing a Core-like image (built as `tests/bare-host.d/inspect` builds one) and a dangerous model, check:
  - `--user` puts the file at `systems/<label>/auto-import.assert` (`mcopy` it back and compare);
  - `inspect image` still reads the image;
  - a signed model refuses `--user`.

  Verify: bare-host in a `local:` container, or ask the user.
- [ ] 3.4 Document `--user` in the README and `skills/using-idiot/`, next to `vm boot --user`, saying which to use when. Verify: grep.
- [ ] 3.5 Run `make check` until it passes, then commit: `feat(image): seed a system user into a dangerous image`.
