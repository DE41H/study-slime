# Graph Report - study-slime  (2026-12-22)

## Corpus Check
- 59 files · ~15,374 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 395 nodes · 887 edges · 14 communities (13 shown, 1 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 54 edges (avg confidence: 0.9)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Product Plan and Interface Decisions
- Pages and Shared Interface Parts
- Graph Motion and Physics
- Study Data and State
- Frontend Packages and Checks
- Release Workflow
- Tauri Config and Icons
- TypeScript Settings
- Database and App Startup
- Interface Startup and Title Bar
- Knowledge Graph View
- AI Providers and Settings
- Window Permissions

## God Nodes (most connected - your core abstractions)
1. `useStudy()` - 41 edges
2. `compilerOptions` - 25 edges
3. `GraphMotion` - 24 edges
4. `Icon()` - 20 edges
5. `PageLink()` - 20 edges
6. `react` - 19 edges
7. `study-slime (Study App)` - 18 edges
8. `itemById()` - 14 edges
9. `SubjectLink()` - 12 edges
10. `updateStudy()` - 12 edges

## Surprising Connections (you probably didn't know these)
- `temporaryAgent()` --implements--> `Agent Routing Rules`  [INFERRED]
  ui/src/temporary/agent.ts → docs/DECISIONS.md
- `temporarySubjectFor()` --implements--> `Automatic Filing of Chats into Subjects`  [INFERRED]
  ui/src/temporary/agent.ts → docs/DECISIONS.md
- `concepts table` --implements--> `Concept and Prerequisite Extraction`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `handouts table` --implements--> `Course Handout (PDF)`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `events table` --implements--> `Events Table (flags and quiz results)`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md

## Import Cycles
- None detected.

## Hyperedges (group relationships)
- **Mastery Tracking Loop** — docs_prd_quiz_gate, docs_prd_already_know_this, docs_prd_mastery_states, docs_prd_unverified_concept_recap, docs_prd_known_concept_lessons [INFERRED 0.85]
- **Message Routing and Filing Flow** — docs_decisions_general_chat, docs_decisions_agent_routing, docs_decisions_ai_providers, docs_decisions_automatic_filing, docs_decisions_subjects [INFERRED 0.85]
- **Handout to Lesson Pipeline** — docs_prd_course_handout, docs_prd_concept_extraction, docs_prd_lesson_sequence, docs_prd_known_concept_lessons, docs_prd_check_pass [INFERRED 0.95]

## Communities (14 total, 1 thin omitted)

### Community 0 - "Product Plan and Interface Decisions"
Cohesion: 0.05
Nodes (60): Project Knowledge Graph (graphify/), Interface Decisions, Agent Routing Rules, AI Providers and API Keys, Automatic Filing of Chats into Subjects, General Chat and Chat History, Knowledge Graph View, Mark as Known (+52 more)

### Community 1 - "Pages and Shared Interface Parts"
Cohesion: 0.13
Nodes (42): react, AddDialog(), AddDialogProps, AddNamed(), AddNamedProps, ChatHistory(), ChatPage(), Composer() (+34 more)

### Community 2 - "Graph Motion and Physics"
Cohesion: 0.12
Nodes (18): closeIn(), easeOut(), GraphMotion, release(), limitZoom(), View, viewAround(), zoomedView() (+10 more)

### Community 3 - "Study Data and State"
Cohesion: 0.12
Nodes (34): GraphNodeProps, Agent, Exchange, Note, Resource, Session, Subject, addAgent() (+26 more)

### Community 4 - "Frontend Packages and Checks"
Cohesion: 0.07
Nodes (31): study-slime, Development Setup, make check, Strict Rust Lint Rules, react-dom, @tauri-apps/cli, @types/react, @types/react-dom (+23 more)

### Community 5 - "Release Workflow"
Cohesion: 0.06
Nodes (33): GITHUB_TOKEN, os, target, jobs, release, include, name, on (+25 more)

### Community 6 - "Tauri Config and Icons"
Cohesion: 0.09
Nodes (25): Custom Hidden Title Bar, Install Friction Risk, Tauri, Default Tauri Icon (128x128), Default Tauri Icon (128x128@2x), Default Tauri Icon (32x32), app, security (+17 more)

### Community 7 - "TypeScript Settings"
Cohesion: 0.07
Nodes (26): compilerOptions, allowUnreachableCode, allowUnusedLabels, erasableSyntaxOnly, exactOptionalPropertyTypes, isolatedModules, jsx, lib (+18 more)

### Community 8 - "Database and App Startup"
Cohesion: 0.14
Nodes (3): MIGRATIONS, open(), main()

### Community 9 - "Interface Startup and Title Bar"
Cohesion: 0.23
Nodes (10): App(), root, startStudy(), Control, controls, TitleBar(), Window, WindowAction (+2 more)

### Community 10 - "Knowledge Graph View"
Cohesion: 0.31
Nodes (8): GraphControls(), GraphNode(), KnowledgeGraph(), legend, Legend(), linksBetween(), linkedNoteIds(), Mastery

### Community 11 - "AI Providers and Settings"
Cohesion: 0.39
Nodes (6): Provider, providers, agentDetail(), AgentRow(), ProviderFields(), SettingsPage()

### Community 12 - "Window Permissions"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

## Knowledge Gaps
- **11 isolated node(s):** `study-slime`, `CBC Demo`, `NotebookLM`, `Sreyash`, `Usage Success Metric` (+6 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 117 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **1 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Release Process` connect `Release Workflow` to `Product Plan and Interface Decisions`?**
  _High betweenness centrality (0.138) - this node is a cross-community bridge._
- **What connects `study-slime`, `CBC Demo`, `NotebookLM` to the rest of the system?**
  _11 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Product Plan and Interface Decisions` be split into smaller, more focused modules?**
  _Cohesion score 0.05128205128205128 - nodes in this community are weakly interconnected._
- **Why does `react` connect `Pages and Shared Interface Parts` to `Frontend Packages and Checks`, `Interface Startup and Title Bar`, `Knowledge Graph View`, `AI Providers and Settings`?**
  _High betweenness centrality (0.127) - this node is a cross-community bridge._
- **Should `Pages and Shared Interface Parts` be split into smaller, more focused modules?**
  _Cohesion score 0.12749615975422426 - nodes in this community are weakly interconnected._
- **Why does `Interface Decisions` connect `Product Plan and Interface Decisions` to `Tauri Config and Icons`?**
  _High betweenness centrality (0.115) - this node is a cross-community bridge._
- **Should `Graph Motion and Physics` be split into smaller, more focused modules?**
  _Cohesion score 0.12280701754385964 - nodes in this community are weakly interconnected._