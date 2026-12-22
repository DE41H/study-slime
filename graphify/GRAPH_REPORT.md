# Graph Report - study-slime  (2026-12-22)

## Corpus Check
- 23 files · ~2,783 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 214 nodes · 288 edges · 13 communities (12 shown, 1 thin omitted)
- Extraction: 89% EXTRACTED · 11% INFERRED · 0% AMBIGUOUS · INFERRED: 31 edges (avg confidence: 0.9)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Study App Product and Lessons
- TypeScript Settings
- Frontend Packages
- Tauri Config and Icons
- Release Triggers and Jobs
- Project Rules and Agent Instructions
- App Startup and Database Connection
- Release Workflow Build Steps
- Database Tables and Migrations
- React Interface and Build
- Development Checks and Scripts
- Window Permissions

## God Nodes (most connected - your core abstractions)
1. `compilerOptions` - 25 edges
2. `study-slime (Study App)` - 17 edges
3. `up.sql (initial migration)` - 11 edges
4. `Claude API (student's own key)` - 10 edges
5. `with` - 9 edges
6. `Lessons Limited to Known Concepts` - 8 edges
7. `Tauri` - 8 edges
8. `Mastery States (unknown / unverified / known)` - 7 edges
9. `Local SQLite Database` - 7 edges
10. `lessons table` - 7 edges

## Surprising Connections (you probably didn't know these)
- `concepts table` --implements--> `Concept and Prerequisite Extraction`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `handouts table` --implements--> `Course Handout (PDF)`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `events table` --implements--> `Events Table (flags and quiz results)`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `edges table` --implements--> `Student Knowledge Graph`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md
- `notes table` --implements--> `Markdown Lesson Notes`  [INFERRED]
  src/migrations/2026-12-22-000000_initial/up.sql → docs/PRD.md

## Import Cycles
- None detected.

## Hyperedges (group relationships)
- **Mastery Tracking Loop** — docs_prd_quiz_gate, docs_prd_already_know_this, docs_prd_mastery_states, docs_prd_unverified_concept_recap, docs_prd_known_concept_lessons [INFERRED 0.85]
- **Handout to Lesson Pipeline** — docs_prd_course_handout, docs_prd_concept_extraction, docs_prd_lesson_sequence, docs_prd_known_concept_lessons, docs_prd_check_pass [INFERRED 0.95]

## Communities (13 total, 1 thin omitted)

### Community 0 - "Study App Product and Lessons"
Cohesion: 0.10
Nodes (31): I Already Know This Marking, API Cost Risk, BITS Pilani Students, 20-Tester BITS Pilot, CBC Demo, Check Pass, Claude API (student's own key), Claude Projects (+23 more)

### Community 1 - "TypeScript Settings"
Cohesion: 0.07
Nodes (26): compilerOptions, allowUnreachableCode, allowUnusedLabels, erasableSyntaxOnly, exactOptionalPropertyTypes, isolatedModules, jsx, lib (+18 more)

### Community 2 - "Frontend Packages"
Cohesion: 0.11
Nodes (23): react, react-dom, @tauri-apps/cli, @types/react, @types/react-dom, typescript, vite, @vitejs/plugin-react (+15 more)

### Community 3 - "Tauri Config and Icons"
Cohesion: 0.12
Nodes (18): Install Friction Risk, Tauri, Default Tauri Icon (128x128), Default Tauri Icon (128x128@2x), Default Tauri Icon (32x32), app, security, windows (+10 more)

### Community 4 - "Release Triggers and Jobs"
Cohesion: 0.11
Nodes (18): os, target, jobs, release, include, name, on, push (+10 more)

### Community 5 - "Project Rules and Agent Instructions"
Cohesion: 0.14
Nodes (3): Project Knowledge Graph (graphify/), study-slime PRD, Project Rules

### Community 6 - "App Startup and Database Connection"
Cohesion: 0.14
Nodes (3): MIGRATIONS, open(), main()

### Community 7 - "Release Workflow Build Steps"
Cohesion: 0.13
Nodes (15): GITHUB_TOKEN, steps, env, if, run, uses, with, args (+7 more)

### Community 8 - "Database Tables and Migrations"
Cohesion: 0.29
Nodes (12): Diesel, Schema Change Steps, up.sql (initial migration), concepts table, edges table, events table, handouts table, lesson_concepts table (+4 more)

### Community 9 - "React Interface and Build"
Cohesion: 0.20
Nodes (8): React and TypeScript Interface, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist, App(), root

### Community 10 - "Development Checks and Scripts"
Cohesion: 0.22
Nodes (9): study-slime, Development Setup, make check, Strict Rust Lint Rules, scripts, build, check, dev (+1 more)

### Community 11 - "Window Permissions"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

## Knowledge Gaps
- **11 isolated node(s):** `study-slime`, `I Already Know This Marking`, `CBC Demo`, `Local Harness Adapter (Claude Code or Codex)`, `NotebookLM` (+6 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 102 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **1 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Release Process` connect `Release Triggers and Jobs` to `Study App Product and Lessons`?**
  _High betweenness centrality (0.211) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `up.sql (initial migration)` (e.g. with `Schema Change Steps` and `schema.rs`) actually correct?**
  _`up.sql (initial migration)` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `study-slime`, `I Already Know This Marking`, `CBC Demo` to the rest of the system?**
  _11 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Study App Product and Lessons` be split into smaller, more focused modules?**
  _Cohesion score 0.10252100840336134 - nodes in this community are weakly interconnected._
- **Why does `release` connect `Release Triggers and Jobs` to `Release Workflow Build Steps`?**
  _High betweenness centrality (0.171) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Claude API (student's own key)` (e.g. with `API Key Safety` and `Validate Claude Responses, Explicit Errors`) actually correct?**
  _`Claude API (student's own key)` has 2 INFERRED edges - model-reasoned connections that need verification._
- **Should `TypeScript Settings` be split into smaller, more focused modules?**
  _Cohesion score 0.07407407407407407 - nodes in this community are weakly interconnected._