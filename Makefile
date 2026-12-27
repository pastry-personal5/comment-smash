GUI := --locked --features gui

.PHONY: build build-gui run-gui fmt-check lint test check

build:
	cargo build --locked

build-gui:
	cargo build $(GUI) --bin comment-smash-gui

run-gui:
	cargo run $(GUI) --bin comment-smash-gui

fmt-check:
	cargo fmt --all --check

lint:
	cargo clippy $(GUI) --all-targets -- -D warnings

test:
	cargo test $(GUI)

check: fmt-check lint test build-gui
