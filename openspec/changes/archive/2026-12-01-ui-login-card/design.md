# Design

## Context

- **Three crates, three builds.** `tools/idiot-store`, `tools/idiot-helper`
  and `tools/idiot-fetch` each have their own `Cargo.toml`, `Cargo.lock`,
  release profile (strip, LTO, `panic = "abort"`) and `target/`.
  - The Makefile loops over them for clippy, fmt and `build --release
    --locked`, and installs from `tools/<h>/target/release`.
  - The snap has a part per crate: the rust plugin, Rust 1.91.1,
    `pull-tracked tools/<h>` as the pull, and patchelf for core26.
  - `helper_path` looks in libexec, then `tools/<name>/target/release`,
    then PATH.
- **The UI layer** is `tools/idiot-helper/src/ui/{mod,theme,ansi,widgets}.rs`
  with `Screen`, `Flow`, `Guard`, `run_screen` and the TestBackend helpers.
  `state.rs` and `draft.rs` are idiot-helper's screens on top of it.
- **The login** (`idiot-store login`, `src/cmd/login.rs`) asks for the
  email on `/dev/tty` and the password with rpassword. Then
  `Login::start(&restrictions)` gets the store's root macaroon, and
  `login.finish(email, password, otp)` discharges it with Ubuntu One,
  returning `StoreError::TwoFactorRequired` when a one-time password is
  needed. `finish` takes `&self`, so it can be called again on the same
  `Login`. The credential is written to `--output` (O_EXCL, 0600).
- **`cmd/auth/add`** validates everything first:
  - the name;
  - the permissions (`STORE_PERMISSIONS`, `is_store_permission`), picked
    with fzf when `--permissions` has no value;
  - the expiry, through `date -d`.

  It then runs `idiot-store login`, moves the file into place, records the
  store pairing and the expiry, and says what it added.

## Goals / Non-Goals

**Goals:**
- One look, from one source, for every interactive part of idiot, without
  moving the credential boundary.
- A login that can be fixed in place: a wrong password costs a retype, not
  a rerun.
- The same command, flags and results as today. The card is how it asks,
  not what it does.

**Non-Goals:**
- Merging any of the binaries.
- A card for other commands. `auth import` and `store use` keep their
  pickers.
- Passkeys, a browser login, or anything Ubuntu One's API doesn't offer
  `idiot-store` today.

## Decisions

### One workspace, three binaries
`tools/Cargo.toml` is a virtual workspace:
- `members = ["idiot-ui", "idiot-store", "idiot-helper", "idiot-fetch"]`
  and `resolver = "2"`;
- the release profile moves there, unchanged.

The three lockfiles merge into `tools/Cargo.lock`, so a dependency they
share resolves once. The versions they pin today are kept, so the merge
changes as few versions as it can. `cargo tree -p idiot-helper` must still
show no reqwest, rustls or hyper: the workspace shares the lockfile, not
the dependencies.

The Makefile runs clippy and fmt once on the workspace (`--workspace
--all-targets`), builds with `cargo build --release --locked --workspace`,
and installs the three binaries from `tools/target/release`.
`helper_path`'s development path becomes `tools/target/release/<name>`.

Alternative: path dependencies on `idiot-ui` from the separate crates.
That keeps three lockfiles to keep in step, and three snap parts each
pulling the whole of `tools/`.

### One snap part
The three parts become one `helpers` part:
- the rust plugin, `rust-channel: "1.91.1"`;
- `pull-tracked tools` as the pull;
- `rust-path: [idiot-store, idiot-helper, idiot-fetch]`;
- `enable-patchelf`, and `organize` moving each `bin/<h>` to
  `lib/idiot/libexec/<h>`.

One build compiles the shared dependencies once. If the plugin's
`rust-path` list doesn't build workspace members as expected, the
fallback is three parts with the same `source` and one `rust-path` each,
which still shares the lockfile.

### `idiot-ui` is the layer, not the screens
These move to `tools/idiot-ui/src/` as they are:
- `theme`, `ansi`, `widgets`;
- the terminal handling in `lib.rs`: `Screen`, `Flow`, `Guard`, `usable`,
  `fits`, `run_screen`, `frame`, `dispatch`.

The TestBackend helpers go behind a `test-util` feature, which the members
enable in `[dev-dependencies]`. idiot-helper keeps `state.rs`, `draft.rs`
and its `ui` command (`ui::run`), now importing `idiot_ui::…`. Its tests
must pass unchanged.

The crate gains what a card needs:
- `run_card<C: Card>(card, height)`: like `run_screen`, but with
  `Viewport::Inline(height)`. It leaves the last frame in place and moves
  the cursor below it.
- `card_usable(height)`: the inline checks (see below).

### The card, and where it runs
The card is idiot-store's (`src/cmd/login/card.rs`). It is the only
binary that may hold the password, and the card has to hold it while the
user types and while Ubuntu One answers.

