# Tasks

## 1. One workspace

- [x] 1.1 Add `tools/Cargo.toml` (a virtual workspace: the three helpers, `resolver = "2"`, the release profile moved there) and merge the three lockfiles into `tools/Cargo.lock`, keeping their pinned versions. Remove the members' lockfiles and profiles, and ignore `tools/target/`. Verify: `cargo test --workspace` and `cargo clippy --workspace --all-targets` pass from `tools/`, and `cargo tree -p idiot-helper` has no reqwest, rustls or hyper.
- [x] 1.2 Move the Makefile's `check`, `fmt` and `install` to the workspace (one clippy and fmt run, `cargo build --release --locked --workspace`, install from `tools/target/release`). Point `helper_path`'s development path at `tools/target/release/<name>`. Verify with `make check`, and `make install PREFIX=<scratch dir>` giving the three binaries.
- [x] 1.3 Replace the three snap parts with one `helpers` part (`pull-tracked tools`, `rust-path` for the three, patchelf, organize to `lib/idiot/libexec`), and update CLAUDE.md's layout. Run `make check`, then commit `build: one Cargo workspace for idiot's helpers`. The user's `snapcraft pack` checks the part, in group 5.

## 2. The idiot-ui crate

- [x] 2.1 Create `tools/idiot-ui` with `theme`, `ansi`, `widgets` and the terminal layer (`Screen`, `Flow`, `Guard`, `usable`, `fits`, `run_screen`, `frame`, `dispatch`), and the TestBackend helpers behind a `test-util` feature. Switch idiot-helper's `state.rs` and `draft.rs` to `idiot_ui`. Verify that every idiot-helper test passes unchanged and that the explorer and the sheet look the same (`show_screens`, `show_sheet`).
- [x] 2.2 Add `run_card` (an inline viewport whose last frame stays in place, the cursor left below it, the same signal and panic handling) and `card_usable(height)` (tty, not dumb, width ≥ 60, height ≥ card + 4, the cursor position answered), with unit tests for the size rules. Run `make check`, then commit `refactor(ui): the terminal UI layer as the idiot-ui crate`.

## 3. The login card

- [ ] 3.1 In idiot-store, put the login behind a `LoginFlow` trait (the real `Login`, and a fake for tests). Add the card (`src/cmd/login/card.rs`):
  - the rows, the permissions checklist and the expiry parsing;
  - the masked password in `Zeroizing<String>`;
  - `finish` on a thread with the spinner;
  - the one-time password row on `TwoFactorRequired`;
  - three tries on a refusal;
  - the last frame and the result file.

  Add `--name`, `--store-label`, `--choices`, `--result`, `--plain` and `--check-card` to `login`, with the plain prompts as the fallback.
- [ ] 3.2 TestBackend tests against the fake login:
  - the card at 80×24 ("The login card");
  - no password character ever in the buffer;
  - a refusal keeping the email and clearing the password ("Another try");
  - the one-time password row only after the fake asks ("Two-factor in the card");
  - the checklist ("Permissions in the card");
  - `30d` and a past date ("Expiry typed in the card");
  - Escape writing nothing, and the last frame with no password ("Card left in the scrollback", "Cancelled card").

  Run `make check`, then commit `feat(store): the login card`.

## 4. auth add uses it

- [ ] 4.1 In `cmd/auth/add`, run `idiot-store login --check-card`. When it passes, pass `--name`, `--store-label`, `--choices` (from `STORE_PERMISSIONS`) and `--result`, skip the fzf picker, and read the result for the expiry and the message. Otherwise keep today's flow with `--plain`. Verify by logging in on a real terminal, which needs the user's Ubuntu One account: ask the user to do it, and never enter their credentials. Verify `IDIOT_UI=plain` and a 50-column terminal give the plain prompts.
- [ ] 4.2 Update `idiot auth add --help` (the card, `IDIOT_UI=plain`), the README's auth section and `skills/using-idiot`. Run `make check`, then commit `feat(auth): log in with the card`.

## 5. bare-host

- [ ] 5.1 In bare-host, check that `auth add` under `script` (output to a file) draws no card, asks `Email:` on a line, and on end of input saves nothing. Check that `idiot-store login --check-card` fails there. Check that the snap's three helpers run (`--version` or usage) from `lib/idiot/libexec`. Run `make check`, then commit `test(bare-host): the login falls back to plain prompts`.
- [ ] 5.2 Have the user build the snap (`snapcraft pack`, which checks the one `helpers` part) and run `tests/bare-host` (24.04 and 26.04). Check the helpers' sizes in the snap, and fix any failures.
