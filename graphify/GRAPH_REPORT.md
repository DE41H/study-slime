# Graph Report - study-slime  (2026-12-22)

## Corpus Check
- cluster-only mode — file stats not available

## Summary
- 1155 nodes · 3132 edges · 48 communities (46 shown, 2 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 118 edges (avg confidence: 0.89)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `0fe678c2`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- App Shell and Study State
- Graph Motion and Physics
- Commands and Chat Filing
- Library Storage
- File Reading and Frontend Packages
- Answering Chats
- Installed Agent Processes
- Agent Reading Tools
- Release Build Matrix
- AI Provider APIs
- Provider Routing
- App Icon and Visual Style
- Study Actions and Note Making
- Provider Requests and Failures
- TypeScript Settings
- Auto Import and Safe Downloads
- Preparing Notes and Writing Tools
- Passages and Search
- Product Overview
- PRD Goals and Open Questions
- Project Rules
- Mastery and Knowledge Graph View
- Settings and Adding Agents
- Agent Instructions and Tool Docs
- Teaching Context
- Initial Database Schema
- API Protocol Bodies
- Database, Pictures and MCP Server
- Reading Model Replies
- Sidebar Folders and Icons
- Window Permissions
- Chat Page
- Release Workflow
- Page Views
- Markdown Rendering
- Replies and Note Pages
- Release Action Inputs
- Tauri Bundle Settings
- Release Steps
- Agent Tools and Import Decisions
- Import Page
- Window and Title Bar
- Shared Interface Types
- Merging Note Edits
- Tauri Build Settings
- Tool Output

## God Nodes (most connected - your core abstractions)
1. `Problem` - 123 edges
2. `useStudy()` - 68 edges
3. `Failure` - 46 edges
4. `StudyActions` - 35 edges
5. `react` - 33 edges
6. `Toolbox` - 29 edges
7. `Icon()` - 28 edges
8. `with_database()` - 27 edges
9. `DatabasePath` - 26 edges
10. `GraphMotion` - 25 edges

## Surprising Connections (you probably didn't know these)
- `PageArtist` --implements--> `Handwritten and Scanned Pages Read as Pictures`  [INFERRED]
  ui/src/PageArtist.ts → docs/DECISIONS.md
- `PdfFiles` --implements--> `Bundled PDF Decoders and Character Maps`  [INFERRED]
  ui/src/pdfFiles.ts → docs/DECISIONS.md
- `splitText()` --implements--> `Text Files Split into Pages`  [INFERRED]
  ui/src/readPages.ts → docs/DECISIONS.md
- `Unanswered` --implements--> `Note Making Waits for Resting Providers`  [INFERRED]
  src/src/providers.rs → docs/DECISIONS.md
- `converse()` --implements--> `Passing Messages to a Provider That Sees Pictures`  [INFERRED]
  src/src/providers/api.rs → docs/DECISIONS.md

## Import Cycles
- 1-file cycle: `src/src/preparing.rs -> src/src/preparing.rs`
- 1-file cycle: `src/src/library.rs -> src/src/library.rs`
- 2-file cycle: `src/src/chat.rs -> src/src/tools.rs -> src/src/chat.rs`
- 2-file cycle: `src/src/providers.rs -> src/src/providers/installed.rs -> src/src/providers.rs`
- 3-file cycle: `src/src/chat.rs -> src/src/providers.rs -> src/src/tools.rs -> src/src/chat.rs`
- 4-file cycle: `src/src/chat.rs -> src/src/providers.rs -> src/src/providers/installed.rs -> src/src/tools.rs -> src/src/chat.rs`

## Hyperedges (group relationships)
- **Mastery Tracking Loop** — docs_prd_quiz_gate, docs_prd_already_know_this, docs_prd_mastery_states, docs_prd_unverified_concept_recap, docs_prd_known_concept_lessons [INFERRED 0.85]
- **Message Routing and Filing Flow** — docs_decisions_general_chat, docs_decisions_agent_routing, docs_decisions_ai_providers, docs_decisions_automatic_filing, docs_decisions_subjects [INFERRED 0.85]
- **From Added Resource to Linked Notes** — docs_decisions_text_file_pages, docs_decisions_handwritten_pages, docs_decisions_resource_notes, docs_decisions_saved_change_record, docs_decisions_waiting_for_providers [INFERRED 0.85]
- **Auto Import Flow** — ui_src_importpage, src_src_import, src_src_import_md, docs_decisions_auto_import, docs_decisions_subjects [INFERRED 0.95]
- **Handout to Lesson Pipeline** — docs_prd_course_handout, docs_prd_concept_extraction, docs_prd_lesson_sequence, docs_prd_known_concept_lessons, docs_prd_check_pass [INFERRED 0.95]

## Communities (48 total, 2 thin omitted)

### Community 0 - "App Shell and Study State"
Cohesion: 0.12
Nodes (27): App(), AppWindow, appWindow, Window, WindowAction, FolderProps, IconName, paths (+19 more)

### Community 1 - "Graph Motion and Physics"
Cohesion: 0.09
Nodes (29): closeIn(), easeOut(), GraphMotion, release(), limitZoom(), View, viewAround(), zoomedView() (+21 more)

### Community 2 - "Commands and Chat Filing"
Cohesion: 0.15
Nodes (33): ask(), Asked, add_agent(), add_note(), add_resource(), add_subject(), add_suggestion(), answer() (+25 more)

### Community 3 - "Library Storage"
Cohesion: 0.10
Nodes (43): add_file(), accept_suggestion(), add_note(), add_resource(), add_subject(), Agent, agent_ids(), AvailableProvider (+35 more)

### Community 4 - "File Reading and Frontend Packages"
Cohesion: 0.08
Nodes (32): pdfjs-dist, react-dom, react-markdown, remark-gfm, @tauri-apps/cli, @types/react, @types/react-dom, typescript (+24 more)

### Community 5 - "Answering Chats"
Cohesion: 0.17
Nodes (21): answer(), Answering, Claim, EARLIER_TURNS, earlier_turns(), ensure_waiting(), fail_interrupted(), last_answer_saved_work() (+13 more)

### Community 6 - "Installed Agent Processes"
Cohesion: 0.08
Nodes (29): One Open Copy, Agents Stop on Close, connect(), ANSWER_TIMEOUT, API_KEY_VARIABLES, broken(), check_claude_code(), check_codex(), CHECK_TIMEOUT (+21 more)

### Community 7 - "Agent Reading Tools"
Cohesion: 0.11
Nodes (27): draw(), around_match(), BEGINNING_CHARACTERS, best_matches(), CHARACTERS_AROUND_MATCH, check_graph(), check_subject(), CheckGraph (+19 more)

### Community 8 - "Release Build Matrix"
Cohesion: 0.20
Nodes (10): os, target, release, include, contents, permissions, runs-on, strategy (+2 more)

### Community 9 - "AI Provider APIs"
Cohesion: 0.10
Nodes (24): agent(), ANTHROPIC, check_ollama(), CONNECT_TIMEOUT, DEEPSEEK, GEMINI, get(), GROQ (+16 more)

### Community 10 - "Provider Routing"
Cohesion: 0.08
Nodes (23): Backend, ClaudeCode, Codex, Ollama, Online, disconnect(), EARLIER_CHARACTERS, Fit (+15 more)

### Community 11 - "App Icon and Visual Style"
Cohesion: 0.36
Nodes (9): Green Slime App Icon, Plain Dark Visual Style, Green Slime App Icon (128x128.png), Green Slime App Icon (128x128@2x.png), Green Slime App Icon (32x32.png), Green Slime App Icon (icon.svg), icon, Adwaita Sans Font Licence (OFL-1.1) (+1 more)

### Community 12 - "Study Actions and Note Making"
Cohesion: 0.05
Nodes (37): backend, messageOf(), ChosenSubject, Picture, Resource, WantedPicture, FileKind, kindOf() (+29 more)

### Community 13 - "Provider Requests and Failures"
Cohesion: 0.21
Nodes (13): ask_ollama(), converse(), Failure, Permanent, Resting, Temporary, ask_claude_code(), ask_codex() (+5 more)

### Community 14 - "TypeScript Settings"
Cohesion: 0.07
Nodes (26): compilerOptions, allowUnreachableCode, allowUnusedLabels, erasableSyntaxOnly, exactOptionalPropertyTypes, isolatedModules, jsx, lib (+18 more)

### Community 15 - "Auto Import and Safe Downloads"
Cohesion: 0.06
Nodes (39): CONNECT_TIMEOUT, Download, DOWNLOAD_TIMEOUT, explain(), fetch(), is_public(), is_public_v4(), is_public_v6() (+31 more)

### Community 16 - "Preparing Notes and Writing Tools"
Cohesion: 0.05
Nodes (76): is_named(), linked_note(), links(), prose(), relinked(), with_links(), resource(), all() (+68 more)

### Community 17 - "Passages and Search"
Cohesion: 0.11
Nodes (24): BREAKS, count(), has_text(), index(), insert(), MOST_SEARCH_WORDS, page_beginnings(), PageText (+16 more)

### Community 18 - "Product Overview"
Cohesion: 0.13
Nodes (20): BITS Pilani Students, CBC Demo, Diesel, Install Friction Risk, Markdown Lesson Notes, NotebookLM, React and TypeScript Interface, Local SQLite Database (+12 more)

### Community 19 - "PRD Goals and Open Questions"
Cohesion: 0.15
Nodes (15): Open Interface Decisions, API Cost Risk, 20-Tester BITS Pilot, Check Pass, Claude API (student's own key), Claude Projects, Core Claim Metric (under 1 flag per lesson), In-Lesson Doubt Answering (+7 more)

### Community 20 - "Project Rules"
Cohesion: 0.15
Nodes (3): Project Knowledge Graph (graphify/), study-slime PRD, Project Rules

### Community 21 - "Mastery and Knowledge Graph View"
Cohesion: 0.47
Nodes (6): Knowledge Graph View, Mark as Known, Everything Stored in SQLite, I Already Know This Marking, Student Knowledge Graph, Mastery States (unknown / unverified / known)

### Community 22 - "Settings and Adding Agents"
Cohesion: 0.29
Nodes (9): react, AddDialog(), AddDialogProps, AddForm(), AddFormProps, Agent, AgentRow(), ProviderFields() (+1 more)

### Community 23 - "Agent Instructions and Tool Docs"
Cohesion: 0.13
Nodes (23): Interface Decisions, Agent Routing Rules, Automatic Filing of Chats into Subjects, Bundled PDF Decoders and Character Maps, Handwritten and Scanned Pages Read as Pictures, Passing Messages to a Provider That Sees Pictures, Notes Made from Resources, Record of Changes Saved by an Agent (+15 more)

### Community 24 - "Teaching Context"
Cohesion: 0.15
Nodes (8): describe_note(), describe_resource(), describe_subject(), describe_subjects(), instructions(), TEACHING, view_library(), ViewLibrary

### Community 25 - "Initial Database Schema"
Cohesion: 0.29
Nodes (14): Concept and Prerequisite Extraction, Course Handout (PDF), Prerequisite-Ordered Lesson Sequence, Thin Handouts Risk, up.sql (initial migration), concepts table, edges table, events table (+6 more)

### Community 26 - "API Protocol Bodies"
Cohesion: 0.23
Nodes (6): Model, Protocol, ChatCompletions, Messages, Ollama, Responses

### Community 27 - "Database, Pictures and MCP Server"
Cohesion: 0.05
Nodes (30): MIGRATIONS, open(), update_tables(), main(), OnlyCopy, run_app(), serve_tools(), clear() (+22 more)

### Community 28 - "Reading Model Replies"
Cohesion: 0.47
Nodes (13): Call, call(), joined_text(), malformed(), parsed_arguments(), read_chat_completion(), read_messages(), read_ollama() (+5 more)

### Community 29 - "Sidebar Folders and Icons"
Cohesion: 0.32
Nodes (12): AddNamed(), AddNamedProps, Folder(), Icon(), PageLink(), progressOf(), ResourceNotes(), Notes() (+4 more)

### Community 30 - "Window Permissions"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 31 - "Chat Page"
Cohesion: 0.35
Nodes (8): ChatPage(), Composer(), sendText(), isWaiting(), openSession(), openSubjectId(), Term(), useAsk()

### Community 34 - "Release Workflow"
Cohesion: 0.22
Nodes (8): jobs, name, on, push, workflow_dispatch, tags, Release Process, version

### Community 35 - "Page Views"
Cohesion: 0.36
Nodes (7): GraphPage(), itemById(), PageView(), FileView(), ResourcePage(), shownType, isPageMissing()

### Community 36 - "Markdown Rendering"
Cohesion: 0.18
Nodes (10): noteNamed(), components, NoteLink(), plugins, StudyMark(), markChildren(), MarkdownNode, splitText() (+2 more)

### Community 37 - "Replies and Note Pages"
Cohesion: 0.26
Nodes (14): CopyButton(), ExchangeView(), FailedReply(), Reply(), TaughtNote(), Markdown(), MarkKnown(), NotePage() (+6 more)

### Community 38 - "Release Action Inputs"
Cohesion: 0.22
Nodes (9): with, args, bun-version-file, releaseBody, releaseDraft, releaseName, tagName, targets (+1 more)

### Community 39 - "Tauri Bundle Settings"
Cohesion: 0.22
Nodes (8): bundle, active, macOS, targets, identifier, signingIdentity, productName, $schema

### Community 40 - "Release Steps"
Cohesion: 0.33
Nodes (6): GITHUB_TOKEN, steps, env, if, run, uses

### Community 41 - "Agent Tools and Import Decisions"
Cohesion: 0.18
Nodes (11): Shared Agent Tools over MCP, AI Providers and API Keys, Auto Import from a Chosen Folder, Package Choices, Adding a tool, Agent tools, Notes and the knowledge graph, Resources (+3 more)

### Community 42 - "Import Page"
Cohesion: 0.40
Nodes (9): filesLeftOut(), FoundFiles(), ImportPage(), ImportStep(), NothingFound(), ReviewForm(), ReviewProps, useStartOver() (+1 more)

### Community 43 - "Window and Title Bar"
Cohesion: 0.33
Nodes (6): Custom Hidden Title Bar, app, security, windows, withGlobalTauri, csp

### Community 44 - "Shared Interface Types"
Cohesion: 0.15
Nodes (14): General Chat and Chat History, ChatHistory(), ChatRow(), ChatRowProps, DropTarget(), DropTargetProps, Exchange, Library (+6 more)

### Community 45 - "Merging Note Edits"
Cohesion: 0.32
Nodes (5): Merging Simultaneous Note Edits, Change, Change<'a>, merged(), part()

### Community 46 - "Tauri Build Settings"
Cohesion: 0.33
Nodes (5): build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist

### Community 48 - "Tool Output"
Cohesion: 0.40
Nodes (3): message_content(), response_output(), Output

## Knowledge Gaps
- **28 isolated node(s):** `ClaudeCode`, `Codex`, `Ollama`, `Online`, `Quick` (+23 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 252 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Auto Import from a Chosen Folder` connect `Agent Tools and Import Decisions` to `Auto Import and Safe Downloads`, `Product Overview`, `Agent Instructions and Tool Docs`, `Import Page`?**
  _High betweenness centrality (0.229) - this node is a cross-community bridge._
- **What connects `ClaudeCode`, `Codex`, `Ollama` to the rest of the system?**
  _28 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `App Shell and Study State` be split into smaller, more focused modules?**
  _Cohesion score 0.11538461538461539 - nodes in this community are weakly interconnected._
- **Why does `Problem` connect `Commands and Chat Filing` to `Library Storage`, `Answering Chats`, `Agent Reading Tools`, `Provider Routing`, `Auto Import and Safe Downloads`, `Preparing Notes and Writing Tools`, `Passages and Search`, `Teaching Context`, `Database, Pictures and MCP Server`?**
  _High betweenness centrality (0.187) - this node is a cross-community bridge._
- **Should `Graph Motion and Physics` be split into smaller, more focused modules?**
  _Cohesion score 0.08853410740203194 - nodes in this community are weakly interconnected._
- **Why does `Interface Decisions` connect `Agent Instructions and Tool Docs` to `Installed Agent Processes`, `App Icon and Visual Style`, `Product Overview`, `PRD Goals and Open Questions`, `Project Rules`, `Mastery and Knowledge Graph View`, `Agent Tools and Import Decisions`, `Window and Title Bar`, `Shared Interface Types`, `Merging Note Edits`?**
  _High betweenness centrality (0.149) - this node is a cross-community bridge._
- **Should `Commands and Chat Filing` be split into smaller, more focused modules?**
  _Cohesion score 0.1498612395929695 - nodes in this community are weakly interconnected._