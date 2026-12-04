.POSIX:

PREFIX    ?= $(HOME)/.local
BINDIR     = $(PREFIX)/bin
LIBDIR     = $(PREFIX)/lib/idiot
DATA_HOME ?= $(HOME)/.local/share
CACHE_HOME ?= $(HOME)/.cache
USER_DIR   = $(DATA_HOME)/idiot
CACHE_DIR  = $(CACHE_HOME)/idiot

VERSION  := $(shell git describe --tags --always --dirty 2>/dev/null || printf 'unknown')

SHARE_FILES := $(wildcard share/*.sh)
SHELL_FILES := idiot $(SHARE_FILES) $(wildcard .githooks/* snap/local/wrap/*) snap/local/patchelf-host snap/local/relink snap/local/pull-tracked snap/local/component-build snap/local/vm-build snap/local/check-components snap/local/rust-target snap/local/elf-lib snap/local/base-filter tests/bare-host $(shell find cmd tests/bare-host.d tests/unit -type f ! -name '*.model' ! -name '*.table')

# Rust binaries installed to lib/idiot/libexec: idiot-store (the store
# client), idiot-helper (parsing, hashing and sockets) and idiot-fetch
# (idiot pkg's downloader), one Cargo workspace in tools/
HELPERS     = idiot-store idiot-helper idiot-fetch
CARGO      ?= cargo
WORKSPACE   = --manifest-path tools/Cargo.toml

LOG := printf '  \033[1;36m%-12s\033[0m %s\n'

.PHONY: check fmt fmt-check test test-rust test-sh hooks install install-sh install-helper helper uninstall purge

hooks:
	@$(LOG) "GIT" "core.hooksPath = .githooks"
	@git config core.hooksPath .githooks

check: fmt-check
	@$(LOG) "SHELLCHECK" "idiot share/*.sh snap/local/* cmd/** tests/ .githooks/"
	@rc=0; \
	shellcheck idiot $(SHARE_FILES) snap/local/patchelf-host snap/local/relink snap/local/pull-tracked snap/local/component-build snap/local/vm-build snap/local/check-components snap/local/rust-target snap/local/elf-lib snap/local/base-filter tests/bare-host || rc=1; \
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
test: test-rust test-sh

test-rust:
	@$(LOG) "CARGO TEST" "tools (workspace)"
	@$(CARGO) test --quiet --locked --workspace $(WORKSPACE)

test-sh:
	@$(LOG) "UNIT" "tests/unit"
	@tests/unit/run -q

fmt:
	@$(LOG) "SHFMT" "(writing)"
	@shfmt -w $(SHELL_FILES)
	@$(LOG) "CARGO FMT" "tools (workspace)"
	@$(CARGO) fmt --all $(WORKSPACE)

fmt-check:
	@$(LOG) "SHFMT" "(checking)"
	@shfmt -d $(SHELL_FILES) || { printf '  \033[1;33m%-12s\033[0m %s\n' "HINT" "run: make fmt"; exit 1; }
	@$(CARGO) fmt --all --check $(WORKSPACE) || { printf '  \033[1;33m%-12s\033[0m %s\n' "HINT" "run: make fmt"; exit 1; }

# the shell tree and the Rust helpers; the snap builds the helpers in its
# own part and runs install-sh only
install: install-sh install-helper

install-sh:
	@$(LOG) "VERSION" "$(VERSION)"
	@$(LOG) "MKDIR" "$(LIBDIR)"
	@install -d '$(LIBDIR)' '$(BINDIR)'
	@$(LOG) "COPY" "cmd lib -> $(LIBDIR)/"
	@rm -rf '$(LIBDIR)/cmd' '$(LIBDIR)/share'
	@cp -rp cmd share '$(LIBDIR)/'
	@printf '%s\n' '$(VERSION)' > '$(LIBDIR)/share/version'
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

helper:
	@command -v '$(CARGO)' >/dev/null 2>&1 || { \
	    printf '  \033[1;31m%-12s\033[0m %s\n' "ERROR" "cargo not found: idiot-store, idiot-helper and idiot-fetch need a Rust toolchain"; exit 1; }
	@$(LOG) "CARGO" "build --release tools (workspace)"
	@IDIOT_VERSION='$(VERSION)' $(CARGO) build --quiet --release --locked --workspace $(WORKSPACE)

install-helper: helper
	@install -d '$(LIBDIR)/libexec'
	@for h in $(HELPERS); do \
	    $(LOG) "INSTALL" "$(LIBDIR)/libexec/$$h"; \
	    install -m755 "tools/target/release/$$h" '$(LIBDIR)/libexec/'"$$h" || exit 1; \
	done

uninstall:
	@$(LOG) "RM" "$(LIBDIR)"
	@rm -rf '$(LIBDIR)'
	@$(LOG) "RM" "$(BINDIR)/idiot"
	@rm -f '$(BINDIR)/idiot'

purge: uninstall
	@$(LOG) "RM" "$(USER_DIR)"
	@rm -rf '$(USER_DIR)'
	@$(LOG) "RM" "$(CACHE_DIR)"
	@rm -rf '$(CACHE_DIR)'
