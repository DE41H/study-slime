# Graph Report - study-slime  (2026-12-22)

## Corpus Check
- 74 files · ~25,462 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 12 file(s) not represented in the graph (top: (none) 4, .ttf 3, .toml 2)

## Summary
- 799 nodes · 2025 edges · 32 communities (30 shown, 2 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 61 edges (avg confidence: 0.88)
- Token cost: 68,781 input · 0 output

## Graph Freshness
- Built from commit: `64374609`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- Project Rules
- Pages and Shared Interface Parts
- Graph Motion and Physics
- StudyActions
- Frontend Packages and Checks
- Release Workflow
- Tauri Config and Icons
- TypeScript Settings
- database.rs
- installed.rs
- library.rs
- Problem
- Window Permissions
- tools.rs
- providers.rs
- api.rs
- chat.rs
- download.rs
- passages.rs
- Failure
- Request
- README.md
- teaching.rs
- Interface Decisions
- Lessons Limited to Known Concepts
- study-slime (Study App)
- up.sql (initial migration)
- Claude API (student's own key)
- teaching.md
- studyMarks.ts

## God Nodes (most connected - your core abstractions)
1. `Problem` - 68 edges
2. `useStudy()` - 54 edges
3. `Failure` - 41 edges
4. `react` - 29 edges
5. `StudyActions` - 28 edges
6. `Toolbox` - 25 edges
7. `GraphMotion` - 25 edges
8. `compilerOptions` - 25 edges
9. `Icon()` - 24 edges
10. `with_database()` - 21 edges

## Surprising Connections (you probably didn't know these)
- `Schema Change Steps` --references--> `up.sql (initial migration)`  [INFERRED]
  README.md → src/migrations/2026-12-22-000000_initial/up.sql
- `concepts table` --implements--> `Concept and Prerequisite Extraction`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `edges table` --implements--> `Student Knowledge Graph`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `events table` --implements--> `Events Table (flags and quiz results)`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `handouts table` --implements--> `Course Handout (PDF)`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md

## Import Cycles
- 1-file cycle: `src/src/library.rs -> src/src/library.rs`
- 2-file cycle: `src/src/chat.rs -> src/src/tools.rs -> src/src/chat.rs`
- 3-file cycle: `src/src/chat.rs -> src/src/providers.rs -> src/src/tools.rs -> src/src/chat.rs`
- 3-file cycle: `src/src/library.rs -> src/src/providers.rs -> src/src/tools.rs -> src/src/library.rs`
- 4-file cycle: `src/src/download.rs -> src/src/library.rs -> src/src/providers.rs -> src/src/tools.rs -> src/src/download.rs`

## Hyperedges (group relationships)
- **Mastery Tracking Loop** — docs_prd_quiz_gate, docs_prd_already_know_this, docs_prd_mastery_states, docs_prd_unverified_concept_recap, docs_prd_known_concept_lessons [INFERRED 0.85]
- **Message Routing and Filing Flow** — docs_decisions_general_chat, docs_decisions_agent_routing, docs_decisions_ai_providers, docs_decisions_automatic_filing, docs_decisions_subjects [INFERRED 0.85]
- **Handout to Lesson Pipeline** — docs_prd_course_handout, docs_prd_concept_extraction, docs_prd_lesson_sequence, docs_prd_known_concept_lessons, docs_prd_check_pass [INFERRED 0.95]

## Communities (32 total, 2 thin omitted)

### Community 0 - "Project Rules"
Cohesion: 0.15
Nodes (3): Project Knowledge Graph (graphify/), study-slime PRD, Project Rules

### Community 1 - "Pages and Shared Interface Parts"
Cohesion: 0.06
Nodes (78): react, AddDialog(), AddDialogProps, AddForm(), AddFormProps, AddNamed(), AddNamedProps, App() (+70 more)

### Community 2 - "Graph Motion and Physics"
Cohesion: 0.08
Nodes (33): closeIn(), easeOut(), GraphMotion, release(), limitZoom(), View, viewAround(), zoomedView() (+25 more)

### Community 3 - "StudyActions"
Cohesion: 0.11
Nodes (18): messageOf(), Library, Resource, FileKind, kindOf(), mediaTypeOf(), plainTextExtensions, typeByExtension (+10 more)

### Community 4 - "Frontend Packages and Checks"
Cohesion: 0.08
Nodes (32): pdfjs-dist, react-dom, react-markdown, remark-gfm, @tauri-apps/cli, @types/react, @types/react-dom, typescript (+24 more)

### Community 5 - "Release Workflow"
Cohesion: 0.06
Nodes (33): GITHUB_TOKEN, os, target, jobs, release, include, name, on (+25 more)

### Community 6 - "Tauri Config and Icons"
Cohesion: 0.09
Nodes (25): Custom Hidden Title Bar, Install Friction Risk, Tauri, Default Tauri Icon (128x128), Default Tauri Icon (128x128@2x), Default Tauri Icon (32x32), app, security (+17 more)

### Community 7 - "TypeScript Settings"
Cohesion: 0.07
Nodes (26): compilerOptions, allowUnreachableCode, allowUnusedLabels, erasableSyntaxOnly, exactOptionalPropertyTypes, isolatedModules, jsx, lib (+18 more)

### Community 8 - "database.rs"
Cohesion: 0.09
Nodes (8): MIGRATIONS, open(), main(), serve_tools(), failed(), PROTOCOL_VERSIONS, respond(), serve()

### Community 9 - "installed.rs"
Cohesion: 0.10
Nodes (24): connect(), ANSWER_TIMEOUT, API_KEY_VARIABLES, ask_claude_code(), ask_codex(), broken(), check_claude_code(), check_codex() (+16 more)

### Community 10 - "library.rs"
Cohesion: 0.15
Nodes (30): add_note(), add_resource(), add_subject(), Agent, AvailableProvider, edit_note(), Exchange, Library (+22 more)

### Community 11 - "Problem"
Cohesion: 0.20
Nodes (24): add_agent(), add_note(), add_resource(), add_subject(), answer(), ask(), DatabasePath, decoded() (+16 more)

### Community 12 - "Window Permissions"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 14 - "tools.rs"
Cohesion: 0.14
Nodes (17): AddNote, AddResource, all(), edited(), EditNote, FileChat, mark_known(), object() (+9 more)

### Community 15 - "providers.rs"
Cohesion: 0.09
Nodes (19): Backend, ClaudeCode, Codex, Ollama, Online, disconnect(), Fit, Quick (+11 more)

### Community 16 - "api.rs"
Cohesion: 0.12
Nodes (22): agent(), ANTHROPIC, check_ollama(), CONNECT_TIMEOUT, DEEPSEEK, GEMINI, get(), GROQ (+14 more)

### Community 17 - "chat.rs"
Cohesion: 0.15
Nodes (21): answer(), Answering, ask(), Asked, Claim, EARLIER_CHARACTERS, EARLIER_TURNS, earlier_turns() (+13 more)

### Community 18 - "download.rs"
Cohesion: 0.13
Nodes (11): CONNECT_TIMEOUT, Download, DOWNLOAD_TIMEOUT, explain(), fetch(), is_public(), is_public_v4(), is_public_v6() (+3 more)

### Community 19 - "passages.rs"
Cohesion: 0.11
Nodes (13): BREAKS, MOST_SEARCH_WORDS, Page, PageSize, PageText, Passage, PASSAGE_CHARACTERS, passage_end() (+5 more)

### Community 20 - "Failure"
Cohesion: 0.35
Nodes (16): Call, call(), joined_text(), malformed(), parsed_arguments(), read_chat_completion(), read_messages(), read_responses() (+8 more)

### Community 21 - "Request"
Cohesion: 0.20
Nodes (8): ask_ollama(), converse(), Protocol, ChatCompletions, Messages, Responses, Request, retrying()

### Community 22 - "README.md"
Cohesion: 0.18
Nodes (12): Diesel, Markdown Lesson Notes, React and TypeScript Interface, Local SQLite Database, study-slime, Development Setup, Early Development Status, GPL-3.0-only License (+4 more)

### Community 23 - "teaching.rs"
Cohesion: 0.20
Nodes (8): describe_note(), describe_resource(), describe_subject(), describe_subjects(), instructions(), TEACHING, view_library(), ViewLibrary

### Community 24 - "Interface Decisions"
Cohesion: 0.27
Nodes (13): Interface Decisions, Agent Routing Rules, AI Providers and API Keys, Automatic Filing of Chats into Subjects, General Chat and Chat History, Open Interface Decisions, Subjects with Resources, Notes and Sessions Folders, Temporary Display-Only Parts (+5 more)

### Community 25 - "Lessons Limited to Known Concepts"
Cohesion: 0.24
Nodes (11): Knowledge Graph View, Mark as Known, I Already Know This Marking, Claude Projects, Core Claim Metric (under 1 flag per lesson), Events Table (flags and quiz results), Student Knowledge Graph, Mastery States (unknown / unverified / known) (+3 more)

### Community 26 - "study-slime (Study App)"
Cohesion: 0.24
Nodes (10): BITS Pilani Students, CBC Demo, Concept and Prerequisite Extraction, Course Handout (PDF), Prerequisite-Ordered Lesson Sequence, NotebookLM, Sreyash, study-slime (Study App) (+2 more)

### Community 27 - "up.sql (initial migration)"
Cohesion: 0.42
Nodes (10): up.sql (initial migration), concepts table, edges table, events table, handouts table, lesson_concepts table, lessons table, mastery table (+2 more)

### Community 28 - "Claude API (student's own key)"
Cohesion: 0.29
Nodes (6): API Cost Risk, 20-Tester BITS Pilot, Check Pass, Claude API (student's own key), In-Lesson Doubt Answering, Usage Success Metric

### Community 29 - "teaching.md"
Cohesion: 0.25
Nodes (7): Before you teach, Filing, Honesty and safety, Lessons, Notes, Resources, Writing

### Community 30 - "studyMarks.ts"
Cohesion: 0.47
Nodes (5): markChildren(), MarkdownNode, splitText(), studyMark(), studyMarks()

## Knowledge Gaps
- **23 isolated node(s):** `study-slime`, `Teaching`, `Quick`, `ClaudeCode`, `Codex` (+18 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 199 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Local SQLite Database` connect `README.md` to `database.rs`, `Interface Decisions`, `Lessons Limited to Known Concepts`, `study-slime (Study App)`?**
  _High betweenness centrality (0.263) - this node is a cross-community bridge._
- **What connects `study-slime`, `Teaching`, `Quick` to the rest of the system?**
  _23 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Pages and Shared Interface Parts` be split into smaller, more focused modules?**
  _Cohesion score 0.06407322654462243 - nodes in this community are weakly interconnected._
- **Why does `Interface Decisions` connect `Interface Decisions` to `Project Rules`, `Tauri Config and Icons`, `README.md`, `Lessons Limited to Known Concepts`, `study-slime (Study App)`?**
  _High betweenness centrality (0.175) - this node is a cross-community bridge._
- **Should `Graph Motion and Physics` be split into smaller, more focused modules?**
  _Cohesion score 0.07985480943738657 - nodes in this community are weakly interconnected._
- **Why does `React and TypeScript Interface` connect `README.md` to `Pages and Shared Interface Parts`, `study-slime (Study App)`?**
  _High betweenness centrality (0.115) - this node is a cross-community bridge._
- **Should `StudyActions` be split into smaller, more focused modules?**
  _Cohesion score 0.10741971207087486 - nodes in this community are weakly interconnected._