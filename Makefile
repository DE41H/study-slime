.PHONY: install dev check build

install:
	bun install --cwd ui

dev: install
	bun run --cwd ui tauri dev

check: install
	bun run --cwd ui check
	cargo clippy --locked --manifest-path src/Cargo.toml

build: install
	bun run --cwd ui tauri build
