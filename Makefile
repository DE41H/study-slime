.PHONY: install dev build

install:
	bun install --cwd ui

dev: install
	bun run --cwd ui tauri dev

build: install
	bun run --cwd ui tauri build
