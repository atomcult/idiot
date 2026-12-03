# Proposal

## Why

`idiot pkg` moves a package's files into its prefix (`IDIOT_PKG_DIR/root`)
and later deletes the ones no package owns, trusting the package's file list.
The security audit found two ways a package can steer that outside the
prefix, as the user, with no prompt:

- **Symlinked directories.** A package can ship a directory symlink, such as
  `usr/lib/x -> /home/user`. It's left absolute when its target isn't in the
  tree, and a relative one can climb out with `..`. A file the same package
  (or a later one) ships under that directory is moved through the link on
  install, and deleted through it on remove or upgrade.
- **Newlines in file names.** The file list is one path per line, so a file
  named `a⏎../../x` turns into the entry `../../x`.

Packages from the Ubuntu archive are signature-checked and don't do this. A
PPA the user added, or a local `.deb`, can, and so can a package that is
simply odd. A package manager has to hold the line itself. The audit also
moved VM port forwards to 127.0.0.1 and turned off agent/X11 forwarding in
idiot's ssh to a VM (da2dfe3), and the vm spec doesn't say so yet.

## What Changes

- **Install refuses a package that would reach outside the prefix.** Before
  the commit point (nothing moved, nothing installed), every staged file's
  directory is checked against the tree as it will be: the staged packages'
  entries over what `root/` already has. A directory that resolves outside
  `root/` (an absolute symlink, or a relative one that climbs out) fails the
  install, naming the package and the path.
- **Install refuses a package with a newline in a file name.** It also
  refuses an index entry whose package name isn't a Debian package name, or
  whose `.deb` file name is unsafe. All three are refused before anything is
  moved.
- **Removal never deletes through a link that leaves the prefix.** When
  removing, upgrading or replacing files, a file whose directory resolves
  outside `root/` is not deleted. idiot says which files it left, and the
  change still completes.
- **vm spec:** VM port forwards (ssh and `--port`) listen on 127.0.0.1 only.
  idiot's ssh and scp to a VM never forward the agent or X11. These describe
  da2dfe3's behaviour; no code changes for them.

Nothing changes on stdout or in the eval file. No new runtime dependency:
the checks run in idiot-helper, which is already in the snap.

## Capabilities

### New Capabilities

### Modified Capabilities
- `pkg`: a new requirement that packages stay inside the prefix (install
  refuses, removal skips and says so).
- `vm`: a new requirement that forwards listen on this machine only, and
  that idiot's ssh never forwards the agent or X11.

## Impact

- `share/pkg.sh`: `pkg_apply` checks names and the staged tree before the
  commit point; `pkg_finish` step 5 skips escaping deletions and reports them.
- `tools/idiot-helper`: a new `pkg-contain` subcommand. It resolves paths
  against the future tree (stage over root) without following anything
  outside `root/`, and has unit tests.
- `tests/bare-host.d/pkg`: local `.deb` files built in the container (a
  symlinked directory to a victim directory plus a file under it, and a file
  name with a newline) are refused, and the victim is untouched.
- `tests/bare-host.d/vm`: forwards are on 127.0.0.1.
- Docs: skills/using-idiot `commands.md` (pkg install/remove, vm boot).
