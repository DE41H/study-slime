# Rules

## Code

- Delete unused code immediately; never keep it for later.
- Write no comments; make names and structure explain the code.
- Keep each piece of logic in one place, but never sacrifice readability to remove repetition.
- Write no tests or test files anywhere in the codebase.
- Choose the simplest solution that fully works; add nothing that wasn't asked for.
- Validate Claude's responses and handle errors explicitly; never swallow a failure.
- Never hardcode, log, or commit API keys.

## Workflow

- Read the relevant docs and code before editing, and follow existing patterns.
- Keep each change to one task; report unrelated problems instead of fixing them.
- Ask before adding a dependency or departing from the PRD.
- Ask when a requirement is ambiguous and the answer would change the result.
- Run the type checker and build before calling work done, and report any failures.
- Update the docs in the same change when behaviour or structure changes.
- Never add yourself as a co-author or credit yourself in commits or pull requests.
- Run graphify with `GRAPHIFY_OUT=graphify`, and use `graphify/` wherever its skill says `graphify-out/`.