`idiot-store login` gains:
- `--name <n>`, `--store-label <l>`;
- `--choices <file>`: the permissions to offer, `name\tdescription`;
- `--result <file>`;
- `--plain`.

It uses the card unless any of these holds:
- `--plain` is given;
- `IDIOT_UI` is `plain`;
- `card_usable` fails.

Otherwise it asks as it does now. sh doesn't decide this, because only the
program drawing the card can ask the terminal where the cursor is.

`card_usable` fails when any of these holds:
- `/dev/tty` can't be opened;
- `TERM=dumb`;
- the terminal is narrower than 60 columns or shorter than the card plus
  4 lines;
- `crossterm::cursor::position()` gets no answer. crossterm waits up to
  2 s for one, and the inline viewport needs it. Under `script` writing to
  a file, nothing answers.

### The card's rows and keys
The card is 14 lines, in this order:
- Store (read-only, the label sh gives);
- Permissions (the chosen ones, joined; Enter opens a checklist in the
  card, Space ticks, Enter closes);
- Snaps, Channels (comma lists, edited in place; empty means any);
- Expires (`<N>d`, `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM[:SS]` with `Z` or an
  offset, shown as the date it means; a past or unreadable one is marked
  and blocks logging in);
- a rule;
- Email, Password (dots);
- One-time password (only after `TwoFactorRequired`);
- a status line: hints, the spinner, or the refusal.

Keys:
- ↑↓ or Tab move, and Enter on the password (or the one-time password)
  logs in;
- Esc cancels, writing nothing (exit 1);
- Ctrl-C, or a signal, exits 130/143/129.

The flow on Enter:
1. `Login::start`, once (after the first Enter, then kept).
2. `finish(email, password, None)`, on a thread, while the spinner turns.
3. On `TwoFactorRequired`, the one-time password row appears and has the
   focus. Enter calls `finish(…, Some(otp))`.
4. On a refusal (`StoreError` saying the email, password or one-time
   password was rejected), the store's message goes on the status line.
   The password (or the one-time password) is cleared and focused, and
   the email is kept. After three refusals the card ends with the message
   and exit 2, as today's failed login.
5. Any other store error ends the card with it (exit 3), as today.
6. On success the credential is written as today, the card draws its last
   frame (password row: `not kept`, status: `✓ logged in as <email>`), and
   the result file is written.

The login itself goes behind a small trait, `LoginFlow { start, finish }`,
so that the TestBackend tests can drive the card against a fake one with
no network.

### What comes back to sh
The card can change the permissions, snaps, channels and expiry. sh needs
the expiry for `record_expiry` and for its message. `--result <file>`
(0600, in the private auth directory, beside the new credential) gets one
line each:
```
expires=<RFC 3339>
permissions=<list>
snaps=<list>
channels=<list>
```
No secret is ever in it.

`cmd/auth/add`:
- passes `--choices` from `STORE_PERMISSIONS`, `--name`, `--store-label`
  (`store_label`, or "any store" with `--any`) and the values as today;
- reads the result back for the expiry and the message;
- no longer opens fzf for `--permissions` with no value when the card
  will be used: it passes the defaults with an empty list (the card's
  checklist opens first);
- with `IDIOT_UI=plain`, or when idiot-store reports that the card isn't
  usable, keeps the fzf picker.

To know that before running the login, sh runs `idiot-store login
--check-card`. That exits 0 when the card is usable, like idiot-helper's
`ui check-size`.

### Secrets
- **In memory:** the email is not secret: it is echoed today, and it stays
  in the scrollback. The password and the one-time password live in
  `zeroize::Zeroizing<String>`. The card draws `•` for each character and
  never their text, and they are zeroed when cleared after a refusal and
  when the card ends.
- **In the frame:** the frame left in the scrollback has no password row
  text.
- **Elsewhere:** nothing goes to stdout, stderr (beyond the store's
  messages, as today), the result file or a log. The credential is written
  only to `--output`, as today. These keep the credentials rule: never
  printed, eval'd, logged or written world-readable.

## Risks / Trade-offs

- **The lockfile merge can move versions.** → The merge keeps each
  crate's pinned versions. Then `cargo tree -d` shows what is now shared,
  and every member's tests and clippy run, before anything else changes.
- **The cursor-position query on odd terminals** (a serial console, tmux
  over ssh). → A terminal that doesn't answer gets the plain prompts, never
  a broken card. The wait is crossterm's (about 2 s), once per login.
- **One snap part rebuilds all three binaries** when one changes. → They
  share most of their dependencies, so a full build is about as fast as
  the three were.
- **idiot-store grows** by the TUI stack (about 0.3 MB). → It runs only
  for `auth add`, `auth status` and the store commands; the size is the
  cost of the look.

## Migration Plan

Nothing stored changes, and the credential files are the same. Building
from source now needs `tools/Cargo.toml` (`make install` does it). To roll
back, revert the commits. The member crates' old lockfiles come back with
them.
