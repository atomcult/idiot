# Design

## Context

- `idiot assertion sign` (`cmd/assertion/sign`) already does the whole
  job: it checks the draft, picks a key, checks the key's account in the
  store, runs `snap sign` and reports the signature.
- `idiot assertion new` and `idiot assertion edit` both end with
  `as_write`.
- The draft sheet is a leaf: it writes a result file (`password=…`,
  `cred=…`) and the shell does the rest. The password is already asked
  for this way, after the sheet closes.
- All three commands are host commands.

## Goals / Non-Goals

**Goals:**
- One signing path: the writer runs `cmd/assertion/sign`, so the key
  checks, warnings and next-step hints stay in one place.

**Non-Goals:**
- Choosing the key inside the sheet. That needs a key list and a
  background store lookup, so it is left for later.
- Publishing (`assertion push`) from the sheet.
- Signing in plain mode with a question ("Sign it now?"). `--sign`
  covers it.

## Decisions

### 1. The writer runs `cmd/assertion/sign` after `as_write`

After the draft is written, `new` and `edit` run `"${IDIOT_ROOT}/cmd/
assertion/sign" <draft> [-k k] [--chain] [--force]`. Its exit status is
what they return, and when it fails they add the retry hint.

- **Why not source its logic:** `sign` is a whole command with its own
  `work` directory and traps. Running it keeps it standalone.
- **Rejected: a shared `as_sign` function** that both call. It is the
  same code moved, with more risk to `sign`.

### 2. The sheet records `sign=1`

`s` runs the same checks as `w` (`blocking()`), then quits like `w` with
`self.sign = true`. `result()` adds `sign=1`. `as_sheet` reads it into
`as_sign=1`, as it reads `password=`. A store problem that reopens the
sheet keeps the choice, because `as_sign` is a shell variable.

### 3. The chain default

`new` and `edit` compute `chain` from the type:
- a system-user gets `--chain` unless `--no-chain` is given;
- any other type gets `--chain` only when it is given.

`sign` itself keeps its plain default (no chain), so its behaviour
doesn't change.

### 4. Replacing from edit: `sign --force`

`edit` passes `--force` to `sign`, and `sign` says `Replaced <file>`
instead of `Wrote`. `new` never passes it: `new` never overwrites, as
before. The check that the output doesn't already exist happens before
`snap sign` runs, so a refusal costs no passphrase.

### 5. Up-front refusals

These are checked before any work, after option parsing:
- `--sign` with `-o -`;
- `-k`, `--chain` or `--no-chain` without `--sign` and without a
  terminal (they would have no effect);
- `--sign` on a confdb-control.

On a terminal, `-k`, `--chain` and `--no-chain` without `--sign` are
kept for `s`.

## Risks / Trade-offs

- **`s` sits next to `w`, so a slip signs when you only meant to
  write.** The passphrase prompt is the safety net: Ctrl-C there leaves
  only the draft, with the retry hint.
- **The draft is written before signing, so a failed sign still leaves a
  file.** That is wanted, because you can fix and retry. The message says
  so.
- **`--force` on `sign` can replace a signed file the user meant to
  keep.** It is opt-in, and `edit` passes it only when `s` was asked for.
  The replaced file is named on stderr.
