# Graph Report - study-slime  (2026-12-22)

## Corpus Check
- 20 files · ~1,964 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 187 nodes · 237 edges · 12 communities (10 shown, 2 thin omitted)
- Extraction: 92% EXTRACTED · 8% INFERRED · 0% AMBIGUOUS · INFERRED: 20 edges (avg confidence: 0.88)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Study App Product and Lessons
- TypeScript Settings
- Release Workflow Build Steps
- Frontend Packages
- Tauri Config and Icons
- Project Rules and Agent Instructions
- React Interface and Build
- Development Checks and Scripts
- Release Triggers and Version
- Window Permissions

## God Nodes (most connected - your core abstractions)
1. `compilerOptions` - 25 edges
2. `study-slime (Study App)` - 17 edges
3. `Claude API (student's own key)` - 10 edges
4. `with` - 9 edges
5. `Lessons Limited to Known Concepts` - 8 edges
6. `Tauri` - 8 edges
7. `Mastery States (unknown / unverified / known)` - 6 edges
8. `steps` - 6 edges
9. `scripts` - 5 edges
10. `Concept and Prerequisite Extraction` - 5 edges

## Surprising Connections (you probably didn't know these)
- `Default Tauri Icon (128x128)` --conceptually_related_to--> `Tauri`  [EXTRACTED]
  src/icons/128x128.png → docs/PRD.md
- `Default Tauri Icon (128x128@2x)` --conceptually_related_to--> `Tauri`  [EXTRACTED]
  src/icons/128x128@2x.png → docs/PRD.md
- `Default Tauri Icon (32x32)` --conceptually_related_to--> `Tauri`  [EXTRACTED]
  src/icons/32x32.png → docs/PRD.md
- `Development Setup` --references--> `check`  [EXTRACTED]
  README.md → ui/package.json
- `make check` --references--> `check`  [EXTRACTED]
  README.md → ui/package.json

## Import Cycles
- None detected.

## Hyperedges (group relationships)
- **Mastery Tracking Loop** — docs_prd_quiz_gate, docs_prd_already_know_this, docs_prd_mastery_states, docs_prd_unverified_concept_recap, docs_prd_known_concept_lessons [INFERRED 0.85]
- **Handout to Lesson Pipeline** — docs_prd_course_handout, docs_prd_concept_extraction, docs_prd_lesson_sequence, docs_prd_known_concept_lessons, docs_prd_check_pass [INFERRED 0.95]

## Communities (12 total, 2 thin omitted)

### Community 0 - "Study App Product and Lessons"
Cohesion: 0.10
Nodes (31): I Already Know This Marking, API Cost Risk, BITS Pilani Students, 20-Tester BITS Pilot, CBC Demo, Check Pass, Claude API (student's own key), Claude Projects (+23 more)

### Community 1 - "TypeScript Settings"
Cohesion: 0.07
Nodes (26): compilerOptions, allowUnreachableCode, allowUnusedLabels, erasableSyntaxOnly, exactOptionalPropertyTypes, isolatedModules, jsx, lib (+18 more)

### Community 2 - "Release Workflow Build Steps"
Cohesion: 0.08
Nodes (25): GITHUB_TOKEN, os, target, release, include, contents, permissions, runs-on (+17 more)

### Community 3 - "Frontend Packages"
Cohesion: 0.14
Nodes (18): @tauri-apps/cli, @types/react, @types/react-dom, typescript, vite, @vitejs/plugin-react, devDependencies, @tauri-apps/cli@2.13.1 (+10 more)

### Community 4 - "Tauri Config and Icons"
Cohesion: 0.12
Nodes (18): Install Friction Risk, Tauri, Default Tauri Icon (128x128), Default Tauri Icon (128x128@2x), Default Tauri Icon (32x32), app, security, windows (+10 more)

### Community 5 - "Project Rules and Agent Instructions"
Cohesion: 0.14
Nodes (3): Project Knowledge Graph (graphify/), study-slime PRD, Project Rules

### Community 6 - "React Interface and Build"
Cohesion: 0.14
Nodes (13): React and TypeScript Interface, react, react-dom, build, beforeBuildCommand, beforeDevCommand, devUrl, frontendDist (+5 more)

### Community 7 - "Development Checks and Scripts"
Cohesion: 0.22
Nodes (9): study-slime, Development Setup, make check, Strict Rust Lint Rules, scripts, build, check, dev (+1 more)

### Community 8 - "Release Triggers and Version"
Cohesion: 0.22
Nodes (8): jobs, name, on, push, workflow_dispatch, tags, Release Process, version

### Community 9 - "Window Permissions"
Cohesion: 0.33
Nodes (5): description, identifier, permissions, $schema, windows

## Knowledge Gaps
- **11 isolated node(s):** `I Already Know This Marking`, `CBC Demo`, `Local Harness Adapter (Claude Code or Codex)`, `NotebookLM`, `Sreyash` (+6 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 95 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Release Process` connect `Release Triggers and Version` to `Study App Product and Lessons`?**
  _High betweenness centrality (0.222) - this node is a cross-community bridge._
- **Are the 2 inferred relationships involving `Claude API (student's own key)` (e.g. with `API Key Safety` and `Validate Claude Responses, Explicit Errors`) actually correct?**
  _`Claude API (student's own key)` has 2 INFERRED edges - model-reasoned connections that need verification._
- **What connects `I Already Know This Marking`, `CBC Demo`, `Local Harness Adapter (Claude Code or Codex)` to the rest of the system?**
  _11 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Study App Product and Lessons` be split into smaller, more focused modules?**
  _Cohesion score 0.10252100840336134 - nodes in this community are weakly interconnected._
- **Why does `release` connect `Release Workflow Build Steps` to `Release Triggers and Version`?**
  _High betweenness centrality (0.183) - this node is a cross-community bridge._
- **Should `TypeScript Settings` be split into smaller, more focused modules?**
  _Cohesion score 0.07407407407407407 - nodes in this community are weakly interconnected._
- **Why does `jobs` connect `Release Triggers and Version` to `Release Workflow Build Steps`?**
  _High betweenness centrality (0.180) - this node is a cross-community bridge._