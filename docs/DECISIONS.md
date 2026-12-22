# Decisions

## 2026-12-22: Interface built around subjects and agent sessions

These replace the one-handout, lesson-by-lesson interface described in the [PRD](PRD.md).

### Structure

- The app is called **StudySlime**. The app icon stands in for the name in the top left.
- A thin sidebar of icons opens **New chat**, **Subjects** and **Knowledge graph**, with **Auto import** and **Settings** at the bottom.
- **New chat** starts a general chat that belongs to no subject. Every past chat is listed by name on the right.
- A general chat that turns out to be about a subject is added to that subject's sessions automatically, and the chat says so.
- **Settings** is where AI providers are added, by API key for online ones. Claude Code, Codex and Ollama run on the student's computer and need no key.
- **Subjects** lists every subject. The + button asks for a name, which is all a subject needs.
- **A subject** has three folders that open and close, each with a + button:
  - **Resources** are files the student adds and removes, or that an agent finds. Clicking one opens it. Adding one makes notes from it.
  - **Notes** are Markdown, usually written by the agents. Notes made from a resource are listed here too, and link to it.
  - **Sessions** are past chats with an agent about the subject.
- **Knowledge graph** covers every subject and behaves like Obsidian's: linked notes pull on each other, notes from the same subject clump together, and it can be dragged, panned and zoomed. It slowly opens out from the centre, then rests. Movement is smooth and never bounces.
- There are no chapters. An earlier version the same day had them.

### Agent routing

Students never pick an agent. Routing rules choose one for each message, from the providers added in Settings:

1. **Fit:** rank the models by how well they suit the message, such as teaching a hard concept or answering a quick question.
2. **Usage:** skip any provider with no usage left, or that is rate limited.
3. **Retries:** if a request fails, retry briefly, then move to the next best model.
4. **Failure:** if every provider fails, say so in the chat and keep the message so it can be sent again.

