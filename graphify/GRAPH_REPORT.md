# Graph Report - study-slime  (2026-12-22)

## Corpus Check
- 89 files · ~29,283 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 918 nodes · 2359 edges · 34 communities (32 shown, 2 thin omitted)
- Extraction: 96% EXTRACTED · 4% INFERRED · 0% AMBIGUOUS · INFERRED: 88 edges (avg confidence: 0.89)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Pages and Shared Interface Parts
- Graph Motion and Physics
- Auto Import and App Startup
- Library Storage
- File Reading and Frontend Packages
- App Commands
- Installed Agent Processes
- Agent Tools
- Release Workflow
- AI Provider APIs
- Provider Routing
- Tauri Config and Look
- Study Actions
- Provider Requests and Failures
- TypeScript Settings
- Safe Downloads
- Chat Answers
- Passages and Search
- Product Overview
- PRD Goals and Open Questions
- Project Rules
- Interface Decisions
- API Response Parsing
- Agent Instructions
- Teaching Context
- Initial Database Schema
- API Protocol Bodies
- MCP Tool Server
- Note Merging
- Mastery and Knowledge Graph
- Window Permissions
- Markdown Study Marks

## God Nodes (most connected - your core abstractions)
1. `Problem` - 83 edges
2. `useStudy()` - 61 edges
3. `Failure` - 44 edges
4. `StudyActions` - 33 edges
5. `react` - 31 edges
6. `GraphMotion` - 25 edges
7. `compilerOptions` - 25 edges
8. `Toolbox` - 24 edges
9. `Icon()` - 24 edges
10. `with_database()` - 23 edges

## Surprising Connections (you probably didn't know these)
- `notes table` --implements--> `Markdown Lesson Notes`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `events table` --implements--> `Events Table (flags and quiz results)`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `edges table` --implements--> `Student Knowledge Graph`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `mastery table` --implements--> `Mastery States (unknown / unverified / known)`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `questions table` --implements--> `Quiz Gate`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md

## Import Cycles
- 1-file cycle: `src/src/library.rs -> src/src/library.rs`
- 2-file cycle: `src/src/chat.rs -> src/src/tools.rs -> src/src/chat.rs`
- 2-file cycle: `src/src/providers.rs -> src/src/providers/installed.rs -> src/src/providers.rs`
- 3-file cycle: `src/src/chat.rs -> src/src/providers.rs -> src/src/tools.rs -> src/src/chat.rs`
- 4-file cycle: `src/src/chat.rs -> src/src/providers.rs -> src/src/providers/installed.rs -> src/src/tools.rs -> src/src/chat.rs`

## Hyperedges (group relationships)
- **Mastery Tracking Loop** — docs_prd_quiz_gate, docs_prd_already_know_this, docs_prd_mastery_states, docs_prd_unverified_concept_recap, docs_prd_known_concept_lessons [INFERRED 0.85]
- **Message Routing and Filing Flow** — docs_decisions_general_chat, docs_decisions_agent_routing, docs_decisions_ai_providers, docs_decisions_automatic_filing, docs_decisions_subjects [INFERRED 0.85]
- **Auto Import Flow** — ui_src_importpage, src_src_import, src_src_import_md, docs_decisions_auto_import, docs_decisions_subjects [INFERRED 0.95]
- **Handout to Lesson Pipeline** — docs_prd_course_handout, docs_prd_concept_extraction, docs_prd_lesson_sequence, docs_prd_known_concept_lessons, docs_prd_check_pass [INFERRED 0.95]

## Communities (34 total, 2 thin omitted)

### Community 0 - "Pages and Shared Interface Parts"
Cohesion: 0.05
Nodes (101): react, AddDialog(), AddDialogProps, AddForm(), AddFormProps, AddNamed(), AddNamedProps, App() (+93 more)

### Community 1 - "Graph Motion and Physics"
Cohesion: 0.09
Nodes (29): closeIn(), easeOut(), GraphMotion, release(), limitZoom(), View, viewAround(), zoomedView() (+21 more)

### Community 2 - "Auto Import and App Startup"
Cohesion: 0.06
Nodes (25): MIGRATIONS, open(), update_tables(), add(), ChosenSubject, DOCUMENT_EXTENSIONS, FILES_PER_REQUEST, find_documents() (+17 more)

