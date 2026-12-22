# Decisions

## 2026-12-22: Interface built around subjects and agent sessions

These replace the one-handout, lesson-by-lesson interface described in the [PRD](PRD.md).

### Structure

- The app is called **StudySlime**. The app icon stands in for the name in the top left.
- A thin sidebar of icons opens **New chat**, **Subjects** and **Knowledge graph**, with **Settings** at the bottom.
- **New chat** starts a general chat that belongs to no subject. Every past chat is listed by name on the right.
- A general chat that turns out to be about a subject is added to that subject's sessions automatically, and the chat says so.
- **Settings** is where AI providers are added, by API key for online ones. Claude Code, Codex and Ollama run on the student's computer and need no key.
- **Subjects** lists every subject. The + button asks for a name, which is all a subject needs.
- **A subject** has three folders that open and close, each with a + button:
  - **Resources** are files the student adds, or that an agent finds. Clicking one opens it.
  - **Notes** are Markdown files, usually written by the agents.
  - **Sessions** are past chats with an agent about the subject.
- **Knowledge graph** covers every subject and behaves like Obsidian's: linked notes pull on each other, notes from the same subject clump together, and it can be dragged, panned and zoomed. It slowly opens out from the centre, then rests. Movement is smooth and never bounces.
- There are no chapters. An earlier version the same day had them.

### Agent routing

Students never pick an agent. Routing rules choose one for each message, from the providers added in Settings:

1. **Fit:** rank the models by how well they suit the message, such as teaching a hard concept or answering a quick question.
2. **Usage:** skip any provider with no usage left, or that is rate limited.
3. **Retries:** if a request fails, retry briefly, then move to the next best model.
4. **Failure:** if every provider fails, say so in the chat and keep the message so it can be sent again.

Each reply names the agent that wrote it. None of this is built yet: for now the first provider in the list is always used, and replies are samples.

### Look

- Plain and familiar, like Notion: one focused page at a time, with nothing decorative.
- Dark only: pitch black, greys and off-white text. The only colour is the app icon.
- Buttons are quiet: no borders or fills until hovered, apart from the main action.
- Spacing follows the golden ratio, so each step is 1.618 times the last.
- Headings use IBM Plex Serif, everything else uses Adwaita Sans, and code uses IBM Plex Mono. All three ship with the app, so it looks the same on every system, and their open licences are in `ui/public/fonts/`.
- The system title bar is replaced by our own dark one, with the app name and plain minimise, maximise and close icons. It stays hidden until the pointer reaches the top edge, and the window moves by dragging it or the sidebar.

### Choices made while building it

These were not specified, so change them if they are wrong.

- Each note is one point in the graph. Writing `[[Note name]]` in a note links the two.
- A note starts as "learning" and becomes "known" when the student clicks "Mark as known".
- Students can write and edit notes too.
- A session is named after its first question.
- Enter sends, and Shift+Enter starts a new line.
- Each AI provider can be added once. Adding it again replaces its key.
- The graph physics is our own code, to avoid adding a package. It compares every pair of notes, so it may slow down with many hundreds of them.
- The window buttons use Tauri's built-in global API, also to avoid adding a package.

### Temporary parts

Only the interface exists. Everything standing in for a real feature has a comment starting with `TEMPORARY`, an exception to the no-comments rule in [RULES.md](RULES.md). To list them, run `grep -rn TEMPORARY ui/src`.

- Sample subjects, notes, resources, sessions and agent replies are in `ui/src/temporary/`.
- Added AI providers don't connect to anything, and can't find resources yet. API keys are only held in memory until the app closes.
- A chat is matched to a subject by looking for the names of subjects and notes in the question. The agent should decide this once it is connected.
- The Markdown display covers only headings, lists, bold, code and note links.
- Nothing is saved when the app closes, including added files.

### Still to decide

- **Routing details:** which models suit which messages, how many retries to allow, and how to read the remaining usage, since not every provider reports it.
- **API keys:** where to store them safely, such as the system keychain.
- **Wrongly placed chats:** there is no way yet to move a chat out of a subject.
- **App icon:** the icon is still the default Tauri logo. Running `tauri icon` on a new image replaces every size, and the sidebar uses the same file.
- **PRD scope:** the PRD lists several courses in one graph, an Obsidian-style notes store and local agents (Claude Code or Codex) as out of scope or a stretch goal. This design includes them, so the PRD needs updating.
- **Database:** the tables have no subjects, resources, agents or sessions.
- **Quiz:** the PRD marks a concept as known only after hard questions. This design has no quiz, so "known" is the student's own claim.
- **"I don't know this term":** the PRD measures success by how often this is used, and this design has no button for it.
- **Handout upload:** the PRD builds the lesson order from a handout. Here a handout is only a resource.
