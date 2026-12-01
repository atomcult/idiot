# Proposal

## Why

`idiot auth add` is the first thing anyone does with idiot, and it is the
plainest part:
- an fzf picker for permissions;
- then three bare prompts from idiot-store (`Email:`, `Password:`,
  `One-time password:`);
- a wrong password ends the command, and the user starts again.

The draft sheet and the state explorer set the look for idiot's
interactive parts, but the login can't use their code. That code lives in
idiot-helper, and the login has to stay in idiot-store, the only binary
that handles credentials. The three Rust helpers are also three separate
crates with three lockfiles, built by three snap parts, so anything they
share has to be copied.

## What Changes

- **One Cargo workspace for the helpers.** `tools/Cargo.toml` makes
  idiot-store, idiot-helper and idiot-fetch members of one workspace, with
  one `Cargo.lock` and one `target/`. The Makefile and the snap build them
  together, as one snap part.

  They stay three binaries, and each links only what it needs:
  - idiot-helper still has no network code and never sees a credential;
  - idiot-fetch still handles no credentials.
- **A shared `idiot-ui` crate.** The terminal UI layer moves out of
  idiot-helper into `tools/idiot-ui`: the theme, the SGR conversion, the
  widgets, the terminal guard and the screen loop. idiot-helper's screens
  (the explorer, the draft sheet) use it unchanged, and idiot-store uses it
  for the login.
- **The login card.** On a terminal, `idiot auth add` draws an inline card
  where the user is, rather than a full screen. It shows:
  - the credential's name and store;
  - its permissions (a checklist), snaps, channels and expiry, each
    editable before logging in;
  - the email, and the password masked with dots;
  - the one-time password, only once the account asks for it.

  How it behaves:
  - a spinner shows while Ubuntu One answers;
  - a refused password or one-time password is said in the card, with the
    email kept and the password cleared, so the user tries again without
    starting over (three tries);
  - on success the card's last frame stays in the scrollback, with the
    password gone from it.
- **Plain prompts stay**, exactly as today, when any of these holds:
  - `IDIOT_UI=plain`;
  - a terminal narrower than 60 columns, or `dumb`;
  - a terminal that can't say where its cursor is (as under `script`).
- Nothing changes on stdout or in the eval file. The card draws on
  `/dev/tty`, and the credential is still written only to its new private
  file.
- New runtime dependencies: none on the host. idiot-store gains ratatui and
  crossterm (through `idiot-ui`) and `zeroize`, all built into the binary.
  It grows by about 0.3 MB.

## Capabilities

### New Capabilities

None.

### Modified Capabilities
- `auth`: "Creating a credential" describes the card on a terminal, the
  retries, and plain prompts otherwise.
- `terminal-ui`: a new "Inline cards" requirement covers how a card draws,
  stays in the scrollback, and falls back to plain prompts.

## Impact

- **tools/:**
  - a workspace `Cargo.toml` and `Cargo.lock`;
  - `tools/idiot-ui` (new; the `ui` modules move there from idiot-helper);
  - `tools/idiot-store/src/cmd/login.rs` gains the card;
  - the member crates' `Cargo.lock` files and release profiles go to the
    workspace root.
- **Makefile:** `check`, `fmt` and `install` work on the workspace. The
  binaries come from `tools/target/release`.
- **share/common.sh:** `helper_path`'s development build path becomes
  `tools/target/release/<name>`.
- **snap/snapcraft.yaml:** the three helper parts become one `helpers` part
  building the three binaries from the workspace.
- **cmd/auth/add:** passes the card what it needs: the name, the store's
  label, the permissions to offer, and the values given. It reads back what
  the user settled on (the expiry and permissions, never a secret) and
  keeps the fzf picker for plain mode.
- **Docs:** README, CLAUDE.md (the layout), `skills/using-idiot`.
- **Tests:**
  - TestBackend tests of the card, against a fake login: the password
    never drawn, a retry keeping the email, the one-time password only
    when asked, the expiry and permission edits;
  - bare-host checks that the binaries come from one build and that, under
    `script`, `auth add` falls back to the plain prompts.
