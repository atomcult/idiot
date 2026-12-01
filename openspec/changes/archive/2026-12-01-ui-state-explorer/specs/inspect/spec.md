## MODIFIED Requirements

### Requirement: Exploring snapd's state
On a terminal, `idiot inspect state` SHALL open the state in idiot's
full-screen terminal UI: an explorer whose top line names the source and
how many values were redacted, with one tab per view. Each view lists its
items with a detail pane beside the list for the highlighted item, or
below it when the terminal is narrower than 100 columns. The views are:
- Snaps: each snap's name, current revision, tracked channel and type.
  The detail shows whether it is active, its flags (classic, devmode,
  jailmode), every revision in its sequence with the current one marked,
  and the snap's state.
- Connections: each connection's plug and slot as `snap:name`, its
  interface, and whether it was made automatically, by the gadget, by
  hotplug or is undesired. The detail shows the connection's state.
- Changes: each change's id, status, time (ready, else spawn) and summary,
  in id order. The detail shows its tasks with their status and the
  `ERROR` lines of their logs. Enter SHALL open the change's tasks.
- Tasks of a change: each task's id, status, kind and summary. The detail
  shows its spawn and ready times, the tasks it waits for, the names of
  its data members and its whole log, with `ERROR` lines highlighted.
- Tree: the state as a JSON tree that folds. Objects and arrays are
  folded until opened with Enter or Right, and closed with Left. Each row
  shows its key or `[n]` index and, for a scalar, its value; the detail
  shows the value under the row as indented JSON.

The bottom line SHALL show the path taken as a breadcrumb trail (for
example `Changes › 7 › tasks › 23`).

The explorer SHALL open on the Snaps view, or the one given with `--view
snaps|connections|changes|tree`. Enter on a snap, connection or task
SHALL open the Tree at that item, unfolded to it.

Going back (Backspace or Escape) SHALL return to the view, row and filter
the user came from. Going back from a top-level view, or `q` anywhere,
SHALL exit zero, print nothing on stdout and leave nothing behind.

`/` SHALL filter the current view as the user types, matching anywhere in
a row's text (in the Tree, a row's dotted path), and Escape SHALL clear
the filter before it goes back.

A view with nothing in it SHALL show `(none)` and stay open. Every view
and detail SHALL show only the redacted state.

#### Scenario: Kept revisions
- **WHEN** the snap `pc-kernel` has revisions 1801, 1855 and 1900 in its sequence with 1900 current, and the user highlights it in the Snaps view
- **THEN** the detail pane lists the three revisions with 1900 marked current

#### Scenario: A failed change
- **WHEN** change 7 is in the Error state because a task's hook failed, and the user presses Enter on it in the Changes view
- **THEN** the tasks of change 7 are listed, and highlighting the failed one shows its log with the `ERROR` line highlighted

#### Scenario: Back from tasks
- **WHEN** the user is in the tasks of change 7 and presses Escape
- **THEN** the Changes view is shown again with change 7 highlighted, and a second Escape exits zero

#### Scenario: Back to where you were
- **WHEN** the user filters the Changes view to `refresh`, highlights the third row, opens its tasks and presses Backspace
- **THEN** the Changes view is shown with the `refresh` filter and the third row highlighted, and pressing Escape twice more clears the filter and then exits zero

#### Scenario: Tree at a snap
- **WHEN** the user presses Enter on `pc` in the Snaps view
- **THEN** the Tree opens unfolded to `data.snaps.pc` with that row highlighted, and the breadcrumb reads `Snaps › pc › tree`

#### Scenario: Raw tree
- **WHEN** the user switches to the Tree and types `/snaps.pc.sequence`
- **THEN** only the rows whose paths contain `snaps.pc.sequence` are shown, with their parents, and each shows its value in the detail pane

#### Scenario: A preseeded image
- **WHEN** the state holds snaps but no changes and the user switches to the Changes tab
- **THEN** the view shows `(none)` and the explorer stays open

#### Scenario: No terminal
- **WHEN** the user runs `idiot inspect state st.json | cat` without `--json` or `-o`
- **THEN** the command fails saying to pass `--json` or `-o <file>`, before reading the source
