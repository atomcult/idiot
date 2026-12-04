.POSIX:

PREFIX    ?= $(HOME)/.local
BINDIR     = $(PREFIX)/bin
LIBDIR     = $(PREFIX)/lib/idiot
DATA_HOME ?= $(HOME)/.local/share
CACHE_HOME ?= $(HOME)/.cache
USER_DIR   = $(DATA_HOME)/idiot
CACHE_DIR  = $(CACHE_HOME)/idiot

VERSION  := $(shell git describe --tags --always --dirty 2>/dev/null || printf 'unknown')
# the helpers' sources (snap/local/tools-id): built into their --version and
# recorded as share/tools-id, which idiot doctor compares
TOOLS_ID ?= $(shell snap/local/tools-id)

SHARE_FILES := $(wildcard share/*.sh)
SHELL_FILES := idiot $(SHARE_FILES) $(wildcard .githooks/* snap/local/wrap/*) snap/local/patchelf-host snap/local/relink snap/local/pull-tracked snap/local/component-build snap/local/vm-build snap/local/check-components snap/local/rust-target snap/local/elf-lib snap/local/base-filter snap/local/tools-id tests/bare-host $(shell find cmd tests/bare-host.d tests/unit -type f ! -name '*.model' ! -name '*.table')

# Rust binaries installed to lib/idiot/libexec: idiot-store (the store
# client), idiot-helper (parsing, hashing and sockets) and idiot-fetch
# (idiot pkg's downloader), one Cargo workspace in tools/
HELPERS     = idiot-store idiot-helper idiot-fetch
CARGO      ?= cargo
WORKSPACE   = --manifest-path tools/Cargo.toml

LOG := printf '  \033[1;36m%-12s\033[0m %s\n'

.PHONY: help check fmt fmt-check test test-rust test-sh hooks install install-sh install-helper helper uninstall purge snap snaps snap-clean bare-host

## PREFIX: where install puts idiot (default: ~/.local)
## ARCH: the snap architecture for snap, snap-clean and bare-host: amd64, arm64, armhf or riscv64 (default: this machine's; another is cross-built on amd64)
## BOOT: BOOT=1 makes bare-host also boot Ubuntu Core (--boot download --kvm)
## REMOTE: the LXD remote bare-host runs on (default: local)
ARCH   ?= $(shell dpkg --print-architecture 2>/dev/null)
ARCHES  = amd64 arm64 armhf riscv64
# the parts that call snap/local scripts (component-build, vm-build, tools-id,
# base-filter, rust-target, patchelf-host), whose changes snapcraft doesn't
# notice: snap-clean cleans them (tests/unit/make-targets.sh checks the list
# against snap/snapcraft.yaml)
SNAP_SCRIPT_PARTS = idiot helpers packages core-packages vm-packages tpm-packages \
	network-packages hardware-packages boot-packages debug-packages pkg-packages

ERR := printf '  \033[1;31m%-12s\033[0m %s\n' "ERROR"
# refuse an ARCH that isn't one the snap is built for
CHECK_ARCH = case " $(ARCHES) " in *" $(ARCH) "*) ;; \
	*) $(ERR) "ARCH must be one of: $(ARCHES) (got '$(ARCH)')"; exit 1 ;; esac

help: ## List the targets and variables (what plain make does)
	@printf 'Usage: make [<target>] [<VAR>=<value>]\n\nTargets:\n'
	@awk -F ':.*## ' '/^[a-z][a-z-]*:.*## / { printf "  %-15s %s\n", $$1, $$2 }' $(firstword $(MAKEFILE_LIST))
	@printf '\nVariables:\n'
	@awk '/^## [A-Z_]+: / { sub(/^## /, ""); n = index($$0, ":"); printf "  %-15s %s\n", substr($$0, 1, n - 1), substr($$0, n + 2) }' $(firstword $(MAKEFILE_LIST))


hooks: ## Use .githooks/ (make check and the unit tests before each commit): run once after cloning
	@$(LOG) "GIT" "core.hooksPath = .githooks"
	@git config core.hooksPath .githooks

check: fmt-check ## shfmt, shellcheck, cargo fmt --check, clippy and openspec validate (before every commit)
	@$(LOG) "SHELLCHECK" "idiot share/*.sh snap/local/* cmd/** tests/ .githooks/"
	@rc=0; \
	shellcheck idiot $(SHARE_FILES) snap/local/patchelf-host snap/local/relink snap/local/pull-tracked snap/local/component-build snap/local/vm-build snap/local/check-components snap/local/rust-target snap/local/elf-lib snap/local/base-filter snap/local/tools-id tests/bare-host || rc=1; \
	find tests/bare-host.d -type f ! -name '*.model' | xargs shellcheck -x || rc=1; \
	find cmd -type f | xargs shellcheck -x || rc=1; \
	find tests/unit -type f ! -name '*.table' | xargs shellcheck -x || rc=1; \
	shellcheck .githooks/* snap/local/wrap/* || rc=1; \
	exit $$rc
	@$(LOG) "CLIPPY" "tools (workspace)"
	@$(CARGO) clippy --quiet --locked --workspace --all-targets $(WORKSPACE) -- -D warnings
	@if command -v openspec >/dev/null 2>&1; then \
	    $(LOG) "OPENSPEC" "validate --all"; \
	    out="$$(openspec validate --all 2>&1)" || { printf '%s\n' "$$out"; exit 1; }; \
	else \
	    printf '  \033[1;33m%-12s\033[0m %s\n' "SKIP" "openspec validate: openspec isn't installed"; \
	fi

# the workspace's unit tests and the sh checks in tests/unit/ (no snap,
# LXD or network); bare-host is the full check, in a container
test: test-rust test-sh ## The helpers' unit tests and tests/unit/ (no snap, LXD or network)

test-rust: ## The helpers' unit tests (cargo test --workspace)
	@$(LOG) "CARGO TEST" "tools (workspace)"
	@$(CARGO) test --quiet --locked --workspace $(WORKSPACE)

test-sh: ## tests/unit/ alone (the pre-commit hook runs it after make check)
	@$(LOG) "UNIT" "tests/unit"
	@tests/unit/run -q

fmt: ## Rewrite files to match shfmt and rustfmt
	@$(LOG) "SHFMT" "(writing)"
	@shfmt -w $(SHELL_FILES)
	@$(LOG) "CARGO FMT" "tools (workspace)"
	@$(CARGO) fmt --all $(WORKSPACE)

fmt-check: ## Check formatting only (shfmt -d, cargo fmt --check)
	@$(LOG) "SHFMT" "(checking)"
	@shfmt -d $(SHELL_FILES) || { printf '  \033[1;33m%-12s\033[0m %s\n' "HINT" "run: make fmt"; exit 1; }
	@$(CARGO) fmt --all --check $(WORKSPACE) || { printf '  \033[1;33m%-12s\033[0m %s\n' "HINT" "run: make fmt"; exit 1; }

# the shell tree and the Rust helpers; the snap builds the helpers in its
# own part and runs install-sh only
install: install-sh install-helper ## Install idiot and its helpers to PREFIX (builds the helpers: needs cargo)

install-sh: ## Install the shell tree only (the snap builds the helpers in its own part)
	@$(LOG) "VERSION" "$(VERSION)"
	@$(LOG) "MKDIR" "$(LIBDIR)"
	@install -d '$(LIBDIR)' '$(BINDIR)'
	@$(LOG) "COPY" "cmd lib -> $(LIBDIR)/"
	@rm -rf '$(LIBDIR)/cmd' '$(LIBDIR)/share'
	@cp -rp cmd share '$(LIBDIR)/'
	@printf '%s\n' '$(VERSION)' > '$(LIBDIR)/share/version'
	@printf '%s\n' '$(TOOLS_ID)' > '$(LIBDIR)/share/tools-id'
	@cksum < cmd/init > '$(LIBDIR)/share/init-id'
	@$(LOG) "INSTALL" "$(LIBDIR)/libexec/patchelf-host relink"
	@install -d '$(LIBDIR)/libexec'
	@install -m755 snap/local/patchelf-host snap/local/relink '$(LIBDIR)/libexec/'
	@$(LOG) "INSTALL" "$(LIBDIR)/idiot"
	@install -m755 idiot '$(LIBDIR)/idiot'
	@$(LOG) "WRITE" "$(BINDIR)/idiot"
	@printf '#!/usr/bin/env sh\n: "$${IDIOT_ROOT:=%s}"\nexport IDIOT_LAUNCHER="%s"\nexec "$${IDIOT_ROOT}/idiot" "$$@"\n' \
	    '$(LIBDIR)' '$(BINDIR)/idiot' > '$(BINDIR)/idiot'
	@chmod 755 '$(BINDIR)/idiot'

helper: ## Build idiot-store, idiot-helper and idiot-fetch (release)
	@command -v '$(CARGO)' >/dev/null 2>&1 || { \
	    printf '  \033[1;31m%-12s\033[0m %s\n' "ERROR" "cargo not found: idiot-store, idiot-helper and idiot-fetch need a Rust toolchain"; exit 1; }
	@$(LOG) "CARGO" "build --release tools (workspace)"
	@IDIOT_TOOLS_ID='$(TOOLS_ID)' $(CARGO) build --quiet --release --locked --workspace $(WORKSPACE)

install-helper: helper ## Build and install the helpers to PREFIX
	@install -d '$(LIBDIR)/libexec'
	@for h in $(HELPERS); do \
	    $(LOG) "INSTALL" "$(LIBDIR)/libexec/$$h"; \
	    install -m755 "tools/target/release/$$h" '$(LIBDIR)/libexec/'"$$h" || exit 1; \
	done

uninstall: ## Remove the install from PREFIX
	@$(LOG) "RM" "$(LIBDIR)"
	@rm -rf '$(LIBDIR)'
	@$(LOG) "RM" "$(BINDIR)/idiot"
	@rm -f '$(BINDIR)/idiot'

purge: uninstall ## Uninstall and delete idiot's data and cache
	@$(LOG) "RM" "$(USER_DIR)"
	@rm -rf '$(USER_DIR)'
	@$(LOG) "RM" "$(CACHE_DIR)"
	@rm -rf '$(CACHE_DIR)'

snap: ## Pack the snap and its components for ARCH into build/ARCH/, then check-components
	@$(CHECK_ARCH)
	@mkdir -p 'build/$(ARCH)'
	@rm -f 'build/$(ARCH)'/*.snap 'build/$(ARCH)'/*.comp
	@$(LOG) "SNAPCRAFT" "pack --platform $(ARCH) -o build/$(ARCH)"
	@snapcraft pack --platform '$(ARCH)' -o 'build/$(ARCH)'
	@$(LOG) "CHECK" "snap/local/check-components build/$(ARCH)/"
	@snap/local/check-components 'build/$(ARCH)'/idiot_*_'$(ARCH)'.snap

snaps: ## make snap for amd64, arm64, armhf and riscv64 in turn
	@for a in $(ARCHES); do $(MAKE) --no-print-directory snap ARCH="$$a" || exit 1; done

snap-clean: ## Clean ARCH's parts that call snap/local scripts, after editing one
	@$(CHECK_ARCH)
	@$(LOG) "SNAPCRAFT" "clean ($(ARCH)) $(SNAP_SCRIPT_PARTS)"
	@snapcraft clean $(SNAP_SCRIPT_PARTS) --platform '$(ARCH)'

bare-host: ## tests/bare-host on build/ARCH/'s snap and all its components
	@$(CHECK_ARCH)
	@set -- 'build/$(ARCH)'/idiot_*_'$(ARCH)'.snap; [ -f "$$1" ] || \
	    { $(ERR) "no snap in build/$(ARCH)/: run make snap ARCH=$(ARCH) first"; exit 1; }
	@tests/bare-host $(if $(BOOT),--boot download --kvm) $(if $(REMOTE),--remote '$(REMOTE)') \
	    'build/$(ARCH)'/idiot_*_'$(ARCH)'.snap 'build/$(ARCH)'/idiot+*.comp
