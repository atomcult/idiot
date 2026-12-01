# Tasks

## 1. cmd/run

- [x] 1.1 `--which [--all] <tool>...`: walk `snap_tool_dirs` then the host's `PATH` (the order `idiot run` uses), print `tool\tpath\tsource` (`snap`, `pkg:<package>` from `state/files`, `component:<name>`, `host`), the first or with `--all` every one; a missing tool prints `tool\tmissing\t<component|->` and makes the exit status 1
- [x] 1.2 Help text; `make check`; commit `feat(run): --which says where a tool comes from`

## 2. Docs and tests

- [x] 2.1 README and the using-idiot skill
- [x] 2.2 `tests/bare-host.d/run`: `--which` for a component tool, a missing one (exit 1, its component), `--all` with the host's copy too
- [x] 2.3 `make check`; commit `docs: idiot run --which` and `test(bare-host): idiot run --which`
