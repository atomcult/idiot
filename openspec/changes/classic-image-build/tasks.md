# Tasks

## 1. Reading a definition (idiot-helper)

- [x] 1.1 Pick the YAML crate (design decision 2): compare the candidates' licence, last release and the helper's size after linking (`make install`, size of `idiot-helper` before and after); record the choice and the numbers in design.md. Verify `cargo deny`-style licence compatibility with GPL-3.0-or-later by reading the crate's licence field
- [x] 1.2 Add `idiot-helper definition read <file>`: tab-separated lines with dotted paths, control characters escaped; a non-mapping or a mapping without `class`/`rootfs` exits non-zero with "not an image definition". Verify with `cargo test` cases for scalars, lists of mappings, quoted strings, block scalars, anchors and a value holding an escape character
- [x] 1.3 Add `idiot-helper definition check <file>`: the structural rules of "Checking a classic image definition" (required keys, enums, gadget, rootfs one-of, artifact rules), unknown keys and no `artifacts` as warnings; errors and warnings as tagged lines for sh to print. Verify with a `cargo test` case per rule, using whole definitions modelled on `ubuntu-image`'s test ones in `tools/idiot-helper/src/testdata/`
- [x] 1.4 Add the subcommand to the helper's `--help` and to CLAUDE.md's `tools/idiot-helper/` line. Verify `make check` passes
- [x] 1.5 Commit: `feat(helper): read and check classic image definitions`

## 2. `share/imagedef.sh` and `idiot image check`

- [x] 2.1 Create `share/imagedef.sh`: `imagedef_load` (helper output into a work directory), `imagedef_get`/`imagedef_list`, path resolution relative to the definition's directory (`file://` and plain paths). Verify with a new `tests/unit/imagedef.sh` covering a relative and an absolute `model-assertion`
- [x] 2.2 Add the cross-checks: named local files exist; the model is signed, classic and for the definition's architecture; the store warning. Verify each error and warning in `tests/unit/imagedef.sh`
- [x] 2.3 Add `imagedef_root_list` ("The root confirmation": execute paths, git gadget, PPAs, tarball and its checksum, seeds, a non-Ubuntu mirror; "only Ubuntu's own packages" otherwise). Verify the list for a definition with each entry and for one with none
- [x] 2.4 Add `cmd/image/check` (host command, standard structure, help text) and list it in `cmd/image/help`. Verify the spec's six `image check` scenarios in `tests/unit/imagedef.sh`, including empty stdout and the exit codes
- [x] 2.5 Completion: `image check` and its file argument in `share/complete.sh`; update `tests/unit/complete-all.table`. Verify `tests/unit/complete-all.sh` passes
- [x] 2.6 Document `image check` in README.md and `skills/using-idiot/references/commands.md`; add `share/imagedef.sh` to CLAUDE.md's layout. Verify the documented commands run as written against a sample definition
- [x] 2.7 Run `make check` and `make test-sh`; commit: `feat(image): check classic image definitions`

## 3. `idiot image build` with a definition

- [x] 3.1 In `cmd/image/build`, detect the file's kind by content (design decision 1); reword the classic-model refusal; add the "neither" refusal. Verify the two new scenarios of "Building an image from a model" and that every existing check in `tests/bare-host.d/image` still passes with the stub
- [x] 3.2 Add the definition path's refusals: the check's errors, `--snap`/`--channel`/`--validation`/`--user`/`-o`, no `artifacts`, an existing artifact, the 80-character work directory limit, missing `ubuntu-image` or `sudo`. Verify each (the two missing-tool refusals by reading: a PATH without the host's own sudo and ubuntu-image isn't practical in a unit check) in `tests/unit/image-classic.sh` with stub `sudo` and `ubuntu-image` on PATH, asserting neither stub ran
- [x] 3.3 Add `--yes` and the confirmation (list, question, no-terminal refusal). Verify declined, `--yes`, and no terminal without `--yes` in `tests/unit/image-classic.sh`
- [x] 3.4 Add the sudo pre-flight and the build call (design decision 4): only set variables named in `--preserve-env`, `ubuntu-image` by absolute path, `--cred` in a subshell, `sudo -n` without a terminal. Verify with the stub `sudo`: its recorded argv holds no credential, it was asked to keep exactly the two variables, `--cred ci` reaches the stub `ubuntu-image`'s environment, and a failing pre-flight gives the "won't keep the variables" or "needs a terminal" refusal
- [x] 3.5 Verify the Core path never calls `sudo`: build a model with the stub `sudo` on PATH and assert it didn't run
- [x] 3.6 Update `usage()` in `cmd/image/build`, `cmd/image/help`, completion for `--yes`, `cmd/doctor`'s tool table (`image build` needs `sudo` for a definition), README.md and the skill's commands reference. Verify `tests/unit/help.sh`, `doctor-tools.sh` and `complete-all.sh` pass
- [x] 3.7 Run `make check` and `make test-sh`; commit: `feat(image): build a classic image from a definition`

## 4. After the build

- [x] 4.1 Add the mount check (design decision 5): mount points at or below the work directory from a mountinfo file, with its octal escapes decoded, on resolved paths. Verify in `tests/unit/image-classic.sh` with fake mountinfo files: none, one below, one with a space in its path, one that only shares a prefix (`<tmp>-other`)
- [ ] 4.2 Add the guarded removal: refuse unless the path is absolute, has the `.idiot-image.` prefix and is a directory the user owns; `rm -rf --one-file-system` through sudo; `sudo -n` without a terminal, naming what was left. Verify `rm --one-file-system` exists on this machine and in a `local:` core26 container, and verify the refusals and the "left behind" message with the stubs. *(Done except the core26 container: GNU rm 9.4 here has it; the container check wasn't run — a safety check stopped the agent's command, so it is Lauren's to run)*
- [x] 4.3 Hand the artifacts back: `chown -h` to the user's uid and gid for each named artifact that is a regular file, then move into the current directory; a named artifact that wasn't written is an error; unnamed files stay in the work directory. Verify with the stub `sudo` that chown was called only for the named files, and that a missing artifact fails with nothing moved
- [x] 4.4 Wire the traps so success, failure and INT/TERM/HUP all reach the mount check and removal once. Verify the "ubuntu-image fails", "Interrupted" and "A mount left behind" scenarios with the stubs (the stub `ubuntu-image` sleeps and is signalled)
- [x] 4.5 Add the stub-based checks to `tests/bare-host.d/image` so the snap's host side is covered. Verify `make bare-host` passes (rerun owed if the snap isn't rebuilt in this session) *(make bare-host at 8d39590: 833 passed, 0 failed)*
- [x] 4.6 Run `make check` and `make test-sh`; commit (with group 3, as one commit: the build can't be left with root-owned leftovers between the two): `feat(image): build a classic image from a definition`

## 5. Integration

- [x] 5.1 Reword the Purpose of `openspec/specs/image-building/spec.md` to cover classic images, and run `openspec validate --all`
- [ ] 5.2 A real build, run by Lauren (needs sudo and the network): a minimal amd64 definition with a `prebuilt` or `git` gadget and one `img` artifact, built with `idiot image build`. Verify the image is written and owned by Lauren, no temporary directory is left, and `ps` during the build shows no credential in any argv
- [ ] 5.3 From the same build, answer design.md's open questions (store variables honoured for `extra-snaps`; an arm64 definition on amd64) and record the answers there; adjust the brand-store warning's wording if the variables aren't used
- [ ] 5.4 Commit: `docs(openspec): classic-image-build findings`
