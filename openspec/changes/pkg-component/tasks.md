# Tasks

## 1. The component in the snap build

- [x] 1.1 `snap/snapcraft.yaml`: a `pkg` component (summary, description, `Install with: snap install idiot+pkg`)
- [x] 1.2 A `pkg-packages` part: stage `patchelf` and `dpkg`, keep only `dpkg-deb` of dpkg (the prune list from `packages`), then `component-build pkg`, organised into `(component/pkg)/`
- [x] 1.3 `pkg-index`: organise `lib/idiot/share/pkg/*` into `(component/pkg)/share/pkg/`
- [x] 1.4 `packages`: keep fzf and the archive keyring only (no patchelf, no dpkg, no `patchelf-host` on `host/`)
- [x] 1.5 `component-index` and `snap/local/check-components`: include `pkg` (its tools, its three index files; the base snap no longer holds them)
- [x] 1.6 `make check`, then commit `build(snap): move idiot pkg's index and tools into a pkg component`

## 2. idiot pkg finds its component

- [ ] 2.1 `share/common.sh`: `IDIOT_COMPONENTS` gains `pkg`
- [ ] 2.2 `share/pkg.sh`: `PKG_SHARE` under the component; `pkg_require_snap` names `idiot+pkg`; dpkg-deb and patchelf through the components (`pkg` before `debug` for patchelf)
- [ ] 2.3 `cmd/pkg/provides`, `cmd/doctor`: the component's index path; doctor's pkg checks with the component, a note without it when packages are installed
- [ ] 2.4 `tests/unit/`: `idiot pkg` under a simulated snap without the component fails naming `idiot+pkg`; with a stub component it finds the index
- [ ] 2.5 CLAUDE.md (components, `share/pkg/` notes), `cmd/pkg/help`, the using-idiot skill: `idiot pkg` needs `idiot+pkg`
- [ ] 2.6 `make check`, then commit `feat(pkg): read the index and tools from the pkg component`

## 3. Verify

- [ ] 3.1 `make test` passes
- [ ] 3.2 bare-host: `pkg` installs `idiot+pkg` (the error first, without it); `doctor` lists the `pkg` component; an installed package runs after the component is removed
- [ ] 3.3 After Lauren rebuilds: the base snap's size and the `pkg` component's, against 13.69MB
- [ ] 3.4 `openspec validate --all`
