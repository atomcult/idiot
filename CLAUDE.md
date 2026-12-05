# idiot

Shell environment manager for Snap Store development. The shell wrapper
function (from `idiot init`) runs each command with `IDIOT_EVAL_FILE`
pointing at a private temp file; commands append `export`/`unset` statements
there and the wrapper sources it, so environment changes take effect in the
current shell. stdout is ordinary data output (never eval'd); messages,
progress and errors go to stderr.

## Confined and host commands

The snap is strictly confined with no interfaces. Confined, idiot only
changes its own state (plus the bundled fzf). **A command runs confined only
if it touches nothing but idiot's state and needs no tool but fzf;
everything else is a host command** and carries a `# idiot: host` line in
its header. Under the snap, the function `idiot init` defines (and its
Tab completion) calls the host-side idiot,
`/snap/<instance>/current/lib/idiot/idiot`, which runs host commands,
help, `version`, `prompt` and `__complete` itself, and re-runs any other
command confined through `/snap/bin/<instance>` (`run_cmd` →
`run_confined`, marked `IDIOT_COUNTED=1` so it's counted once): `snap
run` costs ~63ms and buys nothing for a host command. When idiot runs
confined and meets a host command (from `/snap/bin` without the function,
or a confined command's host form), it hands it to the user's shell with
`emit_handoff`: the eval file gets one quoted invocation of the host-side
idiot. Outside a snap every command runs directly.

- `idiot init` (from the snap) exports `IDIOT_SNAP`, `IDIOT_DATA_HOME` and
  `IDIOT_CACHE_DIR`: that is the host side's environment. Never `SNAP`.
- "Confined" is `IDIOT_CONFINED` (set in `share/common.sh`: the idiot
  snap's `SNAP` when `SNAP_NAME` is `idiot`, else empty). Never test
  `SNAP` itself: a shell started by another snap has one too.
- **Never** export PATH or LD_LIBRARY_PATH into the user's shell. A bundled
  tool gets whatever it needs only in its own process (`tool`,
  `snap_app`, `require`'s fallback); host tools run with the user's
  environment.
- Bundled tools live in the snap's optional components (`core vm tpm
  network hardware boot debug pkg`, `IDIOT_COMPONENTS`; `pkg` also holds
  idiot pkg's indexes in `share/pkg/`), each mounted at
  `/snap/<instance>/components/<rev>/<name>`. The snap build writes an
  index per component to `share/components/<name>` (one tool per line),
  so a missing tool's error names its component even when it isn't
  installed.
- Host commands can't set variables (they run after the eval file is
  read). A command that needs to both use host tools and export must be
  split.
- A command that is confined in one form and needs the host in another
  (`store list` vs `store list --account`) stays confined, with no host
  line, and hands the host form over itself: `emit_handoff <words…>`
  with the same arguments, then exit.

## Commands

```sh
make            # = make help: every target and variable, one line each
make hooks      # configure git to use .githooks/ (run once after cloning)
make check      # shfmt + shellcheck, cargo fmt --check + clippy (before every commit)
make test       # cargo test --workspace + tests/unit/ (sh checks: no snap, LXD or network)
make test-sh    # tests/unit/ alone (the pre-commit hook runs it after make check)
make fmt        # rewrite files to match shfmt / rustfmt style
make install    # install to $PREFIX (default: ~/.local); builds idiot-store,
                #   idiot-helper and idiot-fetch (needs cargo)
make install-sh # the shell tree only (the snap builds the helpers in its own part)
make uninstall
make purge      # uninstall + delete user data dirs
make snap [ARCH=arm64]   # pack into build/<arch>/ (default: this machine's arch;
                #   another is cross-built on amd64), then snap/local/check-components:
                #   promised tools in each index, every binary for the snap's arch
make snaps      # make snap for amd64, arm64, armhf and riscv64 in turn
make snap-clean [ARCH=]  # after editing a snap/local script a part calls (snapcraft
                #   only rebuilds a part when its YAML changes)
make bare-host [ARCH=] [BOOT=1] [REMOTE=r]   # tests/bare-host on build/<arch>/:
                # the snap + components in a bare local: LXD container: every
                # tool runs, data/helpers/wrappers work, idiot run, refresh,
                # (BOOT=1) Ubuntu Core boots from vm+tpm; checks in tests/bare-host.d/
tests/bare-host [--boot download --kvm] [--keep] <snap> [<comp>...]   # by hand
```

Test containers go on `local:` (or `--remote`): the default LXD remote on
Lauren's laptop is her NAS.

## Spec-driven changes (OpenSpec)

Non-trivial changes go through OpenSpec: propose with the `openspec-propose`
skill, implement with `openspec-apply-change`, then `openspec-archive-change`
(explore ideas first with `openspec-explore`). Changes live in
`openspec/changes/<name>/`; accepted behaviour in `openspec/specs/`. Project
context and artifact rules are in `openspec/config.yaml`. Check with
`openspec validate --all`.

## Git workflow

- **Always commit after making changes.** Do not leave the working tree dirty.
- **Use Conventional Commits** for all commit messages:
  `<type>(<scope>): <description>`
  Common types: `feat`, `fix`, `docs`, `refactor`, `chore`, `style`, `test`
  Examples:
  ```
  feat(init): add iot() alias for all shells
  fix(logo): use octal escapes for POSIX printf compatibility
  docs: trim README to selling points
  chore: add MIT LICENSE
  ```

## Project layout

```
idiot            # main dispatcher; sets IDIOT_ROOT, sources share/common.sh
cmd/             # one file per leaf command; dirs for subcommand groups
                 #   (cmd/doctor: read-only checks of all of the below)
share/           # sourced helper modules (never executed directly)
  common.sh      # universal: IDIOT_BASE (core26), colors, say/die/require/include, help formatters,
                 #   dispatch_subcmd, tool/tool_path/snap_app, helper_path/helper,
                 #   git(), shell_quote, fish_quote, eval_quote,
                 #   require_wrapper, require_shell/asks_help (help never
                 #   needs init), emit_export, emit_unset, stdout_colors,
                 #   snap_component_dirs, snap_component_table
  arch.sh        # uname_to_snap_arch(), snap_arch_to_qemu(), STORE_ARCHES,
                 #   is_store_arch
  assertcache.sh # what idiot has seen of brands' models and signing keys
                 #   and accounts' validation sets (complete/brand|account/,
                 #   for Tab), a store's brand (.brand.<store-id>), and
                 #   assertion fetch's names (assertcache_brand, _key)
  assertion.sh   # assertion new/edit: draft records, prompts, the draft
                 #   sheet (as_sheet), system-user times, write and sign
  clean.sh       # clean_list_*/clean_remove_*, clean_show, clean_confirm
  complete.sh    # idiot __complete: complete_words (help-parsed
                 #   subcommands, options and placeholders, idiot's state;
                 #   never the network)
  creds.sh       # IDIOT_AUTH_DIR, validate_cred_name, ensure_auth_dir,
                 #   require_cred/no_cred, whoami_cache_path, store_helper(_path),
                 #   STORE_PERMISSIONS, map_permission, is_store_permission,
                 #   emit_cred_login/logout, cred_store_path/_id,
                 #   record_cred_store, warn_store_mismatch (+ stores.sh),
                 #   expiry_record_path, record_expiry, read_expiry,
                 #   expiry_phrase/_colour, cred_warn_window,
                 #   cred_expiry_notice, cred_expiry_warn (dispatcher)
  examples.sh    # IDIOT_EXAMPLES_DIR, resolve_example_url
  fzf.sh         # file_preview_cmd, fzf_pick_from_dir
  image.sh       # image_load (an Ubuntu Core image into a work dir of
                 #   small files: partitions, model, seed, first boot,
                 #   state.json), image_offset
  imagedef.sh    # classic image definitions (ubuntu-image classic's YAML,
                 #   read through idiot-helper definition): imagedef_load,
                 #   imagedef_get/_list/_path, imagedef_check (structure,
                 #   named files, the model), imagedef_root_list (what a
                 #   build runs or fetches as root), imagedef_artifacts
                 #   and, for image define: imagedef_boards/_board,
                 #   imagedef_base_series, imagedef_is_scalar,
                 #   imagedef_secrets, imagedef_define_records (options
                 #   and defaults as records for definition write)
  keys.sh        # signing keys: snap keys (keys_local), the store's
                 #   account-key for one (keys_account)
  lp.sh          # IDIOT_LP_USER_FILE, lp_user_value, require_lp_user
  models.sh      # IDIOT_MODELS_DIR, require_models_repo
  modelservice.sh # the active store's Model Service (store models,
                 #   signing-keys): gateway tokens (.gateway.<account-id>),
                 #   ms_login, ms_list
  pkg.sh         # idiot pkg: IDIOT_PKG_DIR/IDIOT_PKG_CACHE, pkg_lock,
                 #   pkg_refresh (gpgv-checked pockets, merged index),
                 #   pkg_resolve, pkg_apply (fetch, stage, patch, move),
                 #   pkg_launchers (env, alternatives, interpreters),
                 #   pkg_series_lists (any series' -updates/-security for
                 #   one arch, in pkg/series/, never merged: inspect snap
                 #   --packages)
  pkg-env        # <package> <VAR> <value>: variables pkg launchers set
                 #   (sources live in IDIOT_PKG_DIR/sources/<id>/: source
                 #   file, keyring.gpg; cmd/pkg/source/ manages them)
  pkg/           # (snap build, in the pkg component as share/pkg:
                 #   PKG_SHARE) release.idx.xz, commands.idx.xz, source:
                 #   the base's series' index (resolute, for core26)
  profiles.sh    # IDIOT_PROFILES_DIR, read_profile (PF_* vars, never
                 #   sourced), profile_problem/_summary/_drift
  snapcache.sh   # completion's snap cache: the store commands record the
                 #   snap names and channels they got (snapcache_add_snaps,
                 #   snapcache_set_channels; best-effort, silent), __complete
                 #   reads them (snapcache_snaps, snapcache_channels)
  sysuser.sh     # assert_headers (any assertion stream's headers),
                 #   sysuser_check (a system-user against a model: image
                 #   build --user), vm_user_check (against an image's model:
                 #   vm boot --user; needs image.sh)
  stores.sh      # IDIOT_STORES_DIR, require_store/no_store,
                 #   validate_store_name, store_id, store_name_for_id,
                 #   store_label, emit_store_use/unset
  vm.sh          # named VM state (IDIOT_VM_DIR/<name>, vm.conf), the boot
                 #   lock and ports
  vm-firmware.sh # vm_firmware (the UEFI images idiot vm boots; also prunes
                 #   the snap's vm component), vm_firmware_secboot/_package,
                 #   vm_qemu_package, vm_find_qemu, vm_find_firmware (the
                 #   lookups idiot vm boots with; never die)
  assertions/    # bundled public account-keys: canonical/root, canonical/models
  examples/      # bundled static example alias files
  imagedefs/     # boards: the gadget and kernel idiot image define
                 #   proposes per architecture (tab-separated data)
  kernels/       # bundled static kernel data files
tools/           # one Cargo workspace (Cargo.toml, Cargo.lock, target/) for
                 #   the helpers below: three binaries, each linking only what
                 #   it needs (no network or credentials in idiot-helper)
tools/idiot-store/ # Rust helper: Snap Store login and whoami (no snapcraft
                 #   needed for `idiot auth`), and the Model Service
                 #   (gateway token exchange, model-service lookups); installed to lib/idiot/libexec/.
                 #   A leaf tool: sh owns the UX, it only talks to the store.
                 #   Credentials never in argv or stdout. A renewed discharge is
                 #   saved back to the credential's file (--file, or the active
                 #   one's: IDIOT_STORE_SAVED, set by creds.sh), atomic, mtime kept.
                 #   Exit 0/1 usage/2 auth/3 store.
tools/idiot-helper/ # Rust helper: what host commands can't do in sh (no
                 #   python3 on the host): snapd-state (inspect image/diff),
                 #   assertion (assertion show), definition (a classic image
                 #   definition's YAML, read, checked and written: image
                 #   check/build/define), uefi-vars (vm vars),
                 #   qmp, port-free, swtpm-shutdown (vm's sockets),
                 #   pkg-* (idiot pkg's index, versions, resolver,
                 #   pkg-contain: nothing lands outside the prefix, sources'
                 #   keys: pkg-dearmor, pkg-ppa), ui (idiot's full-screen
                 #   screens, ratatui on /dev/tty: ui state, ui draft
                 #   (assertion new/edit), ui definition (image define);
                 #   each a leaf like fzf, sh still owns the flow);
                 #   installed to lib/idiot/libexec/. Never handles
                 #   credentials, no network code. src/py.rs reproduces the
                 #   Python behaviour the ported output depends on.
tools/idiot-fetch/ # Rust leaf: one URL to a file, SHA256-checked, for idiot
                 #   pkg (Ubuntu Core has no curl). No credentials.
                 #   Exit 0/1 usage/2 not found/3 network/4 mismatch.
tools/idiot-ui/   # shared terminal UI library (ratatui/crossterm) that
                 #   idiot-store and idiot-helper link; a workspace
                 #   member, not a binary: nothing is installed
tools/version.rs  # the helpers' --version ("<name> <version> tools <id>"),
                 #   included by each with #[path]: the version from the
                 #   install's share/version, the id (tools/ sources) from
                 #   the build (snap/local/tools-id)
skills/using-idiot/ # agent skill for using idiot on Classic and Core
                 #   (keep it in step with command and behaviour changes)
snap/local/      # build-time scripts for the snap: patchelf-host, relink
                 #   (both also shipped in lib/idiot/libexec for idiot pkg),
                 #   pull-tracked,
                 #   component-build (finish a tool component's part),
                 #   wrap/<tool> (setup a bundled tool needs, see component-build),
                 #   check-components <snap> (promised tools are in the indexes,
                 #   binaries are the snap's arch), rust-target <arch> (a cross
                 #   build's Rust triple and GCC)
                 #   elf-lib (sourced: which ELF files are for which machine),
                 #   base-filter (drops what a cross build stages beyond a native one),
                 #   tools-id [<repo>] (the helpers' tools/ identity)
```

## Every cmd/ file follows this structure

```sh
#!/usr/bin/env sh
# cmd/path/to/file - one-line description

. "$(dirname "${0}")/../../share/common.sh"   # adjust depth as needed
include creds.sh                               # source only the modules needed
include fzf.sh

_helper() { ... }   # private helpers above main(), prefixed _

main() {
    case "${1:-}" in
    -h | --help | help)
        help_heading "Usage:" "idiot <cmd> [args]"
        exit 0
        ;;
    esac
    # ...
}
main "$@"
```

`include module.sh` uses `IDIOT_ROOT` (always set by the wrapper before any
cmd file runs). The first `common.sh` source must still use `$(dirname "${0}")`
because `include` itself is not available yet.

## Output discipline

| What | How |
|---|---|
| User messages | `say "text"` → stderr |
| Blank lines | `echo >&2` |
| Errors + exit | `die "message"` |
| Export an env var | `emit_export VAR "${val}"` → eval file (quoted for you) |
| Unset an env var | `emit_unset VARNAME` → eval file (fish-aware) |
| Data the user asked for | plain `printf`/`cat` → stdout |

Commands that change the environment call `require_wrapper` right after
their help handling, before any side effect: it refuses to run under an
outdated wrapper (one without `IDIOT_EVAL_FILE`).

**Never** write `export`/`unset` statements to stdout, and never write
messages there: stdout is for data the command was asked to print
(`auth export`, `version --short`, child tools under `idiot run`), so it
must stay clean for pipes.

## Shell dialect

POSIX `sh` only — no bashisms. Specifically:
- No `[[`, `local`, `$'...'`, process substitution `<(...)`, or `(( ))`
- No `set -e` in commands or modules (handle failures with `|| die`); the
  `idiot` dispatcher alone has `set -e`
- Always double-quote expansions: `"${VAR}"`, not `$VAR`
- Use `${VAR:-}` for optional variables to avoid unbound-variable errors
- Indentation is shfmt's call (`make fmt`): 4 spaces in `share/*.sh`
  (`.editorconfig`), tabs in `idiot` and `cmd/*` (no extension, shfmt's
  default)
- `die` inside `$(…)` only exits the command substitution: write
  `var=$(helper_that_may_die) || exit 1`

## Key helpers (from share/common.sh)

```sh
say "message"                   # printf to stderr
die "message"                   # say error + exit 1
require cmd ["install hint"]    # die unless cmd is on PATH or bundled (host first);
                                #   a bundled identifier-named cmd becomes a function
tool cmd [args]                 # run cmd (host's, else bundled); any name, e.g.
                                #   qemu-system-x86_64, which require can't wrap
tool_path cmd                   # print the path tool would run, or fail
helper_path name                # path of idiot's own Rust binary (idiot-store,
                                #   idiot-helper): libexec, dev build, PATH; or fail
helper name                     # helper_path, or die saying: make install
missing_tool cmd ["hint"]       # die naming the component that has cmd
include module.sh               # source share/<module.sh> via IDIOT_ROOT
shell_quote "${val}"            # POSIX single-quote escape (sh code: require, launchers)
show_controls "${val}"          # a file's or the store's words for a message: control
                                #   characters as text (\x1b), never sent to the terminal
                                #   (the helpers do it to what they print)
eval_quote "${val}"             # quoted for the eval file's shell (fish_quote under
                                #   fish, else shell_quote): emit_export, emit_handoff
init_id                         # this install's integration id (share/init-id from make
                                #   install-sh, else cksum of cmd/init); IDIOT_OWN_INIT_ID
                                #   is the recorded one (empty in a checkout)
init_hint                       # the idiot init command for IDIOT_SHELL
require_wrapper                 # die unless IDIOT_EVAL_FILE is usable
emit_export VARNAME "${val}"    # queue a quoted export in the eval file
emit_unset VARNAME              # queue unset (bash/zsh) or set --erase (fish)
stdout_colors                   # set OUT_* colors for stdout (-t 1, NO_COLOR)
snap_app cmd [args]             # run a bundled tool, else the host's (idiot run)
path_program cmd                # the program file named cmd in PATH (a builtin's too)
snap_app_path cmd               # print the path snap_app would run, or die
emit_handoff word...            # queue a host-side run of idiot <word...>
dispatch_subcmd name dir [args] # exec cmd/<group>/<subcommand>
```

Help formatters (all output to stderr via `say`):
```sh
help_heading "Label:" ["text"]    # bold blue
help_command "name" "desc"        # cyan, 14-char name column
help_option  "--flag" "desc"      # bold, 22-char name column
help_env     "VAR" "desc"         # bold, 22-char name column
```

## State paths

```
IDIOT_DATA_HOME          IDIOT_AUTH_DIR, IDIOT_STORES_DIR, IDIOT_MODELS_DIR,
                         IDIOT_EXAMPLES_DIR, IDIOT_LP_USER_FILE,
                         IDIOT_PROFILES_DIR and pkg/ (idiot pkg's prefix)
                         live here; IDIOT_AUTH_DIR also
                         holds .store.<cred> (the store a credential is for)
                         and .expires.<cred> (its expiry, Unix time),
                         and .gateway.<account-id> (+ .expires: a Model
                         Service token, 0600); IDIOT_STORES_DIR also holds
                         .brand.<store-id> (the store's brand account)
                         source: ~/.local/share/idiot  snap: ~/snap/idiot/common
IDIOT_CACHE_DIR          whoami cache, expiry-warned/<cred> stamps,
                         example mirrors, pkg/ (idiot pkg's indexes, debs),
                         complete/<store id|global>/ (snaps, channels/<snap>:
                         what store commands saw, for Tab completion),
                         complete/brand/<id>/ (models, signing-keys) and
                         complete/account/<id>/validation-sets
                         source: ~/.cache/idiot        snap: ~/snap/idiot/common/cache
~/.local/lib/idiot/      installed cmd/ and share/ (IDIOT_ROOT when installed);
                         share/version (idiot version) and share/tools-id
                         (the helpers' tools/ sources, which doctor compares
                         with each helper's --version)
```

`share/common.sh` sets `IDIOT_DATA_HOME`/`IDIOT_CACHE_DIR`; the per-item
variables follow the pattern:
```sh
IDIOT_AUTH_DIR="${IDIOT_AUTH_DIR:-${IDIOT_DATA_HOME}/auth}"
```

## The `git()` wrapper

`share/common.sh` defines `git()` to wrap `command git` with DIM/RESET on
**stderr**. The colors are explicitly on stderr so `git archive | tar` and
similar pipelines are never corrupted by escape sequences on stdout.

## Style guide

`STYLE.md` in the repo root is the canonical reference for naming, formatting,
color usage, error message phrasing, and everything else not covered here.
