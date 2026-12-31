# Development commands for macOS. Run `make` to list them.

.DEFAULT_GOAL := help

.PHONY: help run dev-run-mac rel-run-mac build dev-build-mac rel-build-mac replay fmt lint test check clean

help: ## List the targets
	@awk -F ':.*## ' '/^[a-z-]+:.*## / { printf "%-15s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

run: dev-run-mac ## Same as dev-run-mac

dev-run-mac: ## Build and run the dev build
	cargo run

rel-run-mac: ## Build and run the release build
	cargo run --release

build: dev-build-mac ## Same as dev-build-mac

dev-build-mac: ## Build the dev build
	cargo build

rel-build-mac: ## Build the release build
	cargo build --release

replay: ## Caption a 16-bit recording: make replay WAV=file.wav
	$(if $(WAV),,$(error Set WAV, for example: make replay WAV=file.wav))
	cargo run -- --replay "$(WAV)"

fmt: ## Format the code
	cargo fmt

lint: ## Run Clippy with warnings denied
	cargo clippy --all-targets -- -D warnings

test: ## Run the tests
	cargo test

check: ## Run the full validation gate
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings
	cargo test
	cargo build

clean: ## Delete all build output
	cargo clean
