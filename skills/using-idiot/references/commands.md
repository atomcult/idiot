# idiot command reference

Every command takes `--help` (or `help`) and prints usage on stderr.
`idiot <group> --help` lists a group's subcommands. Check `--help` for
options not listed here before guessing.

## Contents

- [Environment: status, auth, store, arch, lp, profile](#environment)
- [VMs](#vms)
- [Inspecting](#inspecting)
- [Assertions](#assertions)
- [Tools and housekeeping](#tools-and-housekeeping)
- [Development checkouts](#development-checkouts)
- [Environment variables](#environment-variables)

## Environment

These change the current shell, so they need the shell integration loaded
in the same shell (see SKILL.md). They run confined under the snap.

| Command | Does |
|---|---|
| `idiot init bash\|zsh\|fish` | The shell integration: the `idiot`/`iot` functions, `IDIOT_PROMPT`, and Tab completion (zsh: after `compinit`); snap names, `store check --channel` and a snap's components (`store check <snap>+<component>`, or the second word) complete from what idiot's store commands have already seen in the active store (never a network call on Tab); fixed lists complete too (`store members --role`, `store browse --type`/`--confinement`, `kernel` series and flavours), and comma lists complete their last item (`auth add --permissions`, `profile save --fields`, `prompt --format`, `store browse --arch`). `idiot __complete <words>` is its internal helper; agents don't need it |
| `idiot status` | Active store, credential (and expiry), arch, lp user, profile |
| `idiot prompt [--format store,arch,cred,lp,profile] [--separator s]` | The same as one segment on stdout |
| `idiot auth list [--tsv [--fetch]]` / `status [--cred n] [--cached\|--refresh]` | Saved credentials with expiry and store (`--tsv` on stdout: name, account ID from the cached status, store ID (empty: global, `*`: any), expiry as Unix time, account state: empty when current, `stale` when cached before the credential was saved again, or with `--fetch` `rejected`/`store error`, then the cached username; `--fetch` asks the store for accounts not cached yet or stale, a host command); the active one's login status (`status` asks the store, or shows its cached answer; `--cred n`: a saved credential's, without activating it; an expired credential is reported expired, exit 2) When the store asks for a credential's discharge to be renewed, idiot keeps the renewed one in the saved file it came from (the active credential's too, when `UBUNTU_STORE_AUTH` is that login), so it renews once, not per command |
| `idiot auth add <name> [--permissions …] [--snaps …] [--channels …] [--expires …]` | Logs in (interactive: an inline card on a terminal, with the permissions, snaps, channels and expiry editable, the password masked and the OTP asked only when needed; `IDIOT_UI=plain` or a terminal that can't hold it: line prompts) and saves a credential paired with the active store (`--any`: for any store). Doesn't activate it. **Leave to the user.** With `store_admin` among the permissions it also keeps a Model Service token for 24 hours, so `store models`/`signing-keys` need no login that day (a failure only warns). |
| `idiot auth use <name>` / `unset` | Activate / clear a credential (sets `SNAPCRAFT_STORE_CREDENTIALS`, `UBUNTU_STORE_AUTH`, `IDIOT_ACTIVE_CRED`); `auth remove` of the active credential clears it too |
| `idiot auth import <name> <file>` | Save a credential exported by snapcraft |
| `idiot auth keys [--tsv\|--json] [--cred n]` | This machine's `snap keys` joined with the account's registered keys (stdout): status `ready` (can sign for the account), `elsewhere` (account's, not here), `other-account`, `unregistered`, `unknown`; without a credential `registered`/`unregistered` from anonymous lookups. TSV: status, name, sha3-384, account, registered. Host command |
| `idiot auth keys register <key> [--yes] [--cred n]` | Register a local key to the account (asks first; `--yes` without a terminal). Needs `modify_account_key`: otherwise it logs in once (the login card) limited to it for a day, saved nowhere. `snap export-key` asks the key's passphrase. **Leave to the user** (login, passphrase). Host command |
| `idiot auth export [<name>] [-f <file>]` | Credential on stdout, or to a file. **Never let it reach the transcript.** |
| `idiot auth bind [--any] [<name>]` | Re-pair a credential with the active store; `--any`: for any store, never warned about |
| `idiot auth remove <name>` | Delete a saved credential (confirm first) |
| `idiot store add <name> <id>` / `use <name>` / `unset` / `status` / `list [--tsv]` / `remove` | Saved stores; `use` sets `UBUNTU_STORE_ID` and `IDIOT_ACTIVE_STORE`; `status` prints the active ID or `global` (stdout); `list --tsv`: active (`*`), name, ID (stdout); `remove` of the active store deactivates it |
| `idiot store check <snap>[+<component>] [--channel c] [--arch a] [--cred n]` | Why a snap can (exit 0) or can't (exit 1) be downloaded from the active store: membership, release, credential (expiry, permissions, padding). With a component (`snap+comp` or `snap comp`), then whether snapd could install it: released with that revision (else the channels that have it), downloadable, and its `snap-resource-revision` and `snap-resource-pair` assertions served. Downloads nothing. `--channel` is read as snapd reads it: `beta` is `latest/beta`, a bare track `2.0` is `2.0/stable`. Host command |
| `idiot store search <term> [--category c] [--arch a] [--all-risks] [--private] [--tsv\|--json\|--pick] [--cred n]` | Search the snaps the active store shows (brand store snaps too), stable only unless `--all-risks`; the store's ranking. TSV: name, snap ID, publisher, `verified`\|`-`, version, channel, summary. A term with any of ``=&\|><!(){}[]^"~*?:\/`` is refused before any request. Nothing found: empty stdout, exit 0. Host command |
| `idiot store channels <snap> [--arch a] [--components] [--tsv]` | The snap's channel map (stdout; `--tsv`: channel, arch, revision, version, released). A stderr hint names the snap's components. `--components`: each channel's components instead; `--tsv` rows: channel, arch, snap revision, component, kind, revision, version, created |
| `idiot store tracks <snap> [--tsv\|--json] [--cred n]` | The snap's tracks, the default first (stdout). Publishers and collaborators (`package_access`): every track with status, creation date and version-pattern guardrail; others: the tracks in the public channel map with `-` fields and a stderr note why. TSV: track, status, created, version pattern, `default`\|`-`; `--json`: `{source, tracks}`. Host command |
| `idiot store import [--all] [--cred n]` | Save the stores the account belongs to (skips global and saved ones). Interactive picker and name prompts; `--all` uses names from the display names. Host command |
| `idiot store list --account [--tsv] [--cred n]` | Your stores and roles (stdout), the active one marked `*` |
| `idiot store snaps [--tsv \| --pick] [--cred n]` | Snaps in the active store (stdout); the full list only for admins with a `store_admin` credential |
| `idiot store browse [<snap>… \| --search <term>] [filters] [--tsv [--revisions]] [--cred n]` | Explore the active store in fzf (needs a terminal; `--search <term>`: what `store search` finds instead of the store's list, no credential needed); for agents always `--tsv`: one row per snap/channel/arch (snap, channel, arch, revision, version, released, type, base, confinement, publisher, visibility), or per revision with `--revisions` (snap, revision, version, arches, status, uploaded, channels or `-`, base, confinement, grade), or per channel component with `--components` (snap, channel, arch, snap revision, component, kind, revision, version; not with `--revisions`). Filters: `--arch`, `--channel` (`edge` is `latest/edge`, `2.0` is `2.0/stable`, `2.0/*`, `*/stable`), `--version` glob, `--revision`, `--type`, `--base`, `--confinement`, `--since YYYY-MM-DD`, `--status`/`--unreleased` (revisions), `--name` glob, `--publisher`, `--private`/`--public`. Host command |
| `idiot store members [--role r] [--email] [--tsv] [--cred n]` | The active brand store's members: username, roles, display name (stdout); admins with a `store_admin` credential only. Emails only with `--email`: other people's data, keep them out of the transcript unless needed. Host command |
| `idiot store models [--tsv] [--cred n]` / `store signing-keys [--tsv] [--cred n]` | The active brand store's Model Service: registered models (name, series) or signing keys (name, SHA3-384; fetch one with `assertion fetch account-key <name>`). Needs its own login once a day (store_admin, asked on the terminal, not saved as a credential; only a 24-hour token is kept, 0600, never printed); fails without a terminal, for the global store, or for a store with no Model Service. Only names and series/hashes are requested: never API keys or who made them. What it lists is recorded for Tab. Host command |
| `idiot store metrics <snap> [--metric channel\|version\|os\|country\|arch\|device-change] [--weekly] [--from/--to YYYY-MM-DD] [--tsv \| --json] [--cred n]` | How many devices run a snap (publishers and collaborators, a `package_metrics` credential). Default: by channel, daily, the 30 days ending yesterday. For agents `--tsv`: date, series, value (`-` for none), or `--json` (the store's metric object). No data yet: empty stdout, exit 0. Host command |
| `idiot arch set <arch>` / `unset` / `status` | Sets `UBUNTU_STORE_ARCH` (amd64, arm64, armhf, riscv64, …) |
| `idiot lp set <user>` / `unset` / `status` | Launchpad username (also the VM guest user for `vm ssh` when the VM has no system user) |
| `idiot profile save <name> [--fields auth,store,arch,lp]` | Record the current setup (names only, never credential contents) |
| `idiot profile use <name>` / `unset` / `list` / `status` / `remove` | Switch everything at once (checks everything before changing anything); `unset` clears what the active profile set |

Commands whose name argument is optional (`auth use`, `auth remove`,
`auth export`, `profile use`, `profile remove`) open an fzf picker without
one: always pass the name.

`auth use`, `profile use` and `auth export` repair a credential with
base64 padding (saved by older idiot), which snapd can't read: it then
downloads anonymously and private or brand-store snaps 404. If snap
downloads 404 with an idiot credential, run `idiot doctor`.

The active credential and store are warned about when they don't belong
together; the warning says how to fix it and never blocks.

## VMs

| Command | Does |
|---|---|
| `idiot image build [--snap s[=ch]\|--snap f.snap]... [--channel c] [--validation enforce\|ignore] [--cred c] [-o f] <file.model>` | Build an Ubuntu Core image from a signed model with the host's `ubuntu-image snap` (classic snap: `snap install ubuntu-image --classic`; idiot can't bundle it), as the user, no root; the shell's `UBUNTU_STORE_ID`/`UBUNTU_STORE_AUTH` (or `--cred`, in its environment only) reach it. Writes `<model>.img` (several gadget volumes: `<model>-<volume>.img`, no `-o`), never over a file; refuses drafts (names `assertion sign`), non-models, classic models (names a definition's `model-assertion`); warns when the model's store isn't the active one. `--user <file>` (dangerous models only): seed a signed system-user as `systems/<label>/auto-import.assert`, checked as `vm boot --user` checks it; other grades are refused naming `vm boot --user` (the way for signed models and existing images). Host command |
| `idiot image build [--cred c] [--yes] <file.yaml>` | Build a classic image definition with `ubuntu-image classic`, **as root through `sudo`**, which idiot calls itself (a model build never does). Refuses first: everything `image check` calls an error, a model's options (`--snap`, `--channel`, `--validation`, `--user`, `-o`), no `artifacts`, an existing artifact, a current directory too deep for ubuntu-image's 80-character work directory. Shows what runs or is fetched as root and asks (default no); `--yes` skips the question; without a terminal `--yes` is required and sudo must need no password. sudo keeps `UBUNTU_STORE_AUTH`/`UBUNTU_STORE_ID` by name only (`--cred` in sudo's environment alone); a policy that won't keep them stops the build. Artifacts go to the current directory under the definition's names, owned by the user; the work directory is removed through sudo, never while something is mounted in it (then it is left and named, exit non-zero; idiot never unmounts). A file is taken as a definition by content, not suffix. Host command |
| `idiot image check <file.yaml>` | Check a classic image definition (`ubuntu-image classic`'s YAML) without building: structure (required keys, `architecture`, `class`, gadget, one rootfs source, artifact names), local files it names (relative to the definition), and its `model-assertion` (signed, `classic: true`, same architecture; warns for another store). Unknown keys and no `artifacts` only warn. Then lists what a build would run or fetch as root (scripts, a git gadget, PPAs, tarball, seeds, a non-Ubuntu mirror). No root, network or `ubuntu-image`; all on stderr; exits 1 on an error. Host command |
| `idiot vm boot [--name n] [--arch a] [--tpm] [--no-sb] [--in-place] [--ssh-port p] [--port h:g] [--state-dir d] [--detach] [--memory <size>] [--cpus <n>] [--gfx\|--no-gfx] <image> [-- qemu-args]` | Create and boot a VM (foreground, serial console; Ctrl-a x quits; `--detach`: in the background, the console to its log, returning once qemu has started it). `--memory` (MB, or with M/G; default 2G) and `--cpus` (default: all the host's) are remembered, as are `--tpm`, `--gfx` and ports; the image, `--arch`, `--sb` and `--in-place` are fixed at creation. The image must be raw: an xz/gzip/zstd/bzip2 one (cdimage's `.img.xz`) is refused naming `xz -dk <file>` (or the format's tool); `inspect image`/`diff`/`state` refuse it the same way. On an armhf host only armhf VMs boot (QEMU runs no 64-bit guests there; another `--arch` fails before qemu starts) |
| `idiot vm boot --name n` | Boot an existing VM again |
| `idiot vm list` | Name, arch, state, ssh port, image |
| `idiot vm console [--name n]` | Type into a `--detach`ed VM's serial console and see its output; Ctrl-] detaches and leaves it running; one attachment at a time; needs a terminal (`reset` fixes it if idiot is killed while attached) |
| `idiot vm ssh --name n [ssh-args]` / `scp --name n src dst` | As the VM's system user (`vm boot --user`), else the lp user (`--port` alone: the lp user), on the VM's forwarded port (`:path` is the guest side for scp) |
| `idiot vm boot --user <file> \| --no-user` | Attach a signed system-user (`assertion sign --chain`) on a removable USB drive that snapd's auto-import reads at first boot (core20+; only on a device with no users yet), kept across boots and `vm reset` until `--no-user`; refused before booting when the guest would ignore it (brand, authority, models/series, until, no account-key for its key, unsigned or a JSON draft); records its `username` as the login user for ssh/scp/install/logs/inspect state. Needs mkfs.vfat and mtools (host or `idiot+core`) |
| `idiot vm ack [--name n] <file>...` | `sudo snap ack` each signed file (streams too) in the running VM, saying each assertion's type and key; refuses drafts (names `assertion sign`), missing files and non-assertions before ssh; needs passwordless sudo |
| `idiot vm remodel [--name n] [--offline] [--timeout s] <file.model> [<file>.snap...]` | Ack the signed model, `snap remodel --no-wait` (local snaps as `--snap`, their `.assert` as `--assertion`), follow the change through reboots, then say the guest's model; a model for another architecture is refused before ssh; whether it's allowed is snapd's call. Recovery systems after: `inspect state --view systems --name n` |
| `idiot vm validate [--name n] [--enforce\|--monitor\|--forget] [--refresh] [<file>\|<acct>/<name>[=<seq>]]` | A file is acked and named by its headers; `--refresh` (only with `--enforce`) is followed as a change; no mode and no set: the guest's `snap validate` table on stdout (the only stdout of these three) |
| `idiot vm control <vm> [--json]` / `vm control <vm> <file.json> [--yes]` | The VM's confdb delegations on stdout (operator, view, authentication per line; `--json`: as a confdb-control draft) / make them match a draft: shows what it delegates and undelegates, asks (or `--yes`), then sends snapd's `POST /v2/confdb` (`snap debug api`, delegations first) so the device signs the new confdb-control; refused for another device's draft, a VM without a serial, or with `experimental.confdb`/`experimental.remote-device-management` off (idiot never turns them on) |
| `idiot vm install --name n [--channel c] [--cred name] <snap>...` | Copy in and install in one change, following reboots; a `<snap>` is a `.snap` file (`<file>.assert` beside every one makes them asserted, else `--dangerous`) or a store snap `name[=channel]`, downloaded on the host for the VM's arch with the active credential, verified, cached, with its assertions |
| `idiot vm logs --name n [snap[.app]] [-f] [-n lines]` | The guest journal on stdout |
| `idiot vm stop [--timeout s] [--force] <n>` | Power button, then quit after the timeout |
| `idiot vm logs --console [--name n] [-f] [--previous]` | The serial console log (running or stopped VM) |
| `idiot vm vars --name n` (or a state directory) | UEFI secure boot variables (PK, KEK, db, dbx) |
| `idiot vm tpm --name n` | swtpm on the stopped VM's TPM state for tpm2-tools |
| `idiot vm snapshot create [--name n] <snapshot>` | Save a stopped VM's disk, UEFI vars and TPM state under a name (not `--in-place` VMs) |
| `idiot vm snapshot list [--name n]` | Its snapshots on stdout: name, taken, UEFI, TPM, ok/broken (works while running) |
| `idiot vm snapshot restore [--yes] [--name n] <snapshot>` | Put the stopped VM back to it (the snapshot is kept; confirm first) |
| `idiot vm snapshot delete [--yes] [--name n] <snapshot>` | Remove every part of it, broken ones too (confirm first) |
| `idiot vm reset [--yes] <n>` | Discard disk overlay, UEFI vars, TPM state and snapshots (confirms when it has snapshots) |
| `idiot vm delete [--yes] <n>` | Forget the VM; the image is untouched (confirm first) |

The image is never written unless `--in-place`: the guest writes a qcow2
overlay in the VM's state directory. The image, `--arch`, `--sb` and
`--in-place` are fixed when the VM is created. The first VM gets ssh port
8022, later ones the next free port.

## Inspecting

Host commands. Image inspection needs the `core` component (or the host's
e2fsprogs, mtools and fdisk).

| Command | Does |
|---|---|
| `idiot inspect image <disk>` / `inspect image --name <vm>` | A raw image or qcow2 disk (an idiot vm overlay), or a stopped VM's disk (its image if `--in-place`; a running VM is refused naming `vm stop` and `inspect state --name`). Model, its recovery systems (marked `installed from`/`recovery` from modeenv), pre-seeded, first boot, seeded snaps (a booted image: names `inspect state <img>` for its snapd state). Model and snaps from the current recovery system (state's `current`, else the only/newest label with a note), marked `current` when there are several; local snaps in `systems/<label>/snaps/` marked `unasserted` (`inspect diff` compares the current label and counts them) |
| `idiot inspect diff [--tsv] [--state] <a.img> <b.img>` | Only what differs (raw images or qcow2 disks) |
| `idiot inspect state [--view <v>] [--json \| -o <file> [--force]] <file \| - \| --name <vm> \| --local>` | Full-screen explorer of snapd's state.json (tabs 1–5: snaps and kept revisions, connections, changes and task logs, recovery systems, a folding raw tree; Enter opens, Backspace back to where you were, `/` filter, `?` keys, `q` quit; at least 60×16, else use `--json`) from a state file, a raw or qcow2 Core image, stdin, an idiot vm VM (ssh while running, its disk when stopped) or this machine (sudo). Secrets are always redacted; `--json`/`-o` export the redacted state. `--view systems --json`: the recovery systems as a JSON array (label, brand-id, model, revision, grade, timestamp, seed-time, current, default, recovery, good, seeded, in-seed (null for a state file), actions); `--json` with another `--view` is refused. This machine's changes: `inspect state --local --view changes` |
| `idiot inspect snap <file.snap>` | Its snapcraft.yaml or snap.yaml |
| `idiot inspect snap --packages [--check] [--tsv\|--json] <file.snap>` | Its manifest's stage packages against its series' -updates/-security for its arch (network the first time; cached): package, snap version, archive version, pocket, status (`current`/`outdated`/`newer`/`release`). `--check`: exit 1 when -security has a newer one. No manifest: fails (needs `SNAPCRAFT_BUILD_INFO=1` builds). Host command |

## Assertions

Host commands. Drafts are the unsigned JSON `snap sign` takes (every
scalar a string); snap IDs, types and revisions come from the active
store, as the credential sees it.

| Command | Does |
|---|---|
| `idiot assertion fetch [--chain] [--raw \| -o f] <type> <key>...` | Fetch an assertion (account (no ID: the credential in use's account), account-key (a SHA3-384, or a key name from `snap keys` or `idiot store signing-keys`), store, model (`<brand>/<model>`, the brand an account ID, a saved login's name, a cached username or a saved store whose brand idiot looked up; offline, ambiguous names fail), snap-declaration `<snap>`, snap-revision `<snap> <rev>` or `<snap> [<channel>]` (default stable), validation-set `<acct>/<name>`, or any type by `header=value`) and summarise it; `--chain` adds what snapd needs to accept it. Host command |
| `idiot assertion show [--remote] <file \| ->` | Headers, snaps, signature chain; exit 1 on an invalid signature. Offline for Canonical models; never touches snapd's database |
| `idiot model list` / `add` / `remove` / `update` / `pick` | Model assertion repos; `pick` copies a model out of them (fzf, `--signed`/`--unsigned`, `-o f\|-`; an existing file is refused, before the picker for `-o`, unless `--force`); `update` needs git |
| `idiot assertion new <model\|system-user\|validation-set\|confdb-schema\|confdb-control> [--classic] [--from file\|- \| --from-store key] [--set h=v]... [--add h=v]... [--snap name[=channel][,optional]]... [--for <length>] [--sign [-k key] [--chain\|--no-chain]] [--arch a] [--cred c] [--no-edit] [-o file\|-]` | A system-user's `since` defaults to an hour ago (a device clock a little behind still accepts it) and `until` to 1 day after it; `--sign` (or `s` in the sheet) writes the draft, then signs it as `assertion sign` does (key picker, passphrase on the terminal); a system-user gets `--chain` unless `--no-chain`; from `edit` it replaces the signed file beside it; a failed sign leaves the draft and names the retry; `--sign -o -` is refused; a plain write ends with `Sign it with: idiot assertion sign <file>`. `--for 8h` (`m`/`h`/`d`/`w`) sets another length, not with `--set until`; in the sheet Enter on `until` picks a length (1h…1 year) or takes a typed length, date or RFC 3339 time (a length follows `since` when it changes; a date stays), and plain mode's `Valid until` takes a length too. `--snap name=optional` (or `name=channel,optional`, `,required`): the snap's presence, for models and validation sets; a validation-set snap given a presence and no channel gets no revision (any revision), a model's essential snaps can't have one; `=invalid` (validation sets) marks it invalid. With `--from`/`--from-store` (`<brand>/<model>`, `<acct>/<name>[=<seq>]`; not system-users): another assertion of the type as defaults, minus its identity (authority, brand/account, name, display name, sequence, revision, times; a system-user's username, email, name, password). On a terminal opens the draft sheet (every header and snap on one screen, live ✗/! marks; Enter edits or picks, `a`/`d` add/remove a snap, Enter on a snap picks a channel, `e` $EDITOR, `w` writes once error-free (`s`: writes, then signs), Esc cancels; defaults: the credential's account (Enter on `brand-id`/`account-id`, or the plain-mode prompt with fzf: a saved login's account instead, which also switches the credential the store lookups use; `authority-id` is never asked for and has no menu: it follows `brand-id`/`account-id` (`same as brand-id`), also when there is no account yet, unless given with `--set authority-id=<id>` or set in `e`, and `d` on its row makes it follow again; another authority is a warning from `check`, not an error (snapd refuses to sign one today); a login whose account isn't known is listed with why, a stale one marked `not checked`), the arch, the active store, the base (Canonical's `core16`–`core26`; Enter on `base` picks one, re-proposing the essentials; `core16`/`core18` write the old model format: `gadget`/`kernel` headers like `pc=18`, other snaps in `required-snaps` with no channel or presence, no `grade`, and no `base` header for core16; a classic model takes core20+), the base's essentials, and on core24+ Ubuntu Core models an optional `console-conf` in the base's track, left out with `--no-snap console-conf`); `--no-edit`, `IDIOT_UI=plain` or a terminal under 60×16 ask line by line instead (then $EDITOR unless `--no-edit`). Fills each snap's ID/type/channel or revision from the store when writing (the sheet reopens on a store problem); the sheet opens before the store answers (one background lookup run for all the proposed and `--snap` snaps; the account from the credential's cached status when there is one), checks, writes `<model>.json` / `<username>.json` / `<name>-<seq>.json` (never overwrites). Without a terminal every required header must be given. `--classic`: a classic model (`distribution`, default `ubuntu`; gadget and kernel optional, a kernel only with a gadget; classic-confined app snaps marked `classic: true`); asked on a terminal, Ubuntu Core otherwise |
| `idiot assertion new confdb-schema --views <file> --storage <file>` | A confdb-schema draft (`<name>.json`): `account-id` from the credential, `authority-id` following it (another is a warning), `name`, `summary`; views and storage kept as JSON (numbers allowed in storage). Without the files: the editor from an example view (plain mode) or the sheet (one row per view, `e` edits, `d` drops a view); without a terminal both files are required. `check`: names, non-empty rules, storage/request/access per rule (nested content inherits access), `schema` in storage; `sign` sends storage as the body `{"storage": …}` and shows snapd's message when it refuses; `edit confdb-schema <acct>/<name>` and `new --from-store` take the published one. Devices need `experimental.confdb` |
| `idiot assertion new confdb-control [--name <vm>] [--delegate <op>=<view>[,…][:<auth>[,…]]]...` | A confdb-control draft (`<serial>-control.json`): `brand-id`, `model`, `serial` (`--set`, or from the VM with `--name`, which also starts from its current delegations) and `groups` of operators, `<account>/<confdb-schema>/<view>` views and `operator-key`/`store` authentications; no `authority-id`. `check` applies snapd's rules; `sign` refuses it (the device signs): apply it with `vm control` |
| `idiot assertion edit <file\|-> [--refresh] [--snap name[=channel][,optional]]... [--set …] [--no-edit] [--sign [-k key] [--chain\|--no-chain]] [-o file\|-]`, `idiot assertion edit model <brand>/<model>` / `validation-set <acct>/<name>[=<seq>]` | Same sheet (or prompts), the input's values shown; a model's revision already raised (the file's beside it, can be set back), a validation set's next revision or new sequence to choose, the timestamp moved on; `--refresh` looks snaps up again; keeps fields it doesn't model. Input: a draft, a signed assertion or a stream holding one (`assertion fetch --chain --raw`), or fetched from the active store with a type and key. A signed input is never written to: the draft goes to `<model>.json` etc. here (never overwriting) or `-o`. Stdin (`-`) asks nothing |
| `idiot assertion check <file.json\|->` | snapd's rules for the three types, offline; exit 1 on an error |
| `idiot assertion sign <file.json> [-k key] [--chain] [-o file\|-] [--force]` | `--force` replaces an existing signed file (otherwise refused). Checks, warns when the key isn't registered to the `authority-id` (store lookup), runs `snap sign -k <key>` on the terminal (it asks the passphrase; idiot never reads the key), writes `<name>.model`/`.assert` beside the draft (a signed Ubuntu Core model ends with `idiot image build <file>` as the next step) (0600 for system-users), reports the signature status. Without `-k` and a terminal: snap's `default` key |
| `idiot assertion list validation-set\|confdb-schema [<name>] [--sequence latest\|all\|N] [--tsv\|--json] [--cred n]` | What the credential's account has published (stdout): validation sets' name, sequence, revision, timestamp, snap count (the latest sequence of each by default); confdb schemas' name, revision, timestamp, view count. None: empty stdout, exit 0. Host command |
| `idiot assertion push <file\|-> [--yes] [--cred n]` | Publish a signed validation set or confdb schema (a file, or a `sign --chain` stream: only that assertion is sent). Refuses unsigned drafts, other types and an invalid signature; checks a validation set against snapd's rules; shows the store's current sequence/revision and asks `[y/N]` (`--yes` without a terminal). Publishing is irreversible: confirm with the user first. Nothing on stdout. Host command |

## Tools and housekeeping

| Command | Does |
|---|---|
| `idiot run [--sudo] <tool> [args]` | A bundled tool, else the host's |
| `idiot run --list` / `--shell` | Components and their tools / a shell with them on PATH |
| `idiot run --which [--all] <tool>...` | The copy idiot run uses and where it's from (host, snap, `pkg:<package>`, `component:<name>`); exit 1 naming the component for a missing one |
| `idiot doctor [--quiet]` | Read-only, offline health check; exit 1 on `✗`. Includes idiot pkg's packages once used (broken commands, an earlier series, a stale security index, updates waiting in the last verified indexes, an interrupted change the next install/upgrade/remove finishes) |
| `idiot pkg install <pkg>...` | Needs `idiot+pkg` (every `pkg` subcommand does; installed packages run without it). Ubuntu 26.04 (resolute) packages into `~/snap/idiot/common/pkg`, minus what core26 has; prints what it fetches; run them with `idiot run`. A package that would put a file outside the prefix (under a link out of it, or a file name with a newline) or an index entry whose name isn't a package or `.deb` name is refused before anything is moved; a removal or upgrade leaves (and names) a file whose directory now leads outside the prefix |
| `idiot pkg remove <pkg>...` / `upgrade` / `refresh` | Remove (and unneeded deps; one asked for that another still needs is kept as a dependency, one that is only a dependency is refused naming what needs it) / everything to the newest / fetch the update indexes (an index is used only when its InRelease has a good signature, from a key that hasn't expired or been revoked, is for the suite asked for, and isn't past its Valid-Until; one pkg command at a time, `another idiot pkg command is running (pid N)` otherwise) |
| `idiot pkg outdated` / `upgrade --dry-run` | What upgrade would change: name, installed version, new version, `security`/`updates`/`release`/source name (TSV on stdout; offline, from the last verified indexes; empty when current; exit 0) / refresh, then say on stderr what it would install, upgrade and remove, with the download size, changing nothing. A version in both `-updates` and `-security` counts as `security` (also in `pkg show`). Host commands |
| `idiot pkg files <pkg>` / `owner <file \| command>` | Full paths of what an installed package put under `~/snap/idiot/common/pkg/root` / the installed package a file there (full path, or relative to `root/`) or a pkg command (no `/`: its launcher's package) came from; fails "nothing installed with idiot pkg owns …" otherwise. stdout data, offline, run confined |
| `idiot pkg source add ppa:<o>/<n>` / `add <name> <url> <suite> <comp>... --key <f>` / `list` / `remove <name>` | PPAs and apt repos for idiot pkg: the key's fingerprint is shown and asked about (`--yes`); confirm with the user first, it trusts a new key. Install from one with `idiot pkg install <source>/<pkg>` |
| `idiot pkg install ./file.deb` | A local package (unverified, `local` in `pkg list`, dependencies from Ubuntu, kept by upgrade). Static binaries go in `~/snap/idiot/common/bin`, found by `idiot run` |
| `idiot pkg provides <command>` | The Ubuntu packages that ship a command (`rg` → ripgrep, `fdfind` → fd-find), offline |
| `idiot pkg list` / `search <term>` / `show <pkg>` | Installed (TSV: name, version, asked\|dependency, source) / name and description search / details and what an install would fetch |
| `idiot clean [containers \| snaps \| pkg \| eval \| complete] [-n] [--yes]` | Remove snapcraft build containers / sideloaded snaps (never the idiot snap it runs from) / idiot pkg's download cache / stale eval files (older than a day, the user's own) / Tab completion's cache (none: all five; e.g. `idiot clean eval`, which doctor suggests for stale eval files); `-n` lists what would go (confirm first) |
| `idiot version [--short]` | Version |

## Development checkouts

Need git: Classic only.

| Command | Does |
|---|---|
| `idiot kernel [<series>] [<flavour>] [--branch b] [--dest d]` | Clone an Ubuntu kernel from Launchpad (no shallow clones: large) |
| `idiot example clone <repo> [--dest d] [--branch b] [--tag t] [--subdir p] [--bare]` | Clone an example repo (cached mirror); `list` / `add` / `remove` / `update` |

Options documented as "omit value for fzf picker" open a picker when given
without a value: always pass the value in a non-interactive shell.

## Environment variables

| Variable | Set by / for |
|---|---|
| `SNAPCRAFT_STORE_CREDENTIALS`, `UBUNTU_STORE_AUTH`, `IDIOT_ACTIVE_CRED` | `auth use`: what snapcraft and snap use |
| `UBUNTU_STORE_ID`, `IDIOT_ACTIVE_STORE` | `store use` |
| `UBUNTU_STORE_ARCH` | `arch set` |
| `IDIOT_LP_USER` | `lp`, `profile use` (this shell only) |
| `IDIOT_PROMPT` | Kept current by the wrapper for prompts |
| `IDIOT_CRED_WARN_DAYS` | Days before expiry to warn (default 7) |
| `IDIOT_DATA_HOME`, `IDIOT_CACHE_DIR` | State directories (set by `init` under the snap) |
| `NO_COLOR` | Disable colour |
