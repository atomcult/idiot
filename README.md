# 🌱 idiot

**Interactive Devtools for IoT** — a shell environment manager and introspection
tool for Snap and Core development. Switch credentials, stores, and architectures
with a single command; everything takes effect in your current shell session.

```
$ idiot store use staging
$ idiot auth use work-creds
$ idiot status
  auth    logged in  work-creds · you@example.com
  store   staging    abc123xyz
  arch    arm64
  lp      yourname
```

---

## Install

From source:

```sh
make install                   # installs to ~/.local by default
make install PREFIX=/usr/local # optional: override install prefix
```

This builds idiot's Rust helpers (one Cargo workspace in `tools/`:
`idiot-store`, its Snap Store client, `idiot-helper` and `idiot-fetch`),
so it needs a Rust toolchain (`cargo`). `idiot auth` doesn't need
snapcraft: `idiot auth add` logs in itself, in a card on your terminal
where the store, permissions, snaps, channels and expiry can be changed
before you log in, and a mistyped password can be typed again
(`IDIOT_UI=plain` asks line by line). It can scope the credential from
the command line too (`--permissions`, `--snaps`, `--channels`,
`--expires`).

Or as a snap (strictly confined, no interfaces to connect; built for
amd64, arm64, armhf and riscv64):

```sh
snap install idiot
snap install idiot+core idiot+network   # optional tool components, any subset
```

The tools idiot's commands need, and many that Ubuntu Core lacks, come in
optional components. Each runs on the host (or a Core device) with no
packages installed; a host's own copy of a tool is used first when it has
one.

| Component | For | Tools (main ones) | Download |
|---|---|---|---|
| `core` | disk images | debugfs, mke2fs, mtools, sfdisk, sgdisk, parted, erofs, zstd, lz4, cpio, simg2img | 3 MB |
| `vm` | `idiot vm` | qemu for amd64, arm64, armhf, riscv64 (armhf only, on an armhf host); qemu-img; OVMF/AAVMF/RISC-V UEFI firmware | 37 MB |
| `tpm` | TPMs | tpm2-tools, swtpm, swtpm_setup | 2.5 MB |
| `network` | networks | tcpdump, nmap, iw, dig, traceroute, mtr, iperf3, socat, curl, nft, conntrack, arping, ethtool | 22 MB |
| `hardware` | devices | lspci, lsusb, i2c-tools, dmidecode, lshw, smartctl, nvme, gpiod, can-utils, picocom, mmc, flashrom | 3.5 MB |
| `boot` | boot chain | efibootmgr, mokutil, efitools, keyctl, mkimage, fw_printenv, dtc, sbsign/sbverify | 1 MB |
| `debug` | processes and binaries | strace, ltrace, gdb, lsof, file, binutils, elfutils, jq, sysstat, htop, patchelf | 15 MB |

With `idiot+vm` (and `idiot+tpm` for `--tpm`), `idiot vm` boots images on
a host without qemu, firmware or swtpm packages, including an Ubuntu Core
device; a host qemu, with its own firmware, still wins when installed.
armhf and riscv64 have no secure-boot firmware, so they boot without it.
The bundled qemu has no display window: use `--no-gfx` (the default).

