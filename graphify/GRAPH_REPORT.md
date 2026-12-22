# Graph Report - study-slime  (2026-12-22)

## Corpus Check
- 99 files · ~39,102 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 12 file(s) not represented in the graph (top: (none) 4, .ttf 3, .toml 2)

## Summary
- 1122 nodes · 3044 edges · 48 communities (45 shown, 3 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 102 edges (avg confidence: 0.88)
- Token cost: 68,781 input · 0 output

## Graph Freshness
- Built from commit: `62933a5c`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- useStudy.ts
- Graph Motion and Physics
- Problem
- Library Storage
- File Reading and Frontend Packages
- preparing.rs
- Installed Agent Processes
- reading.rs
- release
- AI Provider APIs
- Provider Routing
- Green Slime App Icon
- StudyActions
- study.ts
- TypeScript Settings
- Safe Downloads
- writing.rs
- Passages and Search
- Product Overview
- PRD Goals and Open Questions
- Project Rules
- Interface Decisions
- SettingsPage.tsx
- Agent Instructions
- Teaching Context
- Initial Database Schema
- API Protocol Bodies
- mcp.rs
- read
- useStudy
- Window Permissions
- main.rs
- tools.rs
- library.ts
- Markdown.tsx
- ExchangeView.tsx
- label_note
- tauri.conf.json
- release.yml
- described.rs
- PageView.tsx
- Custom Hidden Title Bar
- with
- steps
- build
- Claude API (student's own key)

## God Nodes (most connected - your core abstractions)
1. `Problem` - 121 edges
2. `useStudy()` - 67 edges
3. `Failure` - 44 edges
4. `StudyActions` - 35 edges
5. `react` - 33 edges
6. `Icon()` - 28 edges
7. `with_database()` - 27 edges
8. `Toolbox` - 27 edges
9. `DatabasePath` - 26 edges
10. `GraphMotion` - 25 edges

## Surprising Connections (you probably didn't know these)
- `record_change()` --implements--> `Record of Changes Saved by an Agent`  [INFERRED]
  src/src/tools.rs → docs/DECISIONS.md
- `events table` --implements--> `Events Table (flags and quiz results)`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `notes table` --implements--> `Markdown Lesson Notes`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `questions table` --implements--> `Quiz Gate`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `read_answer()` --implements--> `JSON-Only Sorting Answer`  [INFERRED]
  src/src/import.rs → src/src/import.md

## Import Cycles
- 1-file cycle: `src/src/library.rs -> src/src/library.rs`
- 1-file cycle: `src/src/preparing.rs -> src/src/preparing.rs`
- 2-file cycle: `src/src/chat.rs -> src/src/tools.rs -> src/src/chat.rs`
- 2-file cycle: `src/src/providers.rs -> src/src/providers/installed.rs -> src/src/providers.rs`
- 3-file cycle: `src/src/chat.rs -> src/src/providers.rs -> src/src/tools.rs -> src/src/chat.rs`
- 4-file cycle: `src/src/chat.rs -> src/src/providers.rs -> src/src/providers/installed.rs -> src/src/tools.rs -> src/src/chat.rs`

## Hyperedges (group relationships)
- **Mastery Tracking Loop** — docs_prd_quiz_gate, docs_prd_already_know_this, docs_prd_mastery_states, docs_prd_unverified_concept_recap, docs_prd_known_concept_lessons [INFERRED 0.85]
- **Message Routing and Filing Flow** — docs_decisions_general_chat, docs_decisions_agent_routing, docs_decisions_ai_providers, docs_decisions_automatic_filing, docs_decisions_subjects [INFERRED 0.85]
- **Auto Import Flow** — ui_src_importpage, src_src_import, src_src_import_md, docs_decisions_auto_import, docs_decisions_subjects [INFERRED 0.95]
- **Handout to Lesson Pipeline** — docs_prd_course_handout, docs_prd_concept_extraction, docs_prd_lesson_sequence, docs_prd_known_concept_lessons, docs_prd_check_pass [INFERRED 0.95]

## Communities (48 total, 3 thin omitted)

### Community 0 - "useStudy.ts"
Cohesion: 0.23
Nodes (13): react, App(), AppWindow, appWindow, WindowAction, root, Problem(), StartPage() (+5 more)

### Community 1 - "Graph Motion and Physics"
Cohesion: 0.09
Nodes (29): closeIn(), easeOut(), GraphMotion, release(), limitZoom(), View, viewAround(), zoomedView() (+21 more)

### Community 2 - "Problem"
Cohesion: 0.06
Nodes (66): answer(), Answering, ask(), Asked, Claim, EARLIER_TURNS, earlier_turns(), ensure_waiting() (+58 more)

### Community 3 - "Library Storage"
Cohesion: 0.06
Nodes (66): Merging Simultaneous Note Edits, add(), add_file(), ChosenSubject, DOCUMENT_EXTENSIONS, FILES_PER_REQUEST, find_documents(), FoundFile (+58 more)

### Community 4 - "File Reading and Frontend Packages"
Cohesion: 0.08
Nodes (32): pdfjs-dist, react-dom, react-markdown, remark-gfm, @tauri-apps/cli, @types/react, @types/react-dom, typescript (+24 more)

### Community 5 - "preparing.rs"
Cohesion: 0.19
Nodes (17): resource(), all(), ensure_wanted(), find(), INSTRUCTIONS, link(), next_section(), note_resources() (+9 more)

### Community 6 - "Installed Agent Processes"
Cohesion: 0.08
Nodes (34): One Open Copy, Agents Stop on Close, Failure, Resting, Temporary, ANSWER_TIMEOUT, API_KEY_VARIABLES, ask_claude_code(), ask_codex() (+26 more)

### Community 7 - "reading.rs"
Cohesion: 0.13
Nodes (28): draw(), read(), around_match(), BEGINNING_CHARACTERS, best_matches(), CHARACTERS_AROUND_MATCH, check_graph(), check_subject() (+20 more)

### Community 8 - "release"
Cohesion: 0.20
Nodes (10): os, target, release, include, contents, permissions, runs-on, strategy (+2 more)

### Community 9 - "AI Provider APIs"
Cohesion: 0.13
Nodes (31): ANTHROPIC, Call, call(), CONNECT_TIMEOUT, DEEPSEEK, GEMINI, GROQ, joined_text() (+23 more)

### Community 10 - "Provider Routing"
Cohesion: 0.08
Nodes (28): ask_ollama(), converse(), Backend, ClaudeCode, Codex, Ollama, Online, connect() (+20 more)

### Community 11 - "Green Slime App Icon"
Cohesion: 0.36
Nodes (9): Green Slime App Icon, Plain Dark Visual Style, Green Slime App Icon (128x128.png), Green Slime App Icon (128x128@2x.png), Green Slime App Icon (32x32.png), Green Slime App Icon (icon.svg), icon, Adwaita Sans Font Licence (OFL-1.1) (+1 more)

### Community 12 - "StudyActions"
Cohesion: 0.06
Nodes (33): backend, messageOf(), Resource, WantedPicture, FileKind, kindOf(), NoteMaker, Study (+25 more)

### Community 13 - "study.ts"
Cohesion: 0.33
Nodes (9): ChatPage(), Composer(), sendText(), itemById(), openSession(), openSubjectId(), startingStudy, toggleFolder() (+1 more)

### Community 14 - "TypeScript Settings"
Cohesion: 0.07
Nodes (26): compilerOptions, allowUnreachableCode, allowUnusedLabels, erasableSyntaxOnly, exactOptionalPropertyTypes, isolatedModules, jsx, lib (+18 more)

### Community 15 - "Safe Downloads"
Cohesion: 0.10
Nodes (16): CONNECT_TIMEOUT, Download, DOWNLOAD_TIMEOUT, explain(), fetch(), is_public(), is_public_v4(), is_public_v6() (+8 more)

### Community 16 - "writing.rs"
Cohesion: 0.12
Nodes (34): Job, Chat, Sorting, write(), add_notes(), add_subject(), AddNotes, AddSubject (+26 more)

### Community 17 - "Passages and Search"
Cohesion: 0.11
Nodes (24): BREAKS, count(), has_text(), index(), insert(), MOST_SEARCH_WORDS, page_beginnings(), PageText (+16 more)

### Community 18 - "Product Overview"
Cohesion: 0.14
Nodes (19): BITS Pilani Students, CBC Demo, Diesel, Install Friction Risk, Markdown Lesson Notes, NotebookLM, React and TypeScript Interface, Local SQLite Database (+11 more)

### Community 19 - "PRD Goals and Open Questions"
Cohesion: 0.23
Nodes (11): Mark as Known, I Already Know This Marking, Claude Projects, Core Claim Metric (under 1 flag per lesson), In-Lesson Doubt Answering, Events Table (flags and quiz results), Mastery States (unknown / unverified / known), Quiz Gate (+3 more)

### Community 20 - "Project Rules"
Cohesion: 0.15
Nodes (3): Project Knowledge Graph (graphify/), study-slime PRD, Project Rules

### Community 21 - "Interface Decisions"
Cohesion: 0.20
Nodes (17): Interface Decisions, Agent Routing Rules, Shared Agent Tools over MCP, AI Providers and API Keys, Auto Import from a Chosen Folder, Automatic Filing of Chats into Subjects, General Chat and Chat History, Knowledge Graph View (+9 more)

### Community 22 - "SettingsPage.tsx"
Cohesion: 0.24
Nodes (9): AddDialog(), AddDialogProps, AddForm(), AddFormProps, AddNamedProps, Agent, AgentRow(), ProviderFields() (+1 more)

### Community 23 - "Agent Instructions"
Cohesion: 0.12
Nodes (16): Student-Approved Resource Suggestions, Teaching Through Agent Instructions, INSTRUCTIONS, import.md (File Sorting Instructions), JSON-Only Sorting Answer, Pick Only Study Material, Name and Reuse Broad Subjects, Before you teach (+8 more)

### Community 24 - "Teaching Context"
Cohesion: 0.16
Nodes (8): describe_note(), describe_resource(), describe_subject(), describe_subjects(), instructions(), TEACHING, view_library(), ViewLibrary

### Community 25 - "Initial Database Schema"
Cohesion: 0.24
Nodes (15): Concept and Prerequisite Extraction, Course Handout (PDF), Student Knowledge Graph, Prerequisite-Ordered Lesson Sequence, Thin Handouts Risk, Schema Change Steps, up.sql (initial migration), concepts table (+7 more)

### Community 26 - "API Protocol Bodies"
Cohesion: 0.21
Nodes (5): Protocol, ChatCompletions, Messages, Ollama, Responses

### Community 27 - "mcp.rs"
Cohesion: 0.19
Nodes (6): serve_tools(), PICTURE_TYPE, failed(), PROTOCOL_VERSIONS, respond(), serve()

### Community 28 - "read"
Cohesion: 0.24
Nodes (7): agent(), check_ollama(), get(), ollama_model(), post(), read(), unreachable_service()

### Community 29 - "useStudy"
Cohesion: 0.19
Nodes (25): AddNamed(), ChatHistory(), ChatRow(), DropTarget(), DropTargetProps, TaughtNote(), Folder(), FolderProps (+17 more)

### Community 30 - "Window Permissions"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 34 - "tools.rs"
Cohesion: 0.16
Nodes (8): response_output(), Preparing, LOOKING_TOOLS, Output, parse(), record_change(), RECORDED_CHARACTERS, write_prepared()

### Community 35 - "library.ts"
Cohesion: 0.14
Nodes (17): Window, ChatRowProps, ChosenSubject, FolderScan, Library, NoteResource, Picture, Preparation (+9 more)

### Community 36 - "Markdown.tsx"
Cohesion: 0.17
Nodes (11): noteNamed(), components, NoteLink(), plugins, StudyMark(), markChildren(), MarkdownNode, splitText() (+3 more)

### Community 37 - "ExchangeView.tsx"
Cohesion: 0.20
Nodes (14): CopyButton(), ExchangeView(), FailedReply(), Reply(), Exchange, isWaiting(), Suggestion, Markdown() (+6 more)

### Community 38 - "label_note"
Cohesion: 0.32
Nodes (9): is_named(), linked_note(), links(), prose(), relinked(), with_links(), label_note(), LabelNote (+1 more)

### Community 39 - "tauri.conf.json"
Cohesion: 0.22
Nodes (8): bundle, active, macOS, targets, identifier, signingIdentity, productName, $schema

### Community 40 - "release.yml"
Cohesion: 0.22
Nodes (8): jobs, name, on, push, workflow_dispatch, tags, Release Process, version

### Community 41 - "described.rs"
Cohesion: 0.21
Nodes (18): Adding a tool, Agent tools, Notes and the knowledge graph, Resources, The library, What agents can't do, about_library(), about_notes() (+10 more)

### Community 42 - "PageView.tsx"
Cohesion: 0.35
Nodes (9): GraphPage(), filesLeftOut(), ImportPage(), ImportStep(), NothingFound(), ReviewForm(), useStartOver(), PageView() (+1 more)

### Community 43 - "Custom Hidden Title Bar"
Cohesion: 0.33
Nodes (6): Custom Hidden Title Bar, app, security, windows, withGlobalTauri, csp

### Community 44 - "with"
Cohesion: 0.22
Nodes (9): with, args, bun-version-file, releaseBody, releaseDraft, releaseName, tagName, targets (+1 more)

### Community 45 - "steps"
Cohesion: 0.33
Nodes (6): GITHUB_TOKEN, steps, env, if, run, uses

### Community 47 - "build"
Cohesion: 0.33
Nodes (5): build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist

### Community 48 - "Claude API (student's own key)"
Cohesion: 0.33
Nodes (5): API Cost Risk, 20-Tester BITS Pilot, Check Pass, Claude API (student's own key), Usage Success Metric

## Knowledge Gaps
- **28 isolated node(s):** `Teaching`, `Quick`, `ClaudeCode`, `Codex`, `Ollama` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 251 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Auto Import from a Chosen Folder` connect `Interface Decisions` to `Library Storage`, `Product Overview`, `Agent Instructions`, `PageView.tsx`?**
  _High betweenness centrality (0.275) - this node is a cross-community bridge._
- **What connects `Teaching`, `Quick`, `ClaudeCode` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Graph Motion and Physics` be split into smaller, more focused modules?**
  _Cohesion score 0.08853410740203194 - nodes in this community are weakly interconnected._
- **Why does `Problem` connect `Problem` to `Library Storage`, `preparing.rs`, `reading.rs`, `Provider Routing`, `writing.rs`, `Passages and Search`, `Teaching Context`, `tools.rs`, `label_note`?**
  _High betweenness centrality (0.197) - this node is a cross-community bridge._
- **Should `Problem` be split into smaller, more focused modules?**
  _Cohesion score 0.05898989898989899 - nodes in this community are weakly interconnected._
- **Why does `Interface Decisions` connect `Interface Decisions` to `Library Storage`, `Installed Agent Processes`, `Green Slime App Icon`, `Product Overview`, `PRD Goals and Open Questions`, `Project Rules`, `Agent Instructions`, `Custom Hidden Title Bar`?**
  _High betweenness centrality (0.121) - this node is a cross-community bridge._
- **Should `Library Storage` be split into smaller, more focused modules?**
  _Cohesion score 0.06107594936708861 - nodes in this community are weakly interconnected._