### Community 3 - "Library Storage"
Cohesion: 0.10
Nodes (44): add_file(), Scan, scan(), accept_suggestion(), add_note(), add_resource(), add_subject(), Agent (+36 more)

### Community 4 - "File Reading and Frontend Packages"
Cohesion: 0.07
Nodes (38): pdfjs-dist, react-dom, react-markdown, remark-gfm, @tauri-apps/cli, @types/react, @types/react-dom, typescript (+30 more)

### Community 5 - "App Commands"
Cohesion: 0.16
Nodes (30): ask(), Asked, move_session(), session_subject(), add_agent(), add_note(), add_resource(), add_subject() (+22 more)

### Community 6 - "Installed Agent Processes"
Cohesion: 0.09
Nodes (25): One Open Copy, Agents Stop on Close, ANSWER_TIMEOUT, API_KEY_VARIABLES, broken(), CHECK_TIMEOUT, CLAUDE_CODE, CODEX, CODEX_FEATURES_OFF (+17 more)

### Community 7 - "Agent Tools"
Cohesion: 0.12
Nodes (27): add_note(), AddNote, all(), edit_note(), edited(), EditNote, file_chat(), FileChat (+19 more)

### Community 8 - "Release Workflow"
Cohesion: 0.06
Nodes (33): GITHUB_TOKEN, os, target, jobs, release, include, name, on (+25 more)

### Community 9 - "AI Provider APIs"
Cohesion: 0.10
Nodes (23): agent(), ANTHROPIC, CONNECT_TIMEOUT, DEEPSEEK, GEMINI, get(), GROQ, list() (+15 more)

### Community 10 - "Provider Routing"
Cohesion: 0.08
Nodes (20): Backend, ClaudeCode, Codex, Ollama, Online, disconnect(), EARLIER_CHARACTERS, Fit (+12 more)

### Community 11 - "Tauri Config and Look"
Cohesion: 0.08
Nodes (28): Green Slime App Icon, Custom Hidden Title Bar, Plain Dark Visual Style, Green Slime App Icon (128x128.png), Green Slime App Icon (128x128@2x.png), Green Slime App Icon (32x32.png), Green Slime App Icon (icon.svg), app (+20 more)

### Community 12 - "Study Actions"
Cohesion: 0.17
Nodes (4): messageOf(), Resource, FileViewProps, StudyActions

### Community 13 - "Provider Requests and Failures"
Cohesion: 0.19
Nodes (17): ask_ollama(), check_ollama(), converse(), connect(), Failure, Permanent, Resting, Temporary (+9 more)

### Community 14 - "TypeScript Settings"
Cohesion: 0.07
Nodes (26): compilerOptions, allowUnreachableCode, allowUnusedLabels, erasableSyntaxOnly, exactOptionalPropertyTypes, isolatedModules, jsx, lib (+18 more)

### Community 15 - "Safe Downloads"
Cohesion: 0.13
Nodes (11): CONNECT_TIMEOUT, Download, DOWNLOAD_TIMEOUT, explain(), fetch(), is_public(), is_public_v4(), is_public_v6() (+3 more)

### Community 16 - "Chat Answers"
Cohesion: 0.19
Nodes (16): answer(), Answering, Claim, EARLIER_TURNS, earlier_turns(), ensure_waiting(), fail_interrupted(), QUICK_QUESTION_CHARACTERS (+8 more)

### Community 17 - "Passages and Search"
Cohesion: 0.12
Nodes (13): BREAKS, MOST_SEARCH_WORDS, Page, PageSize, PageText, Passage, PASSAGE_CHARACTERS, passage_end() (+5 more)

### Community 18 - "Product Overview"
Cohesion: 0.13
Nodes (20): BITS Pilani Students, CBC Demo, Concept and Prerequisite Extraction, Course Handout (PDF), Install Friction Risk, Prerequisite-Ordered Lesson Sequence, NotebookLM, React and TypeScript Interface (+12 more)

