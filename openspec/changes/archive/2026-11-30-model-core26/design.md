# Design

## Context

The `base` header defaults to the literal `core24` (`share/assertion.sh`).
`as_essentials` derives the gadget and kernel track from the base's number
(`core24` gives `24/stable`) and proposes `pc`/`pc-kernel` or
`pi`/`pi-kernel` by architecture, without asking the store. `as_lookup`
fetches each snap's channel map into `${work}/info.<snap>`, and
`as_channel_field` and `as_channels` read it. `as_not_released` already
names the channels that have a revision.

The store on 2026-11-30:

| snap | `26` track | `24` track | armhf's highest track |
|---|---|---|---|
| pc | amd64 | amd64 | — |
| pc-kernel | amd64, arm64 | amd64, arm64 | — |
| pi | arm64 | arm64, armhf | 24 |
| pi-kernel | arm64 (also `26-rt`) | arm64 | 22 |

core26 itself is published for amd64, arm64, armhf, ppc64el, riscv64 and
s390x.

## Goals / Non-Goals

**Goals:**
- A new model defaults to the current Ubuntu Core.
- The writer never proposes an essential snap that can't be installed for
  the model's architecture.

**Non-Goals:**
- Picking a different base per architecture (for example core22 for
  armhf). The base stays the user's call; the writer only stops proposing
  what doesn't exist.
- Proposing `pi-kernel`'s `26-rt` or other special tracks.

## Decisions

**A default, not a choice table.** The `base` header's default becomes
`core26`. Templates, `--set base=` and edited drafts keep theirs, so
nothing changes for an existing draft.

**The essentials check uses the lookup the writer already makes.**
- For each proposed gadget or kernel, `as_model_snaps` calls `as_lookup`
  first. It's cached per snap in `${work}`, and `as_model_snap` needs it
  anyway.
- If `as_channel_field <snap> <channel> 2` is empty for the architecture,
  the proposal is dropped: the writer says on stderr "`<snap>` has no
  `<arch>` revision in `<channel>`" and asks with no default.
- Without a terminal, it fails through `as_not_released`, which names the
  channels that do have one.
- A dangerous model whose snap the store doesn't show at all (exit 4) keeps
  today's behaviour.

## Risks / Trade-offs

- [The store is unreachable] → `as_lookup` already fails the writer then;
  the proposal check adds no new failure.
- [Canonical publishes pi-kernel for armhf in 26 later] → The check finds it
  and the proposal comes back, with nothing to change.
