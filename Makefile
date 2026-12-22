.PHONY: install dev build

install:
	bun install --cwd ui

dev:
	$(MAKE) install
	bun run --cwd ui tauri dev

build:
	$(MAKE) install
	bun run --cwd ui tauri build