Each reply names the agent that wrote it. The details are under [Making it real](#making-it-real).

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

### Making it real

Decided on 2026-12-22, when the sample data was replaced.

**Storage**

- Everything is kept in the SQLite database, including the contents of added files. Removing a resource deletes its contents too.
- The first tables, for handouts, concepts and lessons, were never used, so a migration replaced them with subjects, notes, resources, passages, sessions, exchanges and agents.
- The interface reads the text of each added file and saves it as searchable passages. PDFs, web pages and plain text can be read. Web pages and text files have no pages of their own, so they are split into pages of up to 3,000 characters, without embedded data such as images in a notebook. Handwritten notes, scans and photos have no text at first, so agents look at them as pictures. Other files can be opened but not read by agents.
- The image decoders and character maps of the PDF reader are bundled with the app. Without them, many scans are drawn as blank pages.
- A PDF page whose every line also appears on most other pages, such as a scanner app's watermark, counts as having no text.
- If a file can't be opened for reading, the error is shown and the file is tried again when the app next starts.
- Text files and web pages are read in the encoding they declare, or UTF-8.
- If a student and an agent change the same note at once, both changes are kept. Where they changed the same part, the student's version comes first, followed by the agent's.
- The knowledge graph is the notes and the links between them. It has no tables of its own.

**Providers**

- API keys are kept in the system keychain, never in the database. Only the last four characters are saved, to tell keys apart. Without a keychain, a key can't be added.
- Adding a provider checks the key, or that the tool is installed and signed in, before saving it.
- Claude Code and Codex run as the student's own installed and signed-in copies. StudySlime never sees their sign-in.
- Agents work through the same tools whichever provider they use. Claude Code and Codex reach them by starting StudySlime with `serve-tools`, which speaks the Model Context Protocol.
- Each API provider's teaching and fast models are named in `src/src/providers/api.rs`, so they need updating when a provider retires one. Claude Code follows its own newest Opus and Haiku, Codex uses its default model, and Ollama uses the largest or smallest installed model that can use tools. Ollama is asked for a 16,384-token context, because its small default cuts off the instructions, and it gets less of the earlier chat.
- OpenAI is reached through its Responses API, Claude through its Messages API, Ollama through its own chat API, and the rest through the chat completions format they share.
- The earlier messages in a chat are sent as one transcript, so any provider can take over a chat from another.
- If Claude's API declines a message, Anthropic's own default fallback model is allowed to answer it.

**Routing**

- Claude Code, Codex and Ollama are tried before any provider with an API key, to keep costs down. Within each group, the best fit goes first. If the model answering asks for pictures of pages and can't see them, the message goes to the next provider, when one of those left can.
- A short follow-up in a chat gets the provider's fast model, unless the last answer saved something, since the follow-up may be telling it to carry on. "Explain this" always counts as short. Everything else gets the teaching model.
- A temporary error is retried twice, briefly, before moving to the next provider.
- Every change an agent saves is recorded with its message. A retry, or the next provider, is told what is already saved so it doesn't repeat it.
- Most providers don't report their remaining usage, so it is learned from their errors. A rate-limited provider rests for as long as it asks, or one minute. One that is out of credit rests for an hour. Rests are forgotten when the app closes.
- Closing the app stops any agent that is still running. Only one copy of the app can be open at a time.
- If every provider fails, or the app closes before an answer, the message stays in the chat with the reason and a **Try again** button.

**Teaching**

- Quizzes and lesson order from the PRD are part of the agents' instructions, not separate screens. Agents teach prerequisites first, set a few hard questions, and mark a note as known once the student answers well. Students can still mark one themselves.
- Agents wrap technical terms as `{{term}}`. The app highlights them, shows "Explain this" above one when it is pointed at, and clicking it asks for that in the chat. This replaces the PRD's "I don't know this term" button.
- Agents can add, change, link, rename and move notes, but can't delete them. All their tools are listed in [Agent tools](TOOLS.md).
- Agents find resources by suggesting a web address. The suggestion shows its full address under the reply, and nothing is downloaded until the student clicks **Download and add**. This stops a malicious file from making an agent send the student's notes out inside an address. Only public `https` addresses are allowed, up to 50 MB.
- The agent files a general chat into an existing subject. To move a chat, drag it in the chat list onto a subject or **General**. Its notes stay where they are, and agents never move a chat the student has placed. There is no way to move one with the keyboard yet.

**Handwritten and scanned pages**

- Models that can see pictures read handwriting far better than text recognition that runs on the student's computer, so the app draws the pages and the agent reads them. This needs no new package.
- The app draws a page only when an agent asks for it, using the same PDF reader as the rest of the interface. The tool writes its request to the `pictures` table, and the interface draws it there. Pictures are deleted when the app next starts.
- Twelve pages fit on one sheet that is still readable, for about the cost of two full pages. Agents start with sheets and only open the pages they can't make out.
- Agents save the text of the pages they read. It is searched on the student's computer after that, so no page has to be sent as a picture twice.
- Ollama, DeepSeek and Groq get no pictures, because their models can't see them, or the context is too small.

**Notes made from resources**

- Adding a resource makes notes from it, once. Agents then learn what it says from the notes instead of reading its pages again, which is cheaper and faster, and the student gets notes to revise from.
- Each resource gets one overview note, which says what every few pages cover, and a note for each concept it teaches. They are ordinary notes: they are listed under **Notes**, appear in the graph, and can be edited.
- The text is Markdown in the `notes` table. Separate `.md` files were rejected, because agents only reach the library through tools, and a second copy could go out of date.
- The provider's fast model does this. On twelve pages of real handwriting it copied nearly everything correctly, in about two minutes, for a few cents of usage.
- `note_resources` links notes to the resources they came from. A concept taught by two resources has one note, linked to both. The note and the resource each show the link.
- An agent works through 12 pages at a time if any are pictures, or up to 24 if they all have text. It saves the text of pictures too, so they can be searched. `preparations` keeps how far each resource is, so the work carries on after the app is closed.
- The resource's page shows the progress, with **Pause** and **Make notes**. If a provider is rate-limited or out of usage, all the work waits for its rest to end, then carries on, and the resource's page says why. After any other failure, that resource stops with the reason until **Make notes** is clicked. Agents never restart notes the student paused.
- If one provider stops before the pages are finished, the next one is told what is already saved and carries on.
- Without an AI provider, nothing is made. Once there is one, the notes are made when the student asks about the resource in a chat, or clicks **Make notes**. The same goes for resources that were added before this existed. They aren't all started at once, because that could use up a plan.
- Making notes only adds to the end of an existing note, so it can't change what the student wrote.
- Removing a resource keeps its notes, because the student may have edited or learned from them.
- Pictures of pages need a provider that can see them. If there is none, the resource's page says so.
- Making notes uses the student's AI plan, so the auto import list says so before anything is added.

**Auto import**

- **Auto import**, above **Settings**, adds many files at once. The student chooses a folder and everything inside it is scanned. It never scans the whole computer, so private files elsewhere are never looked at.
- The scan looks for PDF, Markdown, text, LaTeX, reStructuredText, web page and Jupyter notebook files. It skips hidden files and folders, shortcuts to other places, code package folders such as `node_modules`, empty files, files over 50 MB, and files already in the library with the same name and size.
- A folder with more than 2,000 such files is refused, and the student is asked to choose a smaller one.
- An AI provider picks the study material and sorts it into subjects, using existing subjects where they fit. It is sent only file and folder names, starting from the chosen folder, plus the names of existing subjects. It gets no tools and never sees the contents at this step. Names are sent 150 at a time, to the provider's fast model.
- Nothing is added until the student has reviewed the list, grouped by subject, and unticked what they don't want. Private files can still be in the chosen folder, and agents can read anything in the library.
- Added files are copied into the library and read for searching like any other resource. The originals aren't changed. Missing subjects are created. If a file fails, the rest are still added and the failure is shown.
- Sorting by local rules alone was rejected because names and folders vary too much, and adding straight away was rejected because mistakes are slow to undo.

**Packages**

- `rfd` opens the system's folder chooser, because the web view can't choose folders on Linux or Mac.
- `ureq` makes the web requests, `keyring` reaches the system keychain, and `serde` and `serde_json` read and write JSON. `pdfjs-dist` reads PDFs, and `react-markdown` with `remark-gfm` displays notes and replies.
- Formulas have no package of their own, so agents write them in plain text.

**Icon**

- The app icon is a green slime, drawn in `src/icons/icon.svg`. To change it, edit that file and run `bun run --cwd ui tauri icon src/icons/icon.svg`.

### Still to decide

- **PRD scope:** the PRD still lists several courses in one graph, a notes store and local agents as out of scope. This file is the one to follow.
- **Formulas:** whether to add a package that displays LaTeX.
- **Measuring success:** "Explain this" clicks are saved as ordinary messages, but nothing counts them yet.
