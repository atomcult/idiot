# Design

## Context

`ubuntu-image` (`~/work/ubuntu-image`, 3.6) is shipped as a classic snap
(`confinement: classic`, base core24). It stages the tools it needs:
dosfstools, mtools, fdisk, e2fsprogs, fakeroot and others. For snap
images it uses snapd's image code as a library, not the host's
`snap prepare-image`. That code (`store/tooling` in snapd) reads
`UBUNTU_STORE_ID` and `UBUNTU_STORE_AUTH` (or
`UBUNTU_STORE_AUTH_DATA_FILENAME`).

**Checked (task 1.1, Dec 2026, ubuntu-image 3.10.10, as an ordinary
user, no sudo):** `ubuntu-image snap -O <dir> -w <dir>` built Canonical's
signed `ubuntu-core-24-amd64` (28 s, `pc.img`, 3.0 GB) and
`ubuntu-core-24-pi-arm64` (24 s, `pi.img`, 3.4 GB) from the global store,
anonymously. Root isn't needed for snap images, and each image is named
after its gadget volume. The spec stands as written.

`ubuntu-image snap -O <dir>` writes `<volume>.img` per gadget volume. Its
README says it needs root. Its snap states (`internal/statemachine/snap*.go`)
call no `mount` or `losetup`: the filesystems are built from directories
with mkfs `-d` and mtools. So a snap (not classic) build is expected to
work unprivileged. Task 1.1 checks that.

idiot is strictly confined with no interfaces. It can't run a classic
snap's binary while confined, and it can't stage `ubuntu-image` into a
component, because ubuntu-image is a snap and not a deb. As a host
command, though, it runs in the user's shell, where `/snap/bin` is on
PATH.

## Goals / Non-Goals

**Goals:**
- Signed model to bootable image in one idiot command, with the shell's
  store and credential.
- A dangerous dev image that comes up with a user, without the VM drive.

**Non-Goals:**
- Classic images (image definitions, root, debootstrap).
- Bundling `ubuntu-image` or reimplementing it.
- Preseeding (`--preseed`), cloud-init, `--revision` pins, components
  (`--comp`). They can be added later as pass-throughs.
- Signing. `image build` takes only signed models.

## Decisions

**Wrap `ubuntu-image`, not `snap prepare-image`.** `prepare-image` only
lays out a seed directory. Turning that into partitions from the gadget's
`gadget.yaml` is what `ubuntu-image` exists for. The cost is a host
dependency that idiot can't stage. The `require` hint covers it.

**Run unprivileged.** Under sudo, the store variables would need
`--preserve-env` and the output would need a `chown`. Root also isn't
needed for snap images, by the reading above. If task 1.1 finds a case
that does need root, the spec is revised before section 2 starts, rather
than adding sudo quietly.

**The credential only in the child's environment.** `--cred` reads the
saved file into `UBUNTU_STORE_AUTH` for the one `ubuntu-image` process
(`UBUNTU_STORE_AUTH="$(cat …)" ubuntu-image …` in a subshell). It is
never in argv, never exported to the user's shell, and never logged.
`ubuntu-image --debug` isn't passed, because its debug output could echo
the environment.

**The seed write for `--user` uses idiot's own tools.** `share/image.sh`'s
`image_partitions` finds `ubuntu-seed`'s offset and `image_read_model`
finds the label. Then `mcopy -i <img>@@<offset>` writes into the FAT
partition, the same way `inspect image` reads it. The system-user check
is the one `vm-system-user` adds (`vm_user_check`). If that change lands
first, the check moves to a module both can include (`share/sysuser.sh`).
Section 3 depends on it.

**A new top-level group.** Building isn't inspecting, so it doesn't
belong under `inspect`. It isn't a VM action or an assertion either.
`image` leaves room for later subcommands (for example `image flash`).

## Risks / Trade-offs

- [`ubuntu-image` turns out to need root for some gadgets] → task 1.1.
  The fallback is a spec change to `sudo --preserve-env=UBUNTU_STORE_ID,UBUNTU_STORE_AUTH`
  plus a `chown`, decided before implementation.
- [A brand store's snaps need a credential with download permission] →
  `ubuntu-image`'s error is shown. The help names `idiot auth use` and
  `--cred`.
- [bare-host containers may not run snapd, so they can't install the
  classic snap] → the build check is skipped with a note when
  `snap install ubuntu-image --classic` fails. The refusals are still
  checked offline.
