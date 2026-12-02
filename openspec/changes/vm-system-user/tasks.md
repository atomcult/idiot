## 1. Check snapd's behaviour

- [x] 1.1 Confirm the design's snapd facts on every base idiot boots:
  - `66-snapd-autoimport.rules` and `snapd.autoimport-device@.service` are the same in the core20, core22, core24 and core26 snaps (`/snap/core*/current/usr/lib/udev/rules.d/`, or from `snap download`);
  - qemu's `usb-storage,removable=on` on `qemu-xhci` shows `removable` = 1 in the guest on amd64 and arm64 (look at `/sys/block/sd*/removable` in a booted guest, or ask the user).

  Record the results in design.md's Risks. If a base differs, narrow the help and spec to the bases that work. Verify: the notes in design.md.

## 2. `--user` on `vm boot`

- [x] 2.1 In `share/vm.sh`, add `vm_user_drive <assert> <img>`. It builds a 1 MiB FAT image with `tool mkfs.vfat -C` and copies the stream in as `::/auto-import.assert` with `tool mcopy`. A missing tool goes to `missing_tool`, which names `core`. Verify: `mdir -i <img> ::` lists `AUTO-IMPORT.ASSERT` (tests in 2.5).
- [x] 2.2 Add `vm_user_check <assert> <image>` to `share/vm.sh`. It reads the stream's system-user headers (and any account-key's `public-key-sha3-384`). It reads the image's model with `share/image.sh`'s `image_partitions` and `image_read_model`. It dies naming the reason for each refusal in the spec:
  - not one signed system-user, or an unsigned JSON draft;
  - the brand;
  - the authority;
  - `models` or `series`;
  - `until`;
  - the missing account-key.

  It says on stderr that the model couldn't be read when it can't, and warns when no `~/.ssh/*.pub` key is listed and there is no password. Verify: the offline checks in 2.5.
- [x] 2.3 In `cmd/vm` `do_run`, parse `--user <file>` and `--no-user`:
  - with `--user`, run the check before any VM state is written;
  - copy the file to `<state>/user.assert` (0600);
  - record `user=<username>`;
  - on every boot where `user.assert` exists, build `<state>/user-drive.img` and add `-device qemu-xhci,id=uxhci -drive if=none,id=user0,format=raw,readonly=on,file=… -device usb-storage,bus=uxhci.0,drive=user0,removable=on`;
  - `--no-user` removes the copy, the drive and the `user` key.

  Add both options and the "only on a device with no users yet" sentence to the boot help. Verify: `idiot vm boot --help`, and qemu's arguments in 2.5.
- [x] 2.4 Check that `vm reset` keeps `user.assert` and the `user` key. Verify: the reset check in 2.5.
- [x] 2.5 Add `tests/bare-host.d/vm-user` (offline, needs idiot+core and idiot+vm). It builds a Core-like image as `tests/bare-host.d/inspect` does, with a model for brand `xyz`, model `kiosk`. Its system-user fixtures are hand-written text (headers and a dummy signature, since nothing here verifies one). It checks:
  - wrong brand, model not listed, expired, no account-key, and a JSON draft are each refused, naming the reason, with no VM directory left;
  - a good one boots `--detach` on that image (the firmware just runs), and qemu's arguments hold `usb-storage` with `removable=on`;
  - the drive's `auto-import.assert` is byte-for-byte the file;
  - `user.assert` is mode 600;
  - a second boot attaches it again, `vm reset` keeps it, and `--no-user` removes it.

  List it in `tests/bare-host`'s header. Verify: bare-host in a `local:` container, or ask the user.
- [x] 2.6 Document `--user` in the README's vm section and `skills/using-idiot/` (first login on Core without console-conf: `assertion new system-user`, `assertion sign --chain`, `vm boot --user`). Verify: grep for `--user` in both.
- [x] 2.7 Run `make check` until it passes, then commit: `feat(vm): give a VM a system user at first boot with --user`.

## 3. Log in as the VM's user

- [x] 3.1 Add `vm_login_user <name>` to `share/vm.sh`. It prints the recorded `user`, else `require_lp_user`'s user. With neither, it fails naming `idiot lp set <username>` and `idiot vm boot --user`. Use it in `cmd/vm`: in `_vm_target`, and in `do_ssh` and `do_scp` when a VM is chosen (`--port` alone keeps the Launchpad user). Update `vm ssh`'s help text. Verify: with `IDIOT_LP_USER` unset and a hand-made `vm.conf` holding `user=ada` and a running marker as `vm-snapshot` fakes it, `vm ssh` runs ssh with `User=ada` (check with a stub `ssh` on PATH in the test).
- [x] 3.2 In `cmd/inspect/state`, take the user for `--name` over ssh from `vm_login_user`, and name it in the ssh and sudo errors. Verify: the stub-ssh check in 3.3.
- [x] 3.3 Add the stub-ssh checks to `tests/bare-host.d/vm-user`:
  - the recorded user wins over `IDIOT_LP_USER`;
  - with neither, `vm install hello-world` fails naming both commands before any download;
  - `inspect state --name` uses the recorded user.

  Verify: bare-host in a `local:` container, or ask the user.
- [x] 3.4 Update `skills/using-idiot/` and the README where they say vm ssh uses the Launchpad user. Verify: grep for "Launchpad" near `vm ssh`.
- [x] 3.5 Run `make check` until it passes, then commit: `feat(vm): log in as the VM's system user`.

## 4. Booted-guest bare-host checks

- [ ] 4.1 Add `tests/bare-host-user-fixture <model.assert> <key>` (run by the user on their own machine, since it signs). It needs a model that `ubuntu-image` can build. Into a directory, it writes:
  - `core.img`, built with `ubuntu-image snap`, or with `idiot image build` once `image-build` lands;
  - a throwaway `id_ed25519` pair;
  - `user.assert`: a system-user `idiot-test` for the model's brand and model, with that public key, signed `--chain` with `<key>`.

  It never copies the user's own keys or credentials. Verify: run it and `idiot assertion show <dir>/user.assert` (asks the user).
- [ ] 4.2 Add `--boot-user <dir>` to `tests/bare-host`. It pushes the directory to the container and runs `tests/bare-host.d/vm-guest`. Verify: `tests/bare-host --help` lists it.
- [ ] 4.3 Add `tests/bare-host.d/vm-guest <dir> [<seconds>]` (as root; idiot+vm, idiot+tpm, idiot+core). It boots `--detach --user` and waits for `vm ssh -- true` with the fixture's key. Then:
  - `vm ssh -- id -un` prints `idiot-test`, and `sudo -n true` works;
  - `vm scp` copies a file in and back unchanged;
  - `vm install` installs a local `.snap` (a minimal one packed with `snap pack` in the container, `--dangerous`) and `hello-world` from the store, and `snap list` in the guest shows both;
  - `vm logs` prints the journal, and `vm logs hello-world` (or the snap's name) doesn't fail;
  - `inspect state --name <vm> --json` prints JSON with the installed snaps.

  It stops the VM with `vm stop`. Verify: bare-host in a `local:` container with `--boot-user`, or ask the user.
- [ ] 4.4 Remove the "stops before ssh" gap from `tests/bare-host.d/vm-install`'s header and point to `vm-guest`. Verify: read the header.
- [ ] 4.5 Run `make check` until it passes, then commit: `test(vm): ssh, scp, install, logs and inspect state against a booted guest`.