Run a bundled tool with `idiot run <tool>` (the bundled copy first, then
the host's), as root with `idiot run --sudo <tool>` (plain `sudo` resets
`PATH`, so it can't find one), or open a shell with every installed
component's tools first on `PATH` with `idiot run --shell`.
`idiot run --list` prints each component, whether it's installed, and its
tools, tab-separated, and `idiot run --which <tool>` which copy idiot would
run and where it's from (`--all`: every copy). A command that needs a tool you don't have says
which component to install. Tools Ubuntu Core 26's base (core26) itself
ships (ip, iptables, unsquashfs, cryptsetup, nc, openssl) are on `PATH`
on Ubuntu Core and aren't repeated. `swtpm_setup` can't create EK or
platform certificates from the bundle (its certificate tool's path is
absolute); install the host's swtpm-tools for that.

Every component is built for each of the snap's architectures with the
same tools. The snap is built on core26 (Ubuntu 26.04), and so are its
components; the armhf UEFI firmware comes from Ubuntu 24.04, as 26.04 no
longer builds one.

### Ubuntu packages on the fly (`idiot pkg`)

For everything else (rg, nnn, bat, tmux, your editor), the snap installs
packages from Ubuntu's 26.04 (resolute) archive into `~/snap/idiot/common/pkg`, to
run host-side. There's no apt on Ubuntu Core, and this needs none:

```sh
idiot pkg refresh                        # fetch the newest -updates/-security indexes
idiot pkg search ripgrep
idiot pkg show ripgrep                   # version, pocket, what an install downloads
idiot pkg provides rg                    # which package has a command: ripgrep
idiot pkg install ripgrep bat tmux vim   # lists what it fetches first
idiot run rg TODO src/                   # or idiot run --shell
idiot pkg outdated                       # what upgrade would change (offline)
idiot pkg upgrade --dry-run              # refresh, then say what it would do
idiot pkg upgrade                        # security fixes, any time
idiot pkg files ripgrep                  # what it put in the prefix
idiot pkg owner vim                      # which package a command or file is from
idiot pkg remove bat
idiot clean pkg                          # drop the download cache
```

Dependencies core26 already has aren't downloaded. The snap carries the
release pocket's index (5.5 MB); `-updates` and `-security` are fetched
live (about 6 MB, only when the archive changed) and checked with `gpgv`
against the Ubuntu archive key, and every `.deb` against its SHA256, so
packages stay current between idiot releases. Packages unpack without
maintainer scripts, so services, setuid tools and anything needing a
postinst won't work; commands keep Ubuntu's names (`batcat`, `fdfind`),
and links a postinst would make with update-alternatives (`vim` for
`vim.basic`) are made for you. Of every version the archive publishes,
idiot takes the newest whose dependencies your core26 satisfies; a package
no version of which fits (one pinned to a libc6 build core26 hasn't got
yet) is refused before anything is downloaded.

`idiot pkg remove` takes away what nothing else needs. A package you asked
for that another still needs is kept as its dependency (and goes with it
later); one that only ever came as a dependency can't be removed while it
is needed by another, and the command says which. Installing a package
that is already there as a dependency marks it as asked for. Conflicts,
Breaks and Replaces aren't checked: when two packages ship the same file,
the one installed last wins, and idiot says so.

`idiot pkg outdated` prints one tab-separated line per package `upgrade`
would move (name, installed version, new version, and `security`,
`updates`, `release` or the source's name), from the last verified
indexes, without the network; `idiot doctor` counts them. A fix Ubuntu
publishes in both `-updates` and `-security` counts as `security`.

Coming from an idiot built on core24: your packages keep working, and
every `idiot pkg` command says they're from 24.04 (noble) until you run
`idiot pkg upgrade` once, which reinstalls them from 26.04.

idiot never adds the launchers to your `PATH`; to use them directly, add
`~/snap/idiot/common/pkg/bin` to the end of it yourself.

All four of Ubuntu's components are there: main, restricted, universe and
multiverse.

#### PPAs and other repositories

```sh
idiot pkg source add ppa:deadsnakes/ppa                # shows its key's fingerprint, asks
idiot pkg install ppa:deadsnakes/ppa/python3.13        # or: --from ppa:deadsnakes/ppa python3.13
idiot pkg source add vendor https://apt.example.com stable main --key vendor.asc
idiot pkg source list
idiot pkg source remove ppa:deadsnakes/ppa             # once nothing from it is installed
```

A PPA's key comes from keyserver.ubuntu.com and must be the one Launchpad
names; any other repository needs `--key`. Either way the fingerprint of
the key that signs the repository is shown once, recorded, and required on
every refresh, and a source is only ever checked with its own key. A source
provides only the packages you name from it: their dependencies come from
Ubuntu when it has them, a plain `idiot pkg install tmux` is always
Ubuntu's, and `upgrade` keeps each package on the source it came from.
Private PPAs and repositories that need credentials aren't supported.

#### Your own .debs and programs

```sh
idiot pkg install ./vendor-tool_2.1_amd64.deb   # dependencies from Ubuntu
mkdir -p ~/snap/idiot/common/bin && cp ~/Downloads/hx ~/snap/idiot/common/bin/
idiot run hx --version                           # found there, run as is
```

A local `.deb` is installed unverified (it's your file), listed with the
source `local`, and left as it is by `idiot pkg upgrade`, which still
updates its dependencies. Anything executable in `~/snap/idiot/common/bin`
is found by `idiot run` and idiot's own commands, after the host's tools
and before idiot pkg's; idiot never changes what's there, so it suits
static binaries from a project's releases (`idiot run --which` shows them
as `own`).

Upgrading: tpm2-tools moved from `core` to `tpm`; if you used them, run
`snap install idiot+tpm`.

The snap keeps its state in `~/snap/idiot/common`, separate from a source
install's `~/.local/share/idiot`; loading one install's shell integration
replaces the other's in that shell. To carry credentials, stores and models
over from a source install, copy them once:

```sh
cp -a ~/.local/share/idiot/. ~/snap/idiot/common/
```

Add shell integration to your rc file (run once):

```sh
eval "$(idiot init bash)"   # or zsh
idiot init fish | source    # fish
```

The `iot` shorthand is also available. Both complete on Tab: commands,
subcommands, each command's options, and the names you saved
(credentials, stores, profiles, VMs), architectures, kernel series and
flavours, store roles and the like. Comma-separated lists complete their
last item (`--permissions package_access,pack<Tab>`, `profile save
--fields`, `prompt --format`), `store check <snap>+<Tab>` offers the
snap's components once `store channels`, `browse` or `check` has seen
them, and values idiot can't know (a search, a
tag) offer nothing rather than file names. In zsh, put the line after
`compinit`; before it, completion is left out.

---

## Prompt

The shell integration keeps `IDIOT_PROMPT` set to the active store, arch
and credential (`staging·arm64·work`), and unset when none is active. It is
worked out in your shell after each `idiot` call, so showing it in a prompt
starts no process. A variable you change by hand shows up after the next
`idiot` call; `idiot prompt` is always current.

starship (`~/.config/starship.toml`; the default `format` includes
`$env_var`, otherwise add `${env_var.IDIOT_PROMPT}`):

```toml
[env_var.IDIOT_PROMPT]
format = "[$env_value]($style) "
style = "bold yellow"
```

bash (`~/.bashrc`, after the `idiot init` line):

```sh
PS1='${IDIOT_PROMPT:+[$IDIOT_PROMPT] }'"${PS1}"
```

zsh (`~/.zshrc`):

```sh
setopt PROMPT_SUBST
PROMPT='${IDIOT_PROMPT:+[$IDIOT_PROMPT] }'"${PROMPT}"
```

fish (`~/.config/fish/functions/fish_right_prompt.fish`):

```fish
function fish_right_prompt
    set -q IDIOT_PROMPT; and echo -n "[$IDIOT_PROMPT]"
end
```

`idiot prompt` prints the same segment on stdout, and takes
`--format store,arch,cred,lp,profile` (any of them, in any order) and
`--separator`. For a prompt that can only run commands, starship's
`custom` module can call it, but that runs idiot on every prompt: about
8 ms from a source install, about 120 ms under the snap.

```toml
[custom.idiot]
command = "idiot prompt"
when = true
format = "[$output]($style) "
style = "bold yellow"
```

---

## Images

From a signed model to a bootable disk image, with the store and
credential this shell has:

```
$ idiot assertion new model                    # kiosk.json
$ idiot assertion sign kiosk.json              # kiosk.model
$ idiot image build kiosk.model                # kiosk.img (--snap, --channel, --validation, --cred, -o)
$ idiot vm boot --detach kiosk.img
```

`image build` runs the host's `ubuntu-image snap` (`snap install
ubuntu-image --classic`: a classic snap, which idiot can't bundle) as you,
no root needed, with `UBUNTU_STORE_ID` and `UBUNTU_STORE_AUTH` as they are
(`--cred <name>` gives it a saved credential, in its environment only).
A gadget with several volumes gives `<model>-<volume>.img` each. It
refuses unsigned drafts, classic models (see below) and an existing
output, and warns when the model's store isn't the active one.

`--user <file>` seeds a signed system-user into a dangerous model's image
(`systems/<label>/auto-import.assert`), checked against the model first,
so the image comes up with that user wherever it boots. snapd reads it
from the seed only for dangerous models; for any other model (or an
image you didn't build), `idiot vm boot --user` gives a VM the user on a
drive instead.

A classic Ubuntu image is built from an image definition, the YAML file
`ubuntu-image classic` takes. Write a new one:

```
$ idiot image define --set name=desk                       # desk.yaml, for this machine's architecture
$ idiot image define --model desk.model --set name=desk    # architecture and series from a signed classic model
$ idiot image define --arch arm64 --snap hello=edge --package vim --set name=pi
$ idiot image define --from old/kiosk.yaml --set name=desk # start from another definition
```

`image define` fills in defaults that agree with each other: the display
name and the artifacts (`<name>.img`, `<name>.manifest`) follow the name,
Ubuntu's seeds are on the series' branch (`resolute` unless `--series`
or the model's base says otherwise), `http://ports.ubuntu.com/` is the
mirror for every architecture but amd64, and the gadget and kernel come
from a board: `pc` for amd64, `raspi` for arm64 and armhf (`--board`
picks one, `--gadget <url|dir>` replaces its gadget). A board is a
proposal taken from `ubuntu-image`'s examples: check it against the
board's own documentation. An architecture without a board needs
`--gadget`. `--set <key>=<value>` gives any value of a definition by its
path (`rootfs.pocket`, `customization.fstab.0.dump`), and always wins over
a default. It is written with the type its key has (`true`, a number, a
mode such as `0750`), a value that doesn't fit is refused, and so is a key
no definition has. A document comes from a file:
`--set customization.cloud-init.user-data=@user-data.yaml`.

On a terminal the whole definition opens in a sheet, as `assertion new`
does for a draft: every value on one screen, checked with `image check`'s
rules as you edit, ✗ and ! on the rows with a problem. Every key a
definition can have has a row, set or not. Enter edits a value or picks
from its choices (architecture, series, class, board, gadget type, the
root filesystem's source, a pocket, true or false); on a cloud-init
document it opens `$VISUAL` or `$EDITOR` on that document alone. Every
list is there too, empty or not: snaps, packages, PPAs, `fstab`,
`manual`'s `make-dirs`, `copy-file`, `execute`, `touch-file`, `add-group`
and `add-user`, and the artifacts. `a` adds an entry and `d` removes it
(the snap and channel menus come from the active store, and a typed name
is always accepted); Enter on an entry unfolds it into a row for each of
its keys (a snap's `store` and `revision`, a PPA's `fingerprint`, an
fstab line's six), and ← folds them away. An entry missing a key it
can't be without is an error until it has one. A PPA's `auth` and a
user's `password` can be typed, as dots, and are never shown. A value
that follows another says so, and stops following once you set it; `d`
on it makes it follow again. `e` opens the whole YAML in the editor (the
only way to edit a key idiot doesn't know, which the sheet lists and
carries as it is), `w` writes, Esc cancels. With `--no-edit`,
`IDIOT_UI=plain` or a terminal smaller than 60×16 it asks for the name,
architecture, series and class line by line instead; without a terminal
it takes the options and defaults and asks nothing. The definition is checked as `image check` does before it
is written (`<name>.yaml` here, `-o <file>`, or `-o -` for stdout), and
an existing file is never overwritten. With `--from`, everything in the
other definition is kept but its revision and, with a new name, what was
named after it (a display name that was its name, its artifacts). Values
are kept as `ubuntu-image` reads them: `0755` stays an octal mode and
`yes` a truth value. Its relative paths are rewritten to name the same
files from the new directory, and its comments aren't carried over. A
definition holding a private PPA's `auth` or a user's `password` is
written readable by you only, and idiot never shows either value.

Check a definition without building it:

```
$ idiot image check desk.yaml
```

`image check` needs no root, network or `ubuntu-image`. It reports what
`ubuntu-image` itself would refuse (a missing key, a value of the wrong
type or outside its key's choices, a list entry without a required field,
a private PPA without a fingerprint, a `manual` path that isn't
absolute), local files the definition names that aren't there (a relative
path is relative to the definition), and a `model-assertion` that isn't
signed, isn't a classic model or is for another architecture. A key it
doesn't know only warns, at any depth. It then lists what a build would run or fetch as
root: scripts, a git gadget, PPAs, a root filesystem tarball, seeds and
any mirror that isn't Ubuntu's.

```
$ idiot image build desk.yaml                  # the artifacts the definition names (--cred, --yes)
```

`ubuntu-image classic` installs packages into a root filesystem, so it
needs root. `image build` shows the same list, asks, and then runs it
through `sudo` itself (your password is asked on the terminal; `--yes`
skips idiot's question, not the list). sudo is asked to keep
`UBUNTU_STORE_AUTH` and `UBUNTU_STORE_ID` by name, so a credential is
never on a command line; a sudo policy that won't keep them stops the
build. The artifacts are written to the current directory as yours, and
root's work directory is removed. If a stopped build left something
mounted in it, idiot removes nothing and names the mounts. A definition
is as trusted as a script you run with sudo: read the list. A git gadget's
build runs as root and sees the store credential.

A model's options (`--snap`, `--channel`, `--validation`, `--user`, `-o`)
are refused with a definition, which carries those itself. A classic
model on its own isn't built: name it in the definition's
`model-assertion`.

## VMs

```
$ idiot vm boot ubuntu-core-24-amd64.img     # the VM "ubuntu-core-24-amd64"
$ idiot vm boot --name gadget --tpm core.img # another, from the same image
$ idiot vm boot --name gadget                # boot it again later
$ idiot vm boot --detach --name web --port 8080:80 core.img  # in the background
$ idiot vm boot --name big --memory 8G --cpus 4 core.img      # a bigger guest
```

Images are read raw:
decompress cdimage's `.img.xz` first (`xz -dk ubuntu-core-24-amd64.img.xz`
keeps the download); `vm boot` and `inspect` refuse an xz, gzip, zstd or
bzip2 file, naming the command.

Every VM has a name (`--name`, else the image's file name) and keeps its
disk, UEFI variables, TPM state and serial log between runs, in
`~/.local/share/idiot/vm/<name>` (`~/snap/idiot/common/vm/<name>` under the
snap) or a `--state-dir` (a new or empty directory, that VM's alone). The image is never written: the guest writes a
qcow2 overlay, so one image can back several VMs and stays pristine.
`--in-place` writes the image itself instead, as idiot used to (for an
image you'll inspect or flash afterwards). The image, `--arch`, `--sb` and
`--in-place` are fixed when a VM is created; `--tpm`, `--gfx`, ports,
`--memory` and `--cpus` can change on any boot and are remembered. A VM
gets 2 GB and all of the host's CPUs unless told otherwise.

`--arch` is one of amd64, arm64, armhf, i386 and riscv64. The host's own
architecture runs with KVM when you can open `/dev/kvm`; otherwise (another
architecture, or you're not in the `kvm` group yet, which `vm boot` points
out) the CPU is emulated, which is slow. armhf and riscv64 have no
secure-boot firmware and boot without it; i386 has no UEFI firmware at all
and boots QEMU's BIOS, saying so.

Each VM forwards one host port to its ssh: 8022 for the first, the next
free one for the others (`--ssh-port` to choose), recorded so `idiot vm
ssh` finds it. `--port host:guest` forwards more; a host port another
running VM forwards is refused, naming that VM, and a recorded forward
that is taken by the next boot moves up to a free port (idiot says which).
VMs on overlays of one image run side by side; one that writes it
`--in-place` runs alone. The serial console stays on the terminal (Ctrl-a
x quits, Ctrl-a c is qemu's monitor) and is also logged to `serial.log` in
the VM's state directory. With `--detach` the command returns once qemu
has started the VM; `idiot vm console <name>` attaches your terminal to
its console (Ctrl-] detaches, the VM keeps running), and the console is
still logged.

```
$ idiot vm list                     # name, arch, running/stopped, port, forwards, memory, CPUs, image
$ idiot vm stop gadget              # power button, then quit after --timeout
$ idiot vm console web               # type into a detached VM's console; Ctrl-] leaves
$ idiot vm logs --console -f --name gadget   # its serial console (--previous: last boot)
$ idiot vm reset gadget             # discard disk, UEFI vars, TPM, snapshots: freshly flashed
$ idiot vm delete gadget            # forget it (the image is untouched)
$ idiot vm scp ./gadget.snap vm:/home/user/   # vm: is the guest
$ idiot vm vars --name gadget       # its UEFI variables: PK, KEK, db, dbx
$ idiot vm tpm --name gadget        # swtpm on a stopped VM's TPM, for tpm2-tools
```

`idiot vm ssh`, `scp`, `vars` and `logs` take `--name <name>`; `tpm` takes
`--name <name>` or a state directory. Without a name, `ssh`, `scp`, `vars`,
`logs` and `stop` act on the only running VM (with several, a picker on a
terminal); `logs --console` also reads the only VM when none is running.

The dev loop, from a built snap to its logs:

A model without console-conf can't be logged into through the console.
Give the VM a system user instead, which snapd creates at first boot from a
removable drive idiot attaches:

```
$ idiot assertion new system-user              # ada.json: your brand, model, ssh key
$ idiot assertion sign --chain ada.json        # ada.assert, with the key's account-key
$ idiot vm boot --detach --user ada.assert kiosk.img
$ idiot vm ssh -- id -un                       # ada: vm ssh, scp, install and logs log in as it
```

Before booting, idiot refuses a system-user the guest would ignore without
a word (another brand, a model it doesn't list, expired, signed by a key
the guest can't verify without `--chain`, unsigned), and warns when none of
your `~/.ssh` keys is in it and it has no password. snapd creates it only
on a device with no users yet. The drive is attached on every boot (and
after `vm reset`) until `--no-user`; it needs `mkfs.vfat` and mtools, the
host's or `idiot+core`'s.

With the guest up, assertions you write can be tried on it directly:

```
$ idiot vm ack kiosk-vs.assert                 # snap ack in the guest (a --chain stream works)
$ idiot vm validate --enforce --refresh kiosk-vs.assert   # ack, enforce, refresh snaps to fit it
$ idiot vm validate                            # the guest's validation sets, on stdout
$ idiot vm remodel kiosk-2.model               # ack, snap remodel, follow it through reboots
$ idiot inspect state --view systems --name kiosk   # the recovery systems after it
```

Each refuses an unsigned draft (naming `idiot assertion sign`), a file of
the wrong type, and a model for another architecture than the VM's before
connecting; whether a remodel is allowed is left to snapd, whose answer is
shown.

```
$ idiot vm install ./my-app_1.0_amd64.snap     # copy, install, follow the change
$ idiot vm logs -f my-app                      # its services' journal
$ idiot vm install ./pc-kernel_custom.snap     # follows it through the reboot
$ idiot vm install hello-world pc-kernel=24/edge   # from the store
```

`install` copies the snaps in and installs them as root in one snapd change,
following it to the end (waiting for ssh when a kernel, gadget or base snap
reboots the guest), then reports each snap's version and revision, or the
failed tasks. A `<file>.assert` next to every snap (as `snap download`
leaves them) makes it an asserted install; otherwise it is `--dangerous`,
and idiot says so. The guest user (the VM's system user, else your
Launchpad username, as for `ssh`) needs passwordless sudo, as console-conf
and system-user accounts have.
`logs` prints a snap's service logs, or the whole journal of the current
boot, on stdout.

An argument that isn't a `.snap` file is a store snap, `<name>` or
`<name>=<channel>` (`--channel` sets it for the others; default `stable`).
idiot downloads it on the host for the VM's architecture (not
`UBUNTU_STORE_ARCH`), from the active store with the active credential
(`--cred <name>` for another saved one, anonymously when there is none),
checks it against the store's sha3-384, and fetches the assertions that
install it asserted. The credential goes to the store only, never into the
VM. Downloads are cached in `~/.cache/idiot/snaps` (readable by you only) and
reused while the channel still points at them.

Snapshots save a stopped VM's disk, UEFI variables and TPM state together,
so a VM can go back to an interesting state (first boot done, keys
enrolled) in seconds instead of a reset and a new install-mode boot:

```
$ idiot vm stop gadget
$ idiot vm snapshot create --name gadget seeded   # after its first boot
$ idiot vm snapshot list --name gadget            # name, taken, UEFI, TPM, ok/broken
$ idiot vm install ./pc-kernel_broken.snap        # ...and the kernel doesn't boot
$ idiot vm stop --force gadget
$ idiot vm snapshot restore --name gadget seeded  # back, TPM-sealed keys and all
$ idiot vm snapshot delete --name gadget seeded
```

The disk snapshot lives inside the VM's overlay (it costs only what the
guest changes afterwards) and the variables and TPM state are copied
beside it, so a restore never pairs a disk with another moment's TPM.
`restore` keeps the snapshot (restore it as often as you like), and it and
`delete` ask first (`--yes` skips the question). Running VMs and
`--in-place` VMs can't be snapshotted; a snapshot of a VM stopped with
`--force` is crash-consistent. `idiot vm reset` discards a VM's snapshots
with its overlay, asking first when it has any (`--yes` skips the
question).

**Changed:** before named VMs, `idiot vm` wrote to the image and threw
the UEFI variables and TPM state away after each run (unless you gave
`--state-dir`). Now nothing is thrown away until you reset or delete the
VM; use `--in-place` if you need the image written.

---

## Inspecting images and assertions

```
$ idiot inspect image core.img                 # model, first boot, seeded snaps
$ idiot inspect image --name a                 # a stopped idiot vm VM's disk (or a .qcow2)
$ idiot inspect diff old.img new.img           # only what differs (--tsv, --state)
$ idiot inspect snap --packages app.snap       # stage packages vs the archive's -updates/-security
$ idiot assertion show pc.model                # headers, snaps, and is the signature good?
$ idiot model pick -o pc.model                 # one from your model repos (idiot model add/update; --force overwrites)
$ snap known model | idiot assertion show -
$ idiot inspect state core.img                 # explore snapd's state: snaps, connections, changes
$ idiot inspect state --name a                 # an idiot vm VM's, running or stopped (--local: this machine's)
$ idiot inspect state --local --view changes    # this machine's changes, their tasks and logs
$ idiot inspect state --json st.json | jq .data.snaps
$ idiot inspect state --view systems --json --name a   # recovery systems: current, default, seeded
```

`inspect state` opens a full-screen explorer of snapd's `state.json`:
tabs for each snap's kept revisions, how interfaces were connected, every
change with its tasks and their logs, the recovery systems (merged with
the seed's `systems/` and modeenv when the source has them: which is
current, default and recovery-capable, which were never seeded from, and
the actions snapd would offer), and the raw tree, which folds.
Enter opens a change's tasks or the tree at an item, Backspace goes back
to the row you left, `/` filters as you type, `?` lists the keys and `q`
quits. It works at 80×24 over a serial console, follows `NO_COLOR`, and
on a terminal smaller than 60×16 says to use `--json` instead. Secrets (macaroons,
discharges, cookies, passwords, URL credentials, anything named like a
key or token) are always redacted first, in every view and in `--json`
and `-o` (mode 0600). `inspect image` shows what an image's seed says,
its recovery systems included (marked `installed from` and `recovery`
when ubuntu-data is readable), and on a booted image names the `inspect
state` command for the rest. `inspect image`, `diff` and `state` read a raw
image or a qcow2 disk (an `idiot vm` overlay with its backing image, through
a qemu-img copy that is removed afterwards, the disk left as it is);
`inspect image --name <vm>` reads a stopped VM's disk, its image for an
`--in-place` one. The model and seeded snaps shown are the current
recovery system's (the one `inspect state` flags `current`; with no
readable state, the newest label, said to be a guess), and a dangerous
image's local snaps in `systems/<label>/snaps/` are listed too, marked
`unasserted`.
| idiot assertion show -
```

`assertion show` checks each signature up the chain of account-keys
to one snapd trusts (this machine's assertion database) or Canonical's
root key, which idiot bundles with Canonical's `models` key, so Canonical
models verify offline. It never adds anything to snapd's database and
needs no root; `--remote` fetches brand keys from the store. It also warns
when a model's store isn't the active one, or a saved model (`idiot
model`) with the same name has another revision. It exits 1 when a
signature is invalid.

---


`idiot inspect snap --packages` compares the stage packages a snap was
built with (its `snap/manifest.yaml`, written when it is built with
`SNAPCRAFT_BUILD_INFO=1`, as Launchpad does) with the newest versions in
its series' `-updates` and `-security` pockets, for its architecture:
each is `current`, `outdated`, `newer` or `release` (unchanged since the
series was released). The pockets are fetched and verified as `idiot pkg`
does, and cached apart from it. `--check` exits 1 when `-security` has a
newer version of any of them, for CI; `--tsv` and `--json` for scripts.

## Fetching assertions

`idiot assertion fetch` fetches assertions from the store and summarises
them as `idiot assertion show` does (`--raw` prints them as served,
`-o` saves them):

```
$ idiot assertion fetch account canonical
$ idiot assertion fetch snap-declaration hello-world
$ idiot assertion fetch snap-revision hello-world 29     # by revision...
$ idiot assertion fetch snap-revision lxd 5.21/candidate  # ...or what a channel has (default: stable)
$ idiot assertion fetch model canonical/ubuntu-core-26-amd64
$ idiot assertion fetch validation-set acme/base-set      # the latest sequence
$ idiot assertion fetch serial brand-id=acme model=gw serial=1234
```

With `--chain` it also fetches everything snapd needs before it accepts
the assertion (signing keys, the snap's declaration, accounts), so a
side-loaded snap can be installed asserted:

```
$ idiot assertion fetch --chain -o hello.assert snap-revision hello-world 29
$ sudo snap ack hello.assert && sudo snap install ./hello-world_29.snap
```

## Writing assertions

```
$ idiot assertion new model                    # the whole draft in one sheet, checked as you go
$ idiot assertion new model --no-snap console-conf   # without the optional console-conf it proposes
$ idiot assertion new model --classic          # a classic model: distribution, optional gadget/kernel
$ idiot assertion new validation-set --snap core26=latest/stable --no-edit
$ idiot assertion new validation-set --snap hello=optional --snap core26=latest/stable,optional --no-edit
$ idiot assertion new system-user              # SSH keys from ~/.ssh, an optional password
$ idiot assertion edit kiosk.json --refresh    # bump the revision, look the snaps up again
$ IDIOT_UI=plain idiot assertion new model     # one header at a time, then $EDITOR
$ idiot assertion edit model my-brand/kiosk    # the published model's next revision, as kiosk.json
$ idiot assertion edit kiosk.model             # ...or from a signed file (or - for stdin)
$ idiot assertion new model --from-store canonical/ubuntu-core-26-amd64   # Canonical's snaps, your model
$ idiot assertion check kiosk.json             # snapd's rules, offline
$ idiot assertion sign kiosk.json -k brand-key # snap sign, then the signature checked
$ idiot assertion list validation-set          # what your account has published (--sequence all)
$ idiot assertion push base-set-4.assert       # publish a signed validation set (asks first)
```

Drafts are the unsigned JSON `snap sign` takes, every scalar a string.
idiot fills in what it knows: the account behind your credential
(`authority-id`, `brand-id`, `account-id`), the target architecture, the
active store, an Ubuntu Core model's essential snaps (`snapd`, the base,
core26 unless you give another, and `pc`/`pc-kernel` or `pi`/`pi-kernel`
in the base's track, proposed only where the store has them for the
architecture: none for armhf in 26), and each snap's ID,
type and channel, or a validation set's revision, from the store as your
credential sees it. The draft is checked against snapd's rules (missing
tracks, essential snaps with `presence`, IDs in a `signed` model, a
system-user's 365 days…) before it is written. `series` is always `16`,
the only series there is: it is filled in, not asked for, and the check
refuses another.

A validation set you write is either a new sequence or a new revision
of the latest one, never both. `assertion new validation-set` asks the
store what your account has under that name and writes a new sequence
(the latest plus one, no `revision`) unless you choose a new revision
of the latest sequence instead: the `next` row in the sheet, or a
question in plain mode. It says which it wrote, with the numbers. A
name the store hasn't got is sequence 1. `--set sequence=3` for a
sequence the store has gets its next revision. A new revision written
this way holds only the snaps you list: to start from what is
published, use `idiot assertion edit validation-set <account>/<name>`.

On a terminal the draft opens in a sheet: every header and snap on one
screen, each problem marked beside its row (✗ an error, ! a warning) as
you edit, the counts in the top line. Enter edits a value in place, or
offers its choices (the grade, the kind of model, a system-user's saved
models and `~/.ssh` keys, a validation set's new sequence or new
revision). The sheet has a row for every header of the type, set or
not (a model's `storage-safety` and `store`, a system-user's `serials`,
`user-presence` and `force-password-change`, `revision`): one with fixed
values opens a menu (a model's `store` offers your saved stores, from
`idiot store add`, or none for the global store, or a store ID you
type; while a menu is open the bottom line says its keys), `d` clears one, and `a` on a header row adds a
header by name, for one snapd doesn't define. Below a model's snaps,
**Authority delegation** has `serial-authority`,
`system-user-authority` and `preseed-authority`: unset is the brand
alone; Enter offers your saved logins' accounts (Space chooses, or type
one), and for system users any account, written as the string `*`. On
the snaps, `a` adds a snap from the ones your credential sees in the
store (or a name you type) and Enter on one unfolds it into a row for
each of its keys (←/→ fold and unfold): its channel first, where Enter
picks among the channels with a revision for the architecture (in a
validation set you can type a revision instead), then its presence, its
modes and its components. A model's validation sets (`a` on their
heading adds one: account, name, sequence, mode), a confdb-control's
groups and a confdb-schema's views and their rules are entries too:
Enter unfolds one, `a` adds one, `d` removes it. `d` on a snap removes
it; `e` opens the
draft in `$VISUAL`/`$EDITOR` and back; `w` writes, once there are no
errors; Escape cancels. `p` on a snap changes its presence. Enter on `brand-id` (or a validation
set's `account-id`) offers your saved logins' accounts: picking another
login's uses that credential for the store lookups too (plain mode
offers the same, in fzf). `authority-id` is never asked for: it follows
the brand (or account), shown as `same as brand-id`. To give another,
pass `--set authority-id=<id>` or set it in the editor (`e`); `d` on its
row makes it follow again. `assertion check` only warns about one that
isn't the brand: snapd refuses to sign one today (a system-user is the
exception: its model's `system-user-authority` says which accounts may
sign one, so nothing is said). A system-user's `format` is never yours to
work out: it is the lowest its headers need (1 with `serials`, 2 with
`user-presence`), settled after the sheet and after the editor, unless
you `--set format=`. `--set since=` takes a date and `--set until=` a
date or a length (`30d`), as the sheet's rows do. The sheet
opens straight away, without waiting for the store: the snaps it
proposes are looked up in the background, one after another on one
connection, while you edit, and filled in when you write (the sheet opens
again if the store has a problem with a snap). The brand comes from your
credential's cached account when `idiot auth status` has seen it.

In every full-screen screen and picker (the sheet, the login card,
`inspect state`, fzf), Ctrl-N/Ctrl-P and Alt-J/Alt-K move down and up
like the arrows, also where plain `j`/`k` would be typed as text (a menu
you can filter, a text field). Over a slow link a terminal can deliver
Alt-J as Escape then `j`, which cancels: Ctrl-N/Ctrl-P never do.
With `--no-edit`, `IDIOT_UI=plain` or a terminal under 60×16, idiot asks
one header at a time instead, then opens the editor until the draft
passes (not with `--no-edit`).

A system-user's password is read twice without echo after the sheet (or
the prompts), and only its SHA-512 crypt hash (from `openssl passwd -6`)
is written, mode 0600. `--set`, `--add` and `--snap` answer without
prompts, for scripts, and are marked as given in the sheet.

`--set` and `--add` reach a key of an entry too, by the path `assertion
check` names it with:

```sh
idiot assertion edit kiosk.json --set 'snaps[hello].modes=run,recover'
idiot assertion edit kiosk.json --set 'snaps[hello].components[extra].presence=optional'
idiot assertion new model … --set 'validation-sets[acme/base].mode=prefer-enforce'
idiot assertion edit 0001-control.json --add 'groups[0].operators=<account-id>'
```

A validation set the model hasn't got is made, and so is a
confdb-control's next group (`groups[1]` when there is one); a snap is
not (`--snap` adds one, since its ID comes from the store). A key the
entry hasn't got is refused, with the ones it has.

A model is an Ubuntu Core model or a classic one (`classic: true`), and
the two take different headers: idiot asks which on a terminal (Ubuntu
Core without one, unless `--classic` or `--set classic=…`; `edit` and a
template keep theirs). A classic model needs a `distribution` (an
os-release ID, default `ubuntu`) and may leave out the gadget and kernel
(a kernel only with a gadget); its app snaps with classic confinement
are marked `classic: true`. In an Ubuntu Core model such a snap is
added with a warning, since a Core device can't install it.

A base that isn't one of Canonical's `core16`–`core26` (`--set
base=core22-desktop`, or typed in the sheet's base menu) is listed among
the model's snaps with type `base`: snapd knows only Canonical's bases by
themselves, and `check` says so when the entry is missing (a `dangerous`
model may leave it out).

`assertion edit` changes only what you change. A model gains no `snapd`,
base snap, `grade` or `distribution` it didn't have (`check` still says
what snapd would refuse), unless you give it another base, whose snaps
are then proposed as for a new model; an empty list stays an empty list;
a header written as a JSON number is read as its text. It takes a
confdb-control draft too.

`assertion edit` reads a draft or a signed assertion: a `.model`, a
stream such as `idiot assertion fetch --chain --raw` or `snap known model`
gives (the one model, system-user or validation-set in it), or, with a
type and key (`model <brand>/<model>`, `validation-set
<account>/<name>[=<sequence>]`), one fetched from the active store. A
signed one becomes the draft it was signed from (without its signing key
and signature, which isn't checked) and is never written to: the draft
goes to `<model>.json`, `<username>.json` or `<name>-<sequence>.json`
here, or `-o`. Reading from stdin asks nothing.

`assertion new --from <file|->` (or `--from-store <key>` for a model or
validation set) starts a different assertion from one of the same type:
its snaps, base, grade and the rest are the defaults, but not its
identity. The authority and brand (or account) default to your account
as usual; the model's name and display name, a validation set's name and
sequence, and a system-user's username, email, name and password are
asked; the revision is left out and the times start from now. Snap IDs
are kept: add `--snap` (or edit with `--refresh`) for snaps the active
store sees differently.

`assertion sign` runs the check, looks up in the store which account the
key is registered to (warning when it isn't the `authority-id`), signs
with `snap sign` (which asks for the passphrase: idiot only passes the
key's name) and reports the result's signature as `assertion show
--remote` sees it. It writes `kiosk.model` (or `<name>.assert`) beside
the draft, or stdout with `-o -`.

`idiot auth keys` shows which of this machine's signing keys can sign
for your account (`ready`), which are registered to another account or
none, and which keys the account has that aren't here. `idiot auth keys
register <key>` registers one, without snapcraft: it asks first and,
unless your credential has `modify_account_key`, logs in once for it
(limited to that permission for a day, and saved nowhere).

```
$ idiot auth keys                      # status, name, sha3-384, account, registered
$ idiot auth keys register brand-key   # snap export-key asks the passphrase
```

`assertion list validation-set` (or `confdb-schema`) lists what your
account has published, from the store's own records: each validation
set's latest sequence with its revision, timestamp and snap count
(`--sequence all` for every one, `--sequence 3` for one), or each confdb
schema's revision and view count. `--tsv` and `--json` are for scripts.

`assertion push` publishes a signed validation set or confdb schema, so
`new`, then `sign`, then `push` needs no snapcraft (`sign` ends by
suggesting it). It takes a file or a stream such as `sign --chain -o -`
writes, sending only the validation set or confdb schema in it. Before
asking, it checks the signature (an invalid one is refused) and, for a
validation set, snapd's rules, and shows what the store has under that
name now; it publishes only on a `y` at the terminal, or with `--yes`.
Devices that track a validation set see what you publish, and a sequence
can only be superseded by a newer one.

A confdb schema is written the same way, its views and storage schema as
JSON:

```
$ idiot assertion new confdb-schema --set name=network --views views.json --storage storage.json
$ idiot assertion sign network.json            # the storage becomes the body {"storage": …}
$ idiot assertion push network.assert
$ idiot assertion edit confdb-schema my-brand/network   # the next revision of the published one
```

Without `--views` and `--storage` they open in your editor (or in the
sheet, with `e`), starting from an example view. `check` checks their
structure (names, each view's rules, `storage`, `request` and `access`,
a `schema` in the storage); `sign` shows snapd's message for anything
deeper, such as a rule whose path the storage schema hasn't got. confdb
is experimental: devices need `snap set system experimental.confdb=true`.

A confdb control, which delegates a device's confdb views to operators,
is signed by the device itself, so idiot writes it as a draft and has a
VM apply it:

```
$ idiot assertion new confdb-control --name kiosk --delegate op-account=my-brand/network/wifi-setup
$ idiot vm control kiosk                       # the VM's delegations: operator, view, authentication
$ idiot vm control kiosk abc123-control.json   # delegate and undelegate to match; the VM signs it
```

`--delegate <operator>=<view>[,<view>…][:<auth>[,…]]` adds a group
(`operator-key` unless `store` is named too); `check` checks account IDs,
the `<account>/<confdb-schema>/<view>` form and the authentications, and
`sign` refuses it. `vm control` needs a VM with a serial and both
`experimental.confdb` and `experimental.remote-device-management` on
(`snap set system …=true` in the VM; idiot never sets them), and asks
before changing anything.

---

## Repositories and targets

Model assertions to start from, kept in git repositories (Canonical's
built in, your own added by name) and cloned under
`~/.local/share/idiot/models` (`~/snap/idiot/common/models` under the snap):

```
$ idiot model update                     # clone or pull every repo (or one: update <name>)
$ idiot model list                       # each repo, ✓ once cloned
$ idiot model add customers git@example.com:me/customer-models.git
$ idiot model pick --signed              # fzf over *.model; copies it here (-o <file>, -o -)
$ idiot model remove customers           # forget a repo you added, and its clone
```

`model pick --unsigned` picks drafts (`*.json`) instead, and `--force`
overwrites a file that is already there.

An Ubuntu kernel's source from Launchpad (`main-next`, else `master-next`;
Launchpad has no shallow clones), and example snaps and gadgets from
GitHub:

```
$ idiot kernel noble raspi               # into ./linux-raspi-noble (--dest <dir>)
$ idiot kernel noble --branch            # pick the branch in fzf (--series, --flavour too)
$ idiot example list                     # built-in and saved examples, ✓ once mirrored
$ idiot example pc-gadget --branch       # clone one (pick the branch in fzf)
$ idiot example iot-example-snaps --subdir --bare   # just one snap's directory, no .git
$ idiot example add my-snap canonical/my-snap       # save a <user>/<repo> or URL by name
$ idiot example update                   # refresh the local mirrors
$ idiot example drop --all               # delete the mirrors (remove forgets a saved one)
```

Two settings commands read, set in your shell like the store and
credential:

```
$ idiot arch set arm64                   # UBUNTU_STORE_ARCH (no argument: pick in fzf)
$ idiot arch status
$ idiot arch unset                       # back to the host's architecture
$ idiot lp set yourname                  # your Launchpad username (vm ssh, scp, install)
$ idiot lp status
$ idiot lp unset
```

---

## Profiles

Save the whole setup once and switch it with one command:

```
$ idiot profile save staging-ci          # credential, store, arch, lp
$ idiot profile use staging-ci
$ idiot profile list
  * staging-ci  auth ci · store staging · arch arm64 · lp alice
    personal    auth me · store none
$ idiot profile unset                    # clear what staging-ci set
```

A profile records names (credential, store), never credential contents.
Settings that aren't set when you save are recorded as cleared, so using
the profile clears them (`store none` switches back to the global store).
`--fields auth,store` records only those; the rest are left as they are when
you use it. `profile use` checks everything before changing anything: a
profile naming a removed credential changes nothing. It sets
`IDIOT_LP_USER` for the current shell only and leaves the username saved
with `idiot lp set` alone. `idiot profile status` (and the `profile` row in
`idiot status`) shows what has changed since. `idiot profile unset` clears the
settings the active profile records and forgets it, leaving the rest.

---

## Credentials and stores

```
$ idiot auth add work                    # log in and save it as 'work'
$ idiot auth use work                    # make it active in this shell
$ idiot auth import ci ci.login          # save a file from snapcraft export-login
$ idiot auth unset                       # no active credential
$ idiot auth remove old                  # delete a saved credential
$ idiot store add staging abc123xyz      # save a store ID by name
$ idiot store use staging
$ idiot store remove staging
```

A credential belongs to the store you were using when you added it:
`idiot auth add ci` with `staging` active pairs `ci` with `staging`. From
then on `idiot status`, `auth use`, `store use` and `store unset` warn when
the active credential and store don't match, and say how to fix it:

```
warning: credentials 'ci' belong to store 'staging', but store 'prod' is active
         switch: idiot store use staging · re-pair: idiot auth bind ci · any store: idiot auth bind --any ci
```

The warning never blocks anything. `idiot auth bind [<name>]` re-pairs a
credential with the active store; imported credentials, and ones saved
before idiot recorded pairings, have none and are never warned about until
you bind them.

A personal Ubuntu One login usually works in the global store and in every
brand store its account belongs to. Mark such a credential for any store
and it is never warned about: `idiot auth bind --any [<name>]`, or
`idiot auth add --any <name>` when you add it. Plain `idiot auth bind`
pairs it with one store again.
`idiot auth list` shows each credential's store after its expiry, and
`idiot auth list --tsv` prints them for scripts (name, account, store ID,
expiry; `--fetch` asks the store for accounts it hasn't seen yet).

Credentials saved by idiot v0.2.0 and earlier can carry base64 padding that snapd
(`snap download`, `ubuntu-image`, `snap prepare-image`) can't read: it
then downloads anonymously, so private and brand-store snaps fail with a
404. idiot repairs a credential the next time you activate or export it
(`Repaired credentials 'work'`), and `idiot doctor` lists any still
affected.

### Checking a store

When a snap won't download, the store answers 404 for many reasons. `idiot
store check` works out which one (and, with a component, `idiot store
check pc-kernel+nouveau-ko --channel 26.04/stable`, whether snapd could
install it: released with that revision, downloadable, and both of its
assertions in the store):

```
$ idiot store check ce-dummy --arch arm64
Checking ce-dummy in store 'ce-team-test' for arm64, latest/stable

  ✓ credential 'work'
  ✓ member of store 'ce-team-test' (view)
  ✓ ce-dummy is visible with your credential (private to anonymous users)
  ✗ no arm64 revision in latest/stable

✗ ce-dummy isn't released for arm64 in latest/stable; arm64 revisions are in: latest/edge
```

It looks the snap up as snapd does, tries the download without and with
the credential (downloading nothing), and checks your role in the store
and the credential itself: expiry, `package_access`, and padding snapd
can't read. It exits 0 when the snap can be downloaded.

```
$ idiot store search hello               # what the active store finds (--tsv, --json, --pick)
$ idiot store channels ce-dummy          # revisions per channel and arch (--tsv)
$ idiot store channels idiot --components  # each channel's component revisions (snap+comp)
$ idiot store tracks ce-dummy            # tracks, guardrails, the default (publishers see all)
$ idiot store list --account             # your stores and roles, the active one marked
$ idiot store list --tsv                 # saved stores for scripts: active (*), name, ID
$ idiot store status                     # the active store's ID, or global (stdout)
$ idiot store snaps                      # the snaps in the active store (--pick: fzf)
$ idiot store snaps --cred ce-admin      # with another saved credential, once
$ idiot store members --role admin       # who is in the store, and with which roles
$ idiot store import                     # save your stores (pick and name them; --all for all)
```

Removing the active store (`idiot store remove`) or the active credential
(`idiot auth remove`) deactivates it too, as `store unset` or `auth unset`
would.

`idiot store metrics` shows how many devices run a snap you publish or
collaborate on, from the store's metrics (a credential with
`package_metrics`, which `idiot auth add` asks for by default): one row
per channel, version, OS, country or architecture, with a sparkline of the
range and the latest count.

```
$ idiot store metrics ce-dummy                        # by channel, the last 30 days
$ idiot store metrics ce-dummy --metric version --weekly --from 2026-06-01
$ idiot store metrics ce-dummy --metric country --tsv | sort -k3 -n | tail
```

`idiot store browse` explores the store in fzf: the snaps `store snaps`
lists (or the ones you name), each one's channel map in the preview, and,
when you open a snap, its channel map and every revision (released or
not, when your credential may read the history), with each channel's
components where the snap has them, and its tracks in the header when
your credential may read its history. Enter on a row prints
snap, channel, architecture and revision; Escape goes back. Filters
narrow the list and the rows, and `--tsv` prints the rows instead:

```
$ idiot store browse                                  # the whole store, in fzf
$ idiot store browse --arch arm64 --channel edge      # snaps with an arm64 edge revision
$ idiot store browse --version '1.4*' --tsv           # where is 1.4 released?
$ idiot store browse --publisher alice --private      # alice's private snaps
$ idiot store browse ce-dummy --unreleased --revisions --tsv
$ idiot store browse hello core22 --tsv               # public snaps work without a credential
$ idiot store browse pc-kernel --tsv --components --channel 26.04/stable   # one row per component
$ idiot store browse --search hello                   # explore what a search finds
```

`store snaps` lists a whole brand store only for its admins, with a
credential that has `store_admin` (`idiot auth add ce-admin --permissions
store_admin,package_access`); otherwise it lists the snaps you publish or
collaborate on there and says what the full list needs. `store members`
needs the same (an admin with `store_admin`) and fails without it; it
leaves members' emails out unless asked (`--email`). `--cred <name>`
works on all of them and never changes the active credential.

idiot also knows when each credential expires, read offline from the
credential itself when it's added or imported (or from the store, the
first time `idiot auth status` runs for an older one). `idiot status`,
`idiot auth list` and `idiot auth status` show it (`expires in 41d`,
yellow within a week, red once expired; `idiot auth status --cred ci`
shows a saved credential without activating it, and an expired one is
reported expired), and the first idiot command
each day warns when the active credential expires within
`IDIOT_CRED_WARN_DAYS` days (default 7; `0` warns only once it has
expired):

```
idiot: credential 'ci' expires in 3d — renew with: idiot auth add
```

---

## Troubleshooting

`idiot clean` removes what piles up, after listing it and asking
(`-n` only lists, `--yes` doesn't ask):

```
$ idiot clean containers                       # snapcraft's leftover LXD build containers
$ idiot clean snaps                            # sideloaded (x<N>) snaps, never idiot itself
$ idiot clean pkg                              # idiot pkg's download cache
$ idiot clean eval                             # eval files interrupted commands left
$ idiot clean complete                         # Tab completion's cache of snap names
$ idiot clean -n                               # all five, listed
```

When something doesn't work, run `idiot doctor`. It checks the shell
integration, the install, every tool idiot's commands use (and which copy
they'd run: yours or a snap component's), KVM and the VM firmware,
credential permissions and expiry, saved stores, data left behind by
another install, and, once you've used `idiot pkg`, its packages
(commands whose files or libraries went missing, packages from an earlier
series, a stale security index, sources without a verified index),
without changing anything or touching the network:

```
$ idiot doctor
Shell integration
  ✓ shell integration           bash, from the snap
  ✓ data directory              ~/snap/idiot/common

Install
  ✓ snap                        idiot, revision x7, v0.1.0
  ✓ idiot-store helper          /snap/idiot/x7/lib/idiot/libexec/idiot-store
  ✓ idiot-fetch                 /snap/idiot/x7/lib/idiot/libexec/idiot-fetch
  ✓ idiot-helper                /snap/idiot/x7/lib/idiot/libexec/idiot-helper

Tools
  ✓ qemu-system-x86_64          vm component
  ! swtpm not found — needed by idiot vm boot --tpm; snap install idiot+tpm (or install the swtpm package)
  ...

VMs
  ! /dev/kvm is not accessible — VMs will be emulated (slow); run: sudo usermod -aG kvm you, then log in again
  ✓ amd64 secure boot firmware  /snap/idiot/components/x7/vm/usr/share/OVMF/OVMF_CODE_4M.secboot.fd OVMF_VARS_4M.ms.fd
  ...

Credentials and stores
  ✓ credentials                 3 credentials, private
  ! credential 'old' has padding snapd can't read (private snap downloads 404) — repair it with: idiot auth use old
  ✓ active credential           work
  ✓ work                        expires in 41d
  ! credential 'ci' expires in 3d — renew it with: idiot auth add
  ✓ stores                      1 saved store

Data directories
  ✓ data                        ~/snap/idiot/common
  ✓ eval files                  none stale

Packages
  ✓ installed                   12 from ubuntu, 2 from ppa:deadsnakes/ppa
  ✓ commands                    ~/snap/idiot/common/pkg/bin
  ! the security index was last fetched 11 days ago — idiot pkg upgrade
  ! 3 updates waiting (1 security) — idiot pkg upgrade
  ✓ source ppa:deadsnakes/ppa   verified 20261130T204326Z

6 warnings
```

`✓` is fine, `!` is worth knowing (something some commands need is
missing), `✗` is broken, and makes it exit 1. `idiot doctor --quiet` prints
only the `!` and `✗` lines, and nothing when all is well. It runs without
the shell integration too, to tell you that's what's missing. It also says
(`!`) when a shell's integration is from another version of idiot, and
(`✗`) when a source install runs in a shell that loaded the snap's
integration.

---

## How it works

The shell wrapper hands each `idiot` command a private temp file; commands
that change your environment write `export`/`unset` lines there, and the
wrapper reads, deletes and evaluates the file afterwards, so the changes land
in your current shell, not a subprocess. Nothing a command prints is ever
eval'd: stdout and stderr reach your terminal or pipe as-is
(`idiot auth export work | …`, `idiot run …`, `idiot pkg list`).

Under the snap, commands that only manage idiot's own state (`auth use`,
`store use`, `arch`, …) run confined. Commands that need host tools, the
network or your files (`vm`, `run`, `inspect`, `auth add`, …) are handed
back to your shell through the same file and run there, as you, from the
snap's files; that's why the snap needs no interfaces. Your `PATH` and
`LD_LIBRARY_PATH` are never changed: a tool bundled in the snap gets what it
needs in its own process only. After a snap refresh nothing needs
reloading, unless the integration itself changed.

The integration records which version of it a shell loaded
(`IDIOT_INIT_ID`). When an upgrade changes it, commands in already-open
shells say "This shell's idiot integration is from another version of
idiot" on stderr, with the line to run again (`eval "$(idiot init bash)"`),
and carry on as usual; `idiot doctor` says so too.

---

## Development

```sh
make          # lists every target and variable (make help)
make check    # shfmt + shellcheck, cargo fmt --check + clippy
make fmt      # auto-format shell and Rust files
make test     # the Rust helpers' unit tests and tests/unit/ (offline, no snap)
make test-sh  # tests/unit/ alone (seconds; the pre-commit hook runs it)
make purge    # uninstall + delete all user data
```

GitHub Actions runs `make check` and `make test` on every push and pull
request to `main` (`.github/workflows/check.yml`), with the snap's Rust
channel and the same shellcheck. bare-host needs LXD and a built snap, so
it stays a local check.

Pack the snap and test it and its components on a bare host (a throwaway
LXD container with none of their packages):

```sh
make snap                 # pack into build/amd64/, then check: every promised tool is in its component, every binary amd64
make bare-host            # ...and runs, with all its components
make bare-host BOOT=1     # also boot Ubuntu Core 26
make snap ARCH=arm64      # another architecture, cross-built on amd64 (or armhf, riscv64)
make bare-host ARCH=arm64 REMOTE=my-arm64-box   # ...run on its own LXD
make snaps                # all four, in turn
make snap-clean ARCH=arm64   # after editing a snap/local script: snapcraft only rebuilds a part when its YAML changes
```

Each architecture gets its own `build/<arch>/`, since the components have
the same names for every architecture. To run only some components, call
`tests/bare-host` yourself: `tests/bare-host build/amd64/idiot_*_amd64.snap
build/amd64/idiot+vm.comp build/amd64/idiot+tpm.comp`.

bare-host never uses the default LXD remote (`--remote`, default `local`),
mounts nothing from the host, and deletes the container afterwards
(`--keep` to look around).

### Releasing

A tag is the release: the snap's version is `version: git` and
`idiot version`'s is `git describe --tags --always --dirty`, so build
from a clean checkout of the tag (anything uncommitted makes it
`-dirty`).

```sh
git tag v0.11.0 && git checkout v0.11.0
make snap                                        # build/amd64/: the snap and its components, checked
make bare-host                                   # in a local: container
make bare-host BOOT=1
snapcraft upload build/amd64/idiot_*_amd64.snap --release edge \
    --component core=build/amd64/idiot+core.comp --component vm=build/amd64/idiot+vm.comp ...
```

Upload each component with its snap (`--component <name>=<file>`, all
eight). The snap is `grade: devel`, so the store releases it only to
edge and beta; it needs `grade: stable` in `snap/snapcraft.yaml` before
candidate or stable.

---

## Contributing

```sh
make hooks    # wire up git hooks (run once after cloning)
```

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/).
The `pre-commit` hook runs `make check`; `commit-msg` enforces the format.

---

## License

Copyright © 2026 Lauren Brock

idiot is free software: you can redistribute it and/or modify it under
the terms of the GNU General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option)
any later version. See [LICENSE](LICENSE).

Releases up to and including v0.12.0 were published under the MIT
license; the GPL applies from the commit that changed it onward.
