# study-slime

***Lessons built from your course handout, using only what you already know.***

> [!NOTE]
> **Early development:** the app shows its interface with sample data. Agents don't connect yet, and nothing is saved.

## The problem

AI tools remember your files, but *not which concepts you understand*.

## What it will do

**Upload** one course handout as a PDF.

**Learn** in order, with *prerequisites first* and new concepts explained before they are used.

**Prove it** with a few hard questions after each lesson, or *skip* and leave its concepts unverified.

**Flag** any word with *"I don't know this term"*.

**Review** with Markdown notes and a graph of what you know.

## Who it is for

**First:** BITS Pilani students taking technical courses, *especially before midsems and compres*.

**Later:** university students across India.

## Built with

**Tauri** for desktop, **React** and **TypeScript** for the interface, **SQLite** for local storage, and the **Claude API** with *your own key*.

## Development

Install [Bun](https://bun.sh), [Rust](https://rustup.rs) and the [Tauri prerequisites](https://tauri.app/start/prerequisites/), then run:

```bash
make install
make dev
```

`make build` creates installers for the system you run it on. Without `make`, run the commands in the [Makefile](Makefile) directly.

`make check` runs the type checker and linters for the interface and the Rust app. Builds run only the interface checks, so run it before committing. The Rust rules forbid `unsafe` and reject code that can panic, such as `unwrap()`.

New interface packages are pinned to exact versions that are at least three days old, and their install scripts are skipped.

- `ui/` holds the React interface, its packages, and its build, type and lint settings.
- `src/` holds the Rust app: its code, database schema, window settings, permissions and icons.

The app creates its SQLite database, `study-slime.db`, in the system's app data folder when it starts. [Diesel](https://diesel.rs) handles its tables and queries.

To change the tables, install the Diesel command with `cargo install diesel_cli --no-default-features --features sqlite-bundled`, then in `src/`:

1. Run `diesel migration generate --no-down <name>` and write the change in the new `up.sql`. Never edit a released migration.
2. Run `diesel migration run --database-url target/schema.db`, which regenerates `src/src/schema.rs`. The app applies the migration to its own database when it next starts.

### Releasing

1. Set the new `version` in `src/tauri.conf.json`, then commit and push it.
2. Push a matching tag, such as `v0.1.0`. GitHub Actions builds the Windows, Mac and Linux installers and attaches them to a draft release.
3. Test the draft's installers, then publish it.

## Learn more

**[Product plan](docs/PRD.md)** covers the scope, milestones and open questions.

## License

**[GPL-3.0-only](LICENSE)**, with no warranty. Copyright (C) 2026 *Sreyash Satpathy and Yatharth Gupta*.
