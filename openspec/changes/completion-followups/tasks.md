## 1. Fixed values, comma lists, and nothing instead of files

- [ ] 1.1 In `share/complete.sh`, pass the word being completed to `complete_values` as `$4` (both calls in `complete_words`), and update its header comment. Verify: `make check`; `idiot __complete store check ce-dummy --channel ''` gives the same answer as before.
- [ ] 1.2 Add the fixed values to `complete_values`:
  - `store members:--role`: `admin review view access`;
  - `store browse:--confinement`: `strict classic devmode`;
  - `store browse:--type`: `app base gadget kernel snapd os`;
  - `kernel:--series`: the first column of `share/kernels/series`;
  - `kernel:--flavour` and `kernel:#2`: the same from `share/kernels/flavours`, skipping `#` lines;
  - `inspect state:--name`: the VMs, the same as `vm*:--name`.

  Take `--confinement` and `--type` out of the "nothing" list. Verify: from a source checkout with `IDIOT_DATA_HOME` and `IDIOT_CACHE_DIR` set to a temp dir, `./idiot __complete store members --role ''` gives the four roles, and `./idiot __complete kernel noble ra` gives `raspi`.
- [ ] 1.3 Add a comma-list helper (`_cp_list <word> <items…>`). It prints `<prefix><item>` for each item not already in the prefix, where the prefix is the word up to and including its last comma. Use it for:
  - `auth add:--permissions`: `STORE_PERMISSIONS`' first column, via `include creds.sh`;
  - `profile save:--fields`: `PROFILE_FIELDS`, via `include profiles.sh`;
  - `prompt:--format`: `store arch cred lp profile`, as `FIELDS` in `cmd/prompt`;
  - `store browse:--arch`: `STORE_ARCHES`.

  Take `--permissions` and `--fields` out of the "nothing" list. Verify: `./idiot __complete auth add ci --permissions package_p` gives `package_push`, and `./idiot __complete profile save w --fields auth,` gives `auth,arch auth,lp auth,store`.
- [ ] 1.4 Add these to the "nothing" list, so they no longer offer files: `store browse:--name`, `--search`, `--separator`, `--tag`, `--subdir`, `--from-store` and `--ssh-port`. Verify: each gives empty stdout from `./idiot __complete`, and `./idiot __complete assertion new model -o ''` still gives `:files`.
- [ ] 1.5 Extend `tests/bare-host.d/complete` with `cpl` checks:
  - `store members --role ''`;
  - `store browse --confinement ''`;
  - `kernel noble ra`;
  - `inspect state --name ''`, with a fake VM dir (`vm.conf`) made and removed like the credential;
  - `auth add ci --permissions package_p`;
  - `profile save w --fields auth,`;
  - `prompt --format store,c`;
  - `store browse --name ''` (empty);
  - `assertion new model -o ''` (`:files`).

  Add checks that each copied list matches its command:
  - `prompt --format`'s fields against the Fields rows of `idiot prompt --help`;
  - the roles against `idiot store members --role x`'s error text;
  - the confinements against `idiot store browse --confinement x`'s error.

  Update the file's header comment. Verify: bare-host in a `local:` container, or ask the user.
- [ ] 1.6 Update the README's completion paragraph (roles, permissions and other fixed lists) and the `idiot init` row in `skills/using-idiot/references/commands.md`. Verify: grep both for `--permissions`.
- [ ] 1.7 Replace the placeholder Purpose of `openspec/specs/shell-completion/spec.md` with one sentence on what completion is for. Verify: `openspec validate shell-completion --type spec --strict` no longer warns about the Purpose.
- [ ] 1.8 Run `make check` until it passes, then commit: `feat(complete): complete fixed values and comma-separated lists`.

## 2. Components

- [ ] 2.1 In `share/snapcache.sh`, add these, and document `components/<snap>` in the header:
  - `snapcache_set_components <snap>`: replaces `components/<snap>` with the valid names on stdin (`_snapcache_names`, `sort -u`), or removes the file when there are none. It does nothing for an invalid snap name or an unusable store key, and is best-effort and silent like the other writers.
  - `snapcache_components <snap>`.

  Verify: `make check`, and 2.4's checks.
