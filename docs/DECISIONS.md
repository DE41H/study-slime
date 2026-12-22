# Decisions

## 2026-12-22: Interface built around subjects and agent sessions

These replace the one-handout, lesson-by-lesson interface described in the [PRD](PRD.md).

### Structure

- The app is called **StudySlime**. The app icon stands in for the name in the top left.
- A thin sidebar of icons opens **New chat**, **Subjects** and **Knowledge graph**, with **Settings** at the bottom.
- **New chat** starts a general chat that belongs to no subject.
- **Subjects** lists every subject. The + button asks for a name, which is all a subject needs.
- **A subject** has three folders that open and close, each with a + button:
  - **Resources** are files the student adds, or that an agent finds. Clicking one opens it.
  - **Notes** are Markdown files, usually written by the agents.
  - **Sessions** are past chats with an agent about the subject.
- **Knowledge graph** covers every subject, in the style of Obsidian.
- There are no chapters. An earlier version the same day had them.

### Look

- Plain and familiar, like Notion: one focused page at a time, with nothing decorative.
- Dark only: pitch black, greys and off-white text.

### Choices made while building it

These were not specified, so change them if they are wrong.

- Each note is one point in the graph. Writing `[[Note name]]` in a note links the two.
- A note starts as "learning" and becomes "known" when the student clicks "I understand this".
- Students can write and edit notes too.
- A session is named after its first question.
- Past general chats are listed on the New chat page, since they belong to no subject.
- Agents are added and removed in Settings, and chosen beside the message box.

### Temporary parts

Only the interface exists. Everything standing in for a real feature has a comment starting with `TEMPORARY`, an exception to the no-comments rule in [RULES.md](RULES.md). To list them, run `grep -rn TEMPORARY ui/src`.

- Sample subjects, notes, resources, sessions and agent replies are in `ui/src/temporary/`.
- Added agents don't connect to anything, and can't find resources yet.
- The Markdown display covers only headings, lists, bold, code and note links.
- Nothing is saved when the app closes, including added files.

### Still to decide

- **App icon:** the icon is still the default Tauri logo. Running `tauri icon` on a new image replaces every size, and the sidebar uses the same file.
- **PRD scope:** the PRD lists several courses in one graph, an Obsidian-style notes store and local agents (Claude Code or Codex) as out of scope or a stretch goal. This design includes them, so the PRD needs updating.
- **Database:** the tables have no subjects, resources, agents or sessions.
- **Quiz:** the PRD marks a concept as known only after hard questions. This design has no quiz, so "known" is the student's own claim.
- **"I don't know this term":** the PRD measures success by how often this is used, and this design has no button for it.
- **Handout upload:** the PRD builds the lesson order from a handout. Here a handout is only a resource.
