.DEFAULT_GOAL := help

PYTHON ?= python3
CARGO ?= cargo
PREFIX ?= $(HOME)/.local
DESTDIR ?=
LOG_DIR ?= build/verification
BUNDLE_DIR ?= build/distributions
BUNDLE_TARGET_DIR ?= build/bundle-target
VERIFY_ARGS ?=

TARGET := x86_64-unknown-linux-gnu
BINARY := compiler/target/$(TARGET)/release/meowy

.PHONY: help test test-strict build bundle check-bundle install

help:
	@printf '%s\n' \
	  'make test         Run all checks, including conformance; print results and save logs' \
	  'make test-strict  Run all checks and fail on every unsupported conformance case' \
	  'make build        Build the locked release compiler' \
	  'make bundle       Assemble a local offline bootstrap under $(BUNDLE_DIR)' \
	  'make check-bundle Verify bundle integrity and locked projects after relocation' \
	  'make install      Build and install to $(PREFIX)/bin/meowy' \
	  'Overrides: PREFIX, DESTDIR, LOG_DIR, VERIFY_ARGS, PYTHON, CARGO, BUNDLE_DIR, BUNDLE_TARGET_DIR'

test:
	@$(PYTHON) -B tools/verify.py --all --keep-going --log-dir "$(LOG_DIR)" $(VERIFY_ARGS)

test-strict:
	@$(PYTHON) -B tools/verify.py --all --strict --keep-going --log-dir "$(LOG_DIR)/strict" $(VERIFY_ARGS)

build:
	$(CARGO) build --release --locked --manifest-path compiler/Cargo.toml --target $(TARGET) --target-dir compiler/target
	@printf 'Built %s\n' "$(abspath $(BINARY))"

bundle:
	@CARGO_ENCODED_RUSTFLAGS="$$(printf '%s\037%s\037%s' \
		"--remap-path-prefix=$${HOME}=/home/builder" \
		"--remap-path-prefix=$${CARGO_HOME:-$${HOME}/.cargo}=/cargo" \
		"--remap-path-prefix=$${PWD}=/src/meowy")" \
		$(CARGO) build --offline --locked --release --bins --manifest-path compiler/Cargo.toml \
		--target $(TARGET) --target-dir "$(BUNDLE_TARGET_DIR)"
	@"$(BUNDLE_TARGET_DIR)/$(TARGET)/release/xtask" bundle "$(BUNDLE_DIR)"

check-bundle:
	@dir="$$($(MAKE) --no-print-directory bundle)" && $(PYTHON) -B tools/check_bundle.py "$$dir"

install: build
	install -Dm755 "$(BINARY)" "$(DESTDIR)$(PREFIX)/bin/meowy"
	@printf 'Installed %s\n' "$(DESTDIR)$(PREFIX)/bin/meowy"