- [ ] 2.2 Record components:
  - `cmd/store/channels`: `$5` of its `component` lines, after the channels.
  - `cmd/store/browse`: `$6` of each non-hidden `map.<snap>`'s `component` lines, in `_fetch_maps` beside `snapcache_set_channels`.
  - `cmd/store/check`: the `components` line of the probe, when a component was given and the snap is visible (`-` means none). Split on commas.

  Every call ends `|| :`. Verify: `make check`. On a host with the store reachable, `idiot store channels <public snap with components>` then `cat` of its `components/<snap>` in the cache lists the names `--components --tsv` shows.
- [ ] 2.3 In `share/complete.sh`:
  - `store check:#1` with a `+` in `$4`: print `<snap>+<component>` for each recorded component of the part before the `+`.
  - `store check:#2`: the components recorded for `${3%%+*}`, nothing when `$3` has a `+`.

  Neither falls back to files. Verify: with a seeded cache, `./idiot __complete store check ce-kernel+w` gives `ce-kernel+wifi-modules`, and `./idiot __complete store check ce-dummy ''` is empty.
- [ ] 2.4 In `tests/bare-host.d/complete`'s snap-cache section, seed with `sc`:
  - `printf 'wifi-modules\ngpu-modules\nBad_Name\n' | sc bhcomplete 'snapcache_set_components ce-kernel'`;
  - then check `store check ce-kernel+w`, `store check ce-kernel ''` and `store check ce-dummy ''` (empty);
  - check that an empty `snapcache_set_components ce-kernel` removes the file, and that the file is mode 600.

  Verify: bare-host in a `local:` container, or ask the user.
- [ ] 2.5 Add a host-to-confined check to `tests/bare-host.d/complete`, guarded like `tests/bare-host.d/store`'s search check (`getent hosts api.snapcraft.io`, else `ok … skipped`):
  - With `UBUNTU_STORE_ID` and `UBUNTU_STORE_AUTH` unset, run the host-side `idiot store channels hello` (anonymous: `query_cred`'s failure is ignored, and `info` needs no credential).
  - Check that the confined `__complete store check hell` includes `hello`, and that `store check hello --channel l` includes `latest/stable`.
  - If a public snap with components is known when this is written (check with `idiot store channels <snap> --components --tsv`), also run `store channels` on it and compare `__complete store check <snap> ''` with the components that TSV lists.

  Leave the global cache's other entries alone. Verify: bare-host in a `local:` container, or ask the user.
- [ ] 2.6 Mention component completion in the README's completion paragraph and the `idiot init` row in `skills/using-idiot/references/commands.md`. Verify: grep for `+<component>` or "components".
- [ ] 2.7 Run `make check` until it passes, then commit: `feat(complete): complete a snap's components in store check`.

## 3. Snap cache eviction

- [ ] 3.1 In `snapcache_add_snaps`:
  - write the new names first, in the order given, then the old file;
  - keep the first copy of each (`awk '!s[$0]++'`), then `head -n "${SNAPCACHE_MAX}"`, with no `sort`;
  - remove `channels/<name>` and `components/<name>` for each old name not kept.

  Update the header comment (most recent first; readers must not rely on the order). Verify: `make check`, and 3.2.
- [ ] 3.2 In `tests/bare-host.d/complete`'s snap-cache section, with a test store and `sc`:
  - record names `bh-0001` … `bh-5000` in one call, and give `bh-5000` channels;
  - record `zz-new`, and check that it is in the list, that `bh-5000` and its `channels/bh-5000` are gone, and that the list holds 5000 lines;
  - record `bh-4999` again, then `zz-newer`, and check that `bh-4999` is kept and `bh-4998` is dropped;
  - check that `__complete store check zz` gives `zz-new zz-newer`, sorted.

  Remove the test store afterwards. Verify: bare-host in a `local:` container, or ask the user.
- [ ] 3.3 Run `make check` until it passes, then commit: `fix(complete): keep the most recently seen snaps in the snap cache`.