### Community 19 - "PRD Goals and Open Questions"
Cohesion: 0.17
Nodes (13): API Cost Risk, 20-Tester BITS Pilot, Check Pass, Claude API (student's own key), Claude Projects, Core Claim Metric (under 1 flag per lesson), In-Lesson Doubt Answering, Events Table (flags and quiz results) (+5 more)

### Community 20 - "Project Rules"
Cohesion: 0.15
Nodes (3): Project Knowledge Graph (graphify/), study-slime PRD, Project Rules

### Community 21 - "Interface Decisions"
Cohesion: 0.23
Nodes (15): Interface Decisions, Agent Routing Rules, Shared Agent Tools over MCP, AI Providers and API Keys, Auto Import from a Chosen Folder, Automatic Filing of Chats into Subjects, General Chat and Chat History, Open Interface Decisions (+7 more)

### Community 22 - "API Response Parsing"
Cohesion: 0.47
Nodes (13): Call, call(), joined_text(), malformed(), parsed_arguments(), read_chat_completion(), read_messages(), read_ollama() (+5 more)

### Community 23 - "Agent Instructions"
Cohesion: 0.14
Nodes (13): Student-Approved Resource Suggestions, Teaching Through Agent Instructions, INSTRUCTIONS, import.md (File Sorting Instructions), JSON-Only Sorting Answer, Pick Only Study Material, Name and Reuse Broad Subjects, Before you teach (+5 more)

### Community 24 - "Teaching Context"
Cohesion: 0.21
Nodes (6): describe_note(), describe_resource(), describe_subject(), describe_subjects(), instructions(), TEACHING

### Community 25 - "Initial Database Schema"
Cohesion: 0.29
Nodes (12): Diesel, Schema Change Steps, up.sql (initial migration), concepts table, edges table, events table, handouts table, lesson_concepts table (+4 more)

### Community 26 - "API Protocol Bodies"
Cohesion: 0.21
Nodes (5): Protocol, ChatCompletions, Messages, Ollama, Responses

### Community 27 - "MCP Tool Server"
Cohesion: 0.29
Nodes (4): failed(), PROTOCOL_VERSIONS, respond(), serve()

### Community 28 - "Note Merging"
Cohesion: 0.32
Nodes (5): Merging Simultaneous Note Edits, Change, Change<'a>, merged(), part()

### Community 29 - "Mastery and Knowledge Graph"
Cohesion: 0.38
Nodes (7): Knowledge Graph View, Mark as Known, Everything Stored in SQLite, I Already Know This Marking, Student Knowledge Graph, Mastery States (unknown / unverified / known), Unverified Concept Recap

### Community 30 - "Window Permissions"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

### Community 31 - "Markdown Study Marks"
Cohesion: 0.47
Nodes (5): markChildren(), MarkdownNode, splitText(), studyMark(), studyMarks()

## Knowledge Gaps
- **25 isolated node(s):** `Adwaita Sans Font Licence (OFL-1.1)`, `IBM Plex Font Licence (OFL-1.1)`, `CBC Demo`, `NotebookLM`, `Sreyash` (+20 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 212 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Auto Import from a Chosen Folder` connect `Interface Decisions` to `Pages and Shared Interface Parts`, `Auto Import and App Startup`, `Product Overview`, `Agent Instructions`?**
  _High betweenness centrality (0.227) - this node is a cross-community bridge._
- **What connects `Adwaita Sans Font Licence (OFL-1.1)`, `IBM Plex Font Licence (OFL-1.1)`, `CBC Demo` to the rest of the system?**
  _25 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Pages and Shared Interface Parts` be split into smaller, more focused modules?**
  _Cohesion score 0.05072392396336058 - nodes in this community are weakly interconnected._
- **Why does `Interface Decisions` connect `Interface Decisions` to `Installed Agent Processes`, `Tauri Config and Look`, `Product Overview`, `Project Rules`, `Agent Instructions`, `Note Merging`, `Mastery and Knowledge Graph`?**
  _High betweenness centrality (0.151) - this node is a cross-community bridge._
- **Should `Graph Motion and Physics` be split into smaller, more focused modules?**
  _Cohesion score 0.08853410740203194 - nodes in this community are weakly interconnected._
- **Why does `Problem` connect `App Commands` to `Auto Import and App Startup`, `Library Storage`, `Agent Tools`, `Provider Routing`, `Provider Requests and Failures`, `Chat Answers`, `Passages and Search`, `Teaching Context`?**
  _High betweenness centrality (0.126) - this node is a cross-community bridge._
- **Should `Auto Import and App Startup` be split into smaller, more focused modules?**
  _Cohesion score 0.05803921568627451 - nodes in this community are weakly interconnected._