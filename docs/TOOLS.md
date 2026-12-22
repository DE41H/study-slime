# Agent tools

The tools an agent can use while it answers a message, or while it makes notes from a resource. The exact wording each agent sees, including every argument, is in [`src/src/tools/described.rs`](../src/src/tools/described.rs). How it should use them is in [`src/src/teaching.md`](../src/src/teaching.md).

Every provider gets the same tools, except that `survey_pages` and `view_pages` are left out for models that can't see pictures: Ollama, DeepSeek and Groq. They get them only when a provider that can see pictures is still to be tried, and calling one passes the message on to it.

While it makes notes, an agent gets only `survey_pages`, `view_pages`, `save_page_text`, `read_resource`, `search_notes`, `read_notes`, `add_notes`, `edit_note` and `finish_pages`. It can only read that one resource, and only add to the end of existing notes in the same subject. How it should work is in [`src/src/preparing.md`](../src/src/preparing.md).

Opening a resource in a chat with `outline_resource`, `read_resource`, `survey_pages` or `view_pages` starts its notes if it never had any.

## The library

| Tool | What it does |
| --- | --- |
| `view_library` | Lists subjects, or the notes and resources in chosen subjects. |
| `add_subject` | Creates a subject. |
| `file_chat` | Files a general chat into a subject, once. |
| `search_chats` | Finds messages in earlier chats. |
| `suggest_resource` | Suggests a web address for the student to add. |

## Resources

| Tool | What it does |
| --- | --- |
| `search_resources` | Finds passages by keyword. |
| `outline_resource` | Shows how each page begins, and which pages have no text. |
| `read_resource` | Reads the text of one page or a range. |
| `survey_pages` | Shows up to 36 pages as small numbered pictures, 12 to a sheet. |
| `view_pages` | Shows up to 4 pages as full pictures. |
| `save_page_text` | Saves the text read from pictures, so it can be searched and read later. |
| `label_resource` | Renames a resource or moves it to another subject. |

## Notes and the knowledge graph

The graph is the notes and the `[[links]]` between them, so changing a note changes the graph.

| Tool | What it does |
| --- | --- |
| `make_notes` | Starts or resumes making notes from whole resources, in the background. It leaves resources the student paused alone. |
| `finish_pages` | Adds the finished pages to the resource's overview note. Only while making notes. |
| `check_graph` | Counts notes and links, and lists broken links, unlinked notes and empty notes. |
| `search_notes` | Finds notes by keyword. |
| `read_notes` | Reads one or more notes. |
| `add_notes` | Adds several notes at once. |
| `edit_note` | Replaces or adds part of a note. |
| `link_notes` | Adds links between notes without rewriting them. |
| `label_note` | Renames or moves a note, and updates the links to it. |
| `set_mastery` | Marks notes as known or learning. |

## What agents can't do

They can't delete anything, download a file without the student, or read files outside the library.

## Adding a tool

1. Describe it in `described.rs`, including every argument.
2. Write it in `tools/reading.rs` or `tools/writing.rs`.
3. Add its name to `read` or `write` in `tools.rs`, and to `write_prepared` and `PREPARING_TOOLS` if it is also for making notes. What they save is recorded with the message or the resource, so a retry doesn't repeat it.
4. Add it to this page, and to `teaching.md` if agents need to know when to use it.
