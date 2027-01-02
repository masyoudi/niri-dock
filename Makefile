PREFIX ?= $(HOME)/.local
BINDIR ?= $(PREFIX)/bin
BINARY := target/release/niri-dock

.PHONY: build check test install

build:
	cargo build --release

check:
	cargo fmt -- --check
	cargo check --all-targets
	cargo clippy --all-targets -- -D warnings

test:
	cargo test

install: build
	install -Dm755 $(BINARY) "$(BINDIR)/niri-dock"
