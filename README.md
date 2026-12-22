# StudySlime

***Lessons built from your own resources, using only what you already know.***

> [!NOTE]
> **Early development:** the app works, but there are no released installers yet.

## The problem

AI tools remember your files, but *not which concepts you understand*.

## What it does

**Add** a subject and its resources, such as a course handout, slides or a textbook chapter as a PDF.

**Get notes** from everything you add. Agents turn each resource into linked notes, once, and use them to find their way around it. You can pause this at any time.

**Import** a whole folder with *Auto import*. An agent sorts the study material in it into subjects, and you choose what to keep.

**Use handwritten notes** and scans too. Agents look at the pages, and save what they say so it can be searched.

**Learn** by chatting. Agents teach from your resources, in order, and explain *prerequisites first*.

**Prove it** with a few hard questions, or mark a note as known yourself.

**Ask** the agent to *"Explain this"* by clicking any highlighted term, and copy any reply.

**Review** with the Markdown notes your agents write, and a graph of what you know.

## Connecting an agent

Add at least one AI provider in **Settings**:

- **Claude Code** or **Codex**, if they are installed and signed in on your computer. They use your own plan.
- **Ollama**, with a model that supports tools.
- **Claude, OpenAI, Google Gemini, Mistral, DeepSeek, xAI Grok, Groq or OpenRouter**, with your own API key. Your provider charges for its use. Keys are kept in your system keychain.

Add several and StudySlime picks the best one for each message. Your messages, and the parts of your resources and notes an agent reads, including pictures of pages, are sent to the provider that answers. When you add a resource, all of its pages are sent to a provider to make the notes. Auto import sends the names of the files and folders inside the folder you choose, and of your subjects.

## Who it is for

**First:** BITS Pilani students taking technical courses, *especially before midsems and compres*.

**Later:** university students across India.

## Built with

**Tauri** for desktop, **React** and **TypeScript** for the interface, and **SQLite** for local storage.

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

The app keeps everything in one SQLite database, `study-slime.db`, in the system's app data folder. [Diesel](https://diesel.rs) handles its tables and queries.

To change the tables, install the Diesel command with `cargo install diesel_cli --no-default-features --features sqlite-bundled`, then in `src/`:

1. Run `diesel migration generate --no-down <name>` and write the change in the new `up.sql`. Never edit a released migration.
2. Run `diesel migration run --database-url target/schema.db`, which regenerates `src/src/schema.rs`. List any new table in `src/diesel.toml` first. The app applies the migration to its own database when it next starts.

### Releasing

1. Set the new `version` in `src/tauri.conf.json`, then commit and push it.
2. Push a matching tag, such as `v0.1.0`. GitHub Actions builds the Windows, Mac and Linux installers and attaches them to a draft release.
3. Test the draft's installers, then publish it.

## Learn more

**[Product plan](docs/PRD.md)** covers the scope, milestones and open questions.

**[Agent tools](docs/TOOLS.md)** covers what agents can do in your library.

**[Decisions](docs/DECISIONS.md)** covers how the app works now, and why.

## License

**[GPL-3.0-only](LICENSE)**, with no warranty. Copyright (C) 2026 *Sreyash Satpathy and Yatharth Gupta*.